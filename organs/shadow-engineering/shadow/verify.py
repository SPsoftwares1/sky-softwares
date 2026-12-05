"""Deterministic artifact checks used before evidence is marked passed."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any


def verify_file_exists(path: str | Path) -> dict[str, Any]:
    target = Path(path)
    return {"check": "file_exists", "passed": target.is_file(), "target": str(target)}


def verify_json(path: str | Path, required_keys: tuple[str, ...] = ()) -> dict[str, Any]:
    target = Path(path)
    try:
        payload = json.loads(target.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        return {"check": "json_parse", "passed": False, "error": str(error)}
    missing = [key for key in required_keys if key not in payload]
    return {"check": "json_schema_minimum", "passed": not missing, "missing_keys": missing}


def verify_mission_plan(plan: dict[str, Any]) -> dict[str, Any]:
    packages = plan.get("work_packages", [])
    sequences = [package.get("sequence") for package in packages]
    valid = sequences == list(range(1, len(packages) + 1))
    positions = {package.get("capability"): package.get("sequence") for package in packages}
    for package in packages:
        for dependency in package.get("depends_on", ()):
            if dependency not in positions or positions[dependency] >= package["sequence"]:
                valid = False
    return {"check": "ordered_work_packages", "passed": valid, "package_count": len(packages)}
