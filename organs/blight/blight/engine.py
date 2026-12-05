from __future__ import annotations
import hashlib, json, os, re, shutil, sqlite3, subprocess, tarfile, time
import urllib.error, urllib.parse, urllib.request
from dataclasses import dataclass
from pathlib import Path
from typing import Any

class BlightError(RuntimeError):
    pass

@dataclass(frozen=True)
class JobResult:
    job_id: str
    status: str
    asset_path: str | None = None
    sha256: str | None = None
    payment_url: str | None = None
    error: str | None = None

_ALLOWED_TOOLS = {"python", "python3", "cargo", "zig", "cmake", "ctest", "make", "ninja"}
_ID = re.compile(r"^[a-z0-9][a-z0-9._-]{0,63}$")

def _inside(root: Path, relative: str) -> Path:
    candidate = (root / relative).resolve()
    if candidate != root and root not in candidate.parents:
        raise BlightError(f"path escapes repository root: {relative}")
    return candidate

def _load_job(raw: dict[str, Any]) -> dict[str, Any]:
    required = {"id", "name", "commands", "deliverables"}
    missing = required - raw.keys()
    if missing:
        raise BlightError(f"job missing fields: {', '.join(sorted(missing))}")
    if not isinstance(raw["id"], str) or not _ID.fullmatch(raw["id"]):
        raise BlightError("job id must be a lowercase identifier")
    commands = raw["commands"]
    if not isinstance(commands, list) or not commands:
        raise BlightError(f"{raw['id']}: commands must be a non-empty array")
    for command in commands:
        if not isinstance(command, list) or not command or command[0] not in _ALLOWED_TOOLS:
            raise BlightError(f"{raw['id']}: command must use an allowed executable")
        if any(not isinstance(arg, str) or "\x00" in arg for arg in command):
            raise BlightError(f"{raw['id']}: command arguments must be strings")
    if not isinstance(raw["deliverables"], list) or not raw["deliverables"]:
        raise BlightError(f"{raw['id']}: deliverables must be a non-empty array")
    amount = raw.get("price_amount")
    currency = raw.get("currency", "usd")
    if amount is not None and (not isinstance(amount, int) or amount <= 0):
        raise BlightError(f"{raw['id']}: price_amount must be positive integer cents")
    if not isinstance(currency, str) or not re.fullmatch(r"[a-z]{3}", currency):
        raise BlightError(f"{raw['id']}: currency must be a three-letter lowercase code")
    return {**raw, "description": str(raw.get("description", raw["name"])),
            "timeout_seconds": int(raw.get("timeout_seconds", 900)), "currency": currency}

