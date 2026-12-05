"""SQLite evidence ledger with content hashes and explicit verification states."""

from __future__ import annotations

import hashlib
import sqlite3
from datetime import datetime, timezone
from pathlib import Path

SCHEMA = """
PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS evidence (
    id INTEGER PRIMARY KEY,
    mission TEXT NOT NULL,
    capability TEXT NOT NULL,
    artifact_path TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    verification TEXT NOT NULL CHECK (verification IN ('pending', 'passed', 'failed')),
    notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_evidence_mission ON evidence(mission, id);
"""


def connect(path: str | Path = "shadow_evidence.db") -> sqlite3.Connection:
    db = sqlite3.connect(path)
    db.executescript(SCHEMA)
    return db


def sha256_file(path: str | Path) -> str:
    digest = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def record(
    db: sqlite3.Connection,
    mission: str,
    capability: str,
    artifact_path: str | Path,
    verification: str = "pending",
    notes: str = "",
) -> str:
    if not mission.strip() or not capability.strip():
        raise ValueError("mission and capability must be non-empty")
    if verification not in {"pending", "passed", "failed"}:
        raise ValueError("verification must be pending, passed, or failed")
    path = Path(artifact_path)
    if not path.is_file():
        raise FileNotFoundError(path)
    digest = sha256_file(path)
    db.execute(
        """INSERT INTO evidence
        (mission, capability, artifact_path, sha256, verification, notes, created_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)""",
        (mission, capability, str(path), digest, verification, notes,
         datetime.now(timezone.utc).isoformat()),
    )
    db.commit()
    return digest


def verify_record(db: sqlite3.Connection, evidence_id: int) -> bool:
    row = db.execute(
        "SELECT artifact_path, sha256 FROM evidence WHERE id = ?", (evidence_id,)
    ).fetchone()
    if row is None:
        raise KeyError(f"unknown evidence id: {evidence_id}")
    path, expected = row
    actual = sha256_file(path) if Path(path).is_file() else None
    status = "passed" if actual == expected else "failed"
    db.execute("UPDATE evidence SET verification = ? WHERE id = ?", (status, evidence_id))
    db.commit()
    return status == "passed"


def list_evidence(db: sqlite3.Connection, mission: str | None = None) -> list[tuple]:
    query = (
        "SELECT id, mission, capability, artifact_path, sha256, verification, created_at "
        "FROM evidence"
    )
    if mission is not None:
        return db.execute(query + " WHERE mission = ? ORDER BY id", (mission,)).fetchall()
    return db.execute(query + " ORDER BY id").fetchall()
