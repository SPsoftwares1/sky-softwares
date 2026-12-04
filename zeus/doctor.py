"""Zeus local operator diagnostics.

Run from the repository root:
    python -m zeus.doctor

This checks configured local services without changing machine state.
"""
from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import urllib.error
import urllib.request
from dataclasses import dataclass


MODEL_BASE_URL = os.getenv("DK_MODEL_BASE_URL", "http://127.0.0.1:8001").rstrip("/")
MODEL_NAME = os.getenv(
    "DK_MODEL_NAME", "Qwen3-Coder-30B-A3B-Instruct-Q4_K_M"
)
DK_HEALTH_URL = os.getenv("DK_HEALTH_URL", "http://127.0.0.1:8090/health")


@dataclass
class Check:
    name: str
    ok: bool
    detail: str


def http_check(name: str, url: str) -> Check:
    request = urllib.request.Request(url, headers={"Accept": "application/json"})
    try:
        with urllib.request.urlopen(request, timeout=3) as response:
            body = response.read(4096).decode("utf-8", errors="replace")
            return Check(name, 200 <= response.status < 300,
                         f"HTTP {response.status} {url}; {body[:160].strip()}")
    except (urllib.error.URLError, TimeoutError, OSError) as exc:
        return Check(name, False, f"{url} unavailable: {exc}")


def model_check() -> Check:
    result = http_check("Local Qwen API", f"{MODEL_BASE_URL}/v1/models")
    if not result.ok:
        return result
    try:
        request = urllib.request.Request(
            f"{MODEL_BASE_URL}/v1/models",
            headers={"Accept": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=3) as response:
            payload = json.loads(response.read().decode("utf-8"))
        models = [item.get("id", "") for item in payload.get("data", [])]
        match = any(MODEL_NAME in model or model in MODEL_NAME for model in models)
        if models and not match:
            return Check("Local Qwen model", False,
                         f"API responds, but expected '{MODEL_NAME}' not listed. "
                         f"Available: {', '.join(models[:8])}")
        return Check("Local Qwen model", True,
                     f"API responds; expected model '{MODEL_NAME}'"
                     + (" is listed." if models else " (model list empty)."))
    except (urllib.error.URLError, TimeoutError, OSError, ValueError) as exc:
        return Check("Local Qwen model", False, f"Could not inspect model list: {exc}")


def nullclaw_check() -> Check:
    binary = shutil.which("nullclaw")
    if not binary:
        return Check("NullClaw", False, "nullclaw executable not found on PATH")
    try:
        result = subprocess.run(
            [binary, "--version"], capture_output=True, text=True, timeout=4,
            check=False,
        )
        detail = (result.stdout or result.stderr).strip().splitlines()
        return Check("NullClaw", result.returncode == 0,
                     detail[0] if detail else f"exit code {result.returncode}")
    except (OSError, subprocess.TimeoutExpired) as exc:
        return Check("NullClaw", False, f"could not query version: {exc}")


def main() -> int:
    print("ZEUS // LOCAL OPERATOR DIAGNOSTICS")
    print(f"Model endpoint: {MODEL_BASE_URL}")
    print(f"Expected model: {MODEL_NAME}")
    print(f"DK health URL:  {DK_HEALTH_URL}")
    print()
    checks = [
        Check("Python", sys.version_info >= (3, 10), sys.version.split()[0]),
        nullclaw_check(),
        model_check(),
        http_check("DK MCP service", DK_HEALTH_URL),
    ]
    for check in checks:
        mark = "PASS" if check.ok else "NEEDS ATTENTION"
        print(f"[{mark:14}] {check.name}: {check.detail}")
    failed = sum(not check.ok for check in checks)
    print()
    print(f"{len(checks) - failed}/{len(checks)} checks passed.")
    if failed:
        print("Fix the local service/configuration checks above, then run this again.")
        return 1
    print("Local components are reachable. This is a connectivity check, not an")
    print("end-to-end agent test; Zeus-to-NullClaw execution is a separate milestone.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