class BlightEngine:
    """Deterministic build/test/package engine; it never executes shell strings."""
    def __init__(self, root: Path, database: Path, output: Path, timeout_seconds: int = 900):
        self.root = root.resolve()
        self.timeout_seconds = timeout_seconds
        self.database = (self.root / database).resolve() if not database.is_absolute() else database.resolve()
        self.output = (self.root / output).resolve() if not output.is_absolute() else output.resolve()
        for path in (self.database, self.output):
            if path != self.root and self.root not in path.parents:
                raise BlightError("database and output must remain inside repository root")
        self.output.mkdir(parents=True, exist_ok=True)
        self.database.parent.mkdir(parents=True, exist_ok=True)
        with self._connect() as db:
            db.execute("""CREATE TABLE IF NOT EXISTS assets (
                job_id TEXT PRIMARY KEY, name TEXT NOT NULL, status TEXT NOT NULL,
                artifact_path TEXT, sha256 TEXT, payment_url TEXT,
                updated_at INTEGER NOT NULL, error TEXT)""")

    def _connect(self) -> sqlite3.Connection:
        db = sqlite3.connect(self.database)
        db.row_factory = sqlite3.Row
        return db

    def run_file(self, manifest: Path, publish_stripe: bool = False) -> list[JobResult]:
        path = manifest if manifest.is_absolute() else self.root / manifest
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            raise BlightError(f"cannot load job manifest: {exc}") from exc
        if not isinstance(data, dict) or not isinstance(data.get("jobs"), list):
            raise BlightError("manifest must contain a jobs array")
        jobs = [_load_job(item) for item in data["jobs"]]
        if len({job["id"] for job in jobs}) != len(jobs):
            raise BlightError("job ids must be unique")
        return [self.run_job(job, publish_stripe) for job in jobs]

    def run_job(self, job: dict[str, Any], publish_stripe: bool = False) -> JobResult:
        job = _load_job(job)
        job_id = job["id"]
        try:
            for command in job["commands"]:
                self._run_command(command, min(job["timeout_seconds"], self.timeout_seconds))
            artifact = self._package(job)
            digest = self._sha256(artifact)
            payment_url = None
            if publish_stripe:
                if job.get("price_amount") is None:
                    raise BlightError("Stripe publication requires price_amount in cents")
                payment_url = self._stripe_payment_link(job, digest)
            with self._connect() as db:
                db.execute("""INSERT INTO assets VALUES(?,?,?,?,?,?,?,NULL)
                    ON CONFLICT(job_id) DO UPDATE SET name=excluded.name,status=excluded.status,
                    artifact_path=excluded.artifact_path,sha256=excluded.sha256,
                    payment_url=COALESCE(excluded.payment_url,assets.payment_url),
                    updated_at=excluded.updated_at,error=NULL""",
                    (job_id, job["name"], "published" if payment_url else "built",
                     str(artifact.relative_to(self.root)), digest, payment_url, int(time.time())))
            return JobResult(job_id, "published" if payment_url else "built",
                             str(artifact.relative_to(self.root)), digest, payment_url)
        except (BlightError, OSError, subprocess.SubprocessError) as exc:
            message = str(exc)
            with self._connect() as db:
                db.execute("""INSERT INTO assets(job_id,name,status,updated_at,error)
                    VALUES(?,?,?,?,?) ON CONFLICT(job_id) DO UPDATE SET
                    status='failed',updated_at=excluded.updated_at,error=excluded.error""",
                    (job_id, job["name"], "failed", int(time.time()), message))
            return JobResult(job_id, "failed", error=message)

    def _run_command(self, command: list[str], timeout: int) -> None:
        executable = shutil.which(command[0])
        if executable is None:
            raise BlightError(f"required executable not found: {command[0]}")
        env = {"PATH": os.environ.get("PATH", ""), "HOME": os.environ.get("HOME", ""),
               "CI": "1", "PYTHONUNBUFFERED": "1",\n               "PYTHONPATH": str(self.root / "organs" / "blight")}
        completed = subprocess.run([executable, *command[1:]], cwd=self.root, env=env,
            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            text=True, timeout=timeout, check=False)
        if completed.returncode:
            raise BlightError(f"command failed ({completed.returncode}): {command!r}\n{completed.stdout[-8000:]}")

    def _package(self, job: dict[str, Any]) -> Path:
        target = self.output / f"{job['id']}.tar.gz"
        temp = target.with_suffix(".tar.gz.tmp")
        with tarfile.open(temp, "w:gz") as archive:
            for relative in job["deliverables"]:
                if not isinstance(relative, str):
                    raise BlightError("deliverable paths must be strings")
                source = _inside(self.root, relative)
                if not source.exists():
                    raise BlightError(f"deliverable does not exist: {relative}")
                archive.add(source, arcname=relative, recursive=True)
        temp.replace(target)
        return target

    @staticmethod
    def _sha256(path: Path) -> str:
        digest = hashlib.sha256()
        with path.open("rb") as stream:
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(chunk)
        return digest.hexdigest()

    def _stripe_payment_link(self, job: dict[str, Any], digest: str) -> str:
        secret = os.environ.get("STRIPE_SECRET_KEY", "")
        if not secret.startswith(("sk_test_", "sk_live_")):
            raise BlightError("a valid STRIPE_SECRET_KEY is required for Stripe publication")
        product = self._stripe_post("/v1/products",
            {"name": job["name"], "description": job["description"],
             "metadata[blight_job_id]": job["id"], "metadata[artifact_sha256]": digest},
            secret, f"blight-product-{job['id']}-{digest}")
        price = self._stripe_post("/v1/prices",
            {"currency": job["currency"], "unit_amount": str(job["price_amount"]), "product": product["id"]},
            secret, f"blight-price-{job['id']}-{digest}")
        link = self._stripe_post("/v1/payment_links",
            {"line_items[0][price]": price["id"], "line_items[0][quantity]": "1",
             "metadata[blight_job_id]": job["id"], "metadata[artifact_sha256]": digest},
            secret, f"blight-payment-link-{job['id']}-{digest}")
        url = link.get("url")
        if not isinstance(url, str) or not url.startswith("https://"):
            raise BlightError("Stripe did not return a valid payment URL")
        return url

    @staticmethod
    def _stripe_post(path: str, fields: dict[str, str], secret: str, key: str) -> dict[str, Any]:
        request = urllib.request.Request("https://api.stripe.com" + path,
            data=urllib.parse.urlencode(fields).encode(),
            headers={"Authorization": f"Bearer {secret}",
                     "Content-Type": "application/x-www-form-urlencoded", "Idempotency-Key": key},
            method="POST")
        try:
            with urllib.request.urlopen(request, timeout=20) as response:
                result = json.loads(response.read().decode())
        except (urllib.error.URLError, json.JSONDecodeError, TimeoutError) as exc:
            raise BlightError(f"Stripe request failed: {exc}") from exc
        if not isinstance(result, dict) or result.get("error"):
            raise BlightError(f"Stripe rejected request: {result.get('error', 'invalid response')}")
        return result

    def inventory(self) -> list[dict[str, Any]]:
        with self._connect() as db:
            rows = db.execute("SELECT job_id,name,status,artifact_path,sha256,payment_url,updated_at,error FROM assets ORDER BY updated_at DESC").fetchall()
        return [dict(row) for row in rows]
