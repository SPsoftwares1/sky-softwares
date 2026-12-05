"""Mission-to-work-package compiler for the SHADOW capability ontology."""

from __future__ import annotations

from dataclasses import asdict, dataclass
from typing import Any

from .ontology import build_path
from .roles import ROLE_BY_ID


@dataclass(frozen=True)
class WorkPackage:
    sequence: int
    title: str
    capability: str
    objective: str
    acceptance: str
    artifact: str
    depends_on: tuple[str, ...]


def plan_mission(mission: dict[str, Any]) -> dict[str, Any]:
    name = mission.get("name")
    outcome = mission.get("outcome")
    selected = mission.get("role_tracks", ["fdse", "fdai", "infra", "reliability", "security"])
    if not isinstance(name, str) or not name.strip():
        raise ValueError("mission.name must be a non-empty string")
    if not isinstance(outcome, str) or not outcome.strip():
        raise ValueError("mission.outcome must be a non-empty string")
    if not isinstance(selected, list) or not selected:
        raise ValueError("mission.role_tracks must be a non-empty list")
    if any(not isinstance(role_id, str) for role_id in selected):
        raise ValueError("mission.role_tracks entries must be strings")
    unknown = sorted(set(selected) - ROLE_BY_ID.keys())
    if unknown:
        raise ValueError(f"unknown role tracks: {', '.join(unknown)}")

    targets: list[str] = []
    for role_id in selected:
        targets.extend(ROLE_BY_ID[role_id].capabilities)
    capabilities = build_path(targets)
    packages = []
    for sequence, capability in enumerate(capabilities, 1):
        dependencies = tuple(
            dependency for dependency in _dependencies(capability)
            if dependency in capabilities
        )
        packages.append(WorkPackage(
            sequence=sequence,
            title=capability.replace("_", " ").title(),
            capability=capability,
            objective=f"Establish {capability.replace('_', ' ')} for {name}",
            acceptance=f"Produce the declared artifact and pass a reproducible check for {capability}.",
            artifact=f"artifacts/{sequence:02d}_{capability}.json",
            depends_on=dependencies,
        ))
    return {
        "mission": name,
        "outcome": outcome,
        "role_tracks": selected,
        "work_packages": [asdict(package) for package in packages],
    }


def _dependencies(capability: str) -> tuple[str, ...]:
    from .ontology import DEPENDENCIES
    return DEPENDENCIES[capability]
