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
    packages = plan.get("work_packages")
    if not isinstance(packages, list) or not packages:
        return {"check": "ordered_work_packages", "passed": False, "package_count": 0}

    sequences = [package.get("sequence") if isinstance(package, dict) else None for package in packages]
    valid = sequences == list(range(1, len(packages) + 1))
    positions = {
        package.get("capability"): package.get("sequence")
        for package in packages
        if isinstance(package, dict) and isinstance(package.get("capability"), str)
    }
    for package in packages:
        if not isinstance(package, dict):
            valid = False
            continue
        dependencies = package.get("depends_on", ())
        if not isinstance(dependencies, (list, tuple)):
            valid = False
            continue
        sequence = package.get("sequence")
        for dependency in dependencies:
            dependency_sequence = positions.get(dependency)
            if dependency_sequence is None or not isinstance(sequence, int) or dependency_sequence >= sequence:
                valid = False
    return {
        "check": "ordered_work_packages",
        "passed": valid,
        "package_count": len(packages),
    }
