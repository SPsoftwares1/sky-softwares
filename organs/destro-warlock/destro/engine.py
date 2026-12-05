"""Destro Warlock deterministic design-space screening for MechBot robot fleets.

This is a concept-stage sizing tool, not a substitute for CAD, FEA, controls,
electrical design, or a safety review. All values are explicit assumptions.
"""
from __future__ import annotations

from dataclasses import asdict, dataclass
from itertools import product
from math import ceil
from typing import Iterable


GRAVITY = 9.80665


@dataclass(frozen=True, slots=True)
class Archetype:
    name: str
    mission: str
    wheels: int
    payload_kg: tuple[float, ...]
    speed_mps: tuple[float, ...]
    battery_wh: tuple[float, ...]
    motor_torque_nm: tuple[float, ...]
    footprint_m2: tuple[float, ...]
    reach_m: tuple[float, ...]
    base_mass_kg: float
    grade_percent: float
    acceleration_mps2: float
    drivetrain_efficiency: float
    auxiliary_power_w: float


@dataclass(frozen=True, slots=True)
class Candidate:
    archetype: str
    mission: str
    payload_kg: float
    speed_mps: float
    battery_wh: float
    motor_torque_nm: float
    footprint_m2: float
    reach_m: float
    base_mass_kg: float
    required_wheel_torque_nm: float
    estimated_runtime_h: float
    estimated_power_w: float
    estimated_cost_index: float
    payload_margin_kg: float

    def objectives(self) -> tuple[float, ...]:
        # All objectives are maximized after sign normalization.
        return (
            self.payload_kg,
            self.estimated_runtime_h,
            self.speed_mps,
            self.reach_m,
            -self.footprint_m2,
            -self.estimated_cost_index,
        )


ARCHETYPES: tuple[Archetype, ...] = (
    Archetype(
        "ARION_MATRIARCH", "Mobile manipulation, fleet coordination, tool transport",
        4, (8.0, 15.0, 25.0), (0.6, 1.0, 1.4), (400.0, 700.0, 1000.0),
        (8.0, 14.0, 22.0), (0.45, 0.65, 0.85), (0.45, 0.7, 0.9),
        42.0, 8.0, 0.6, 0.78, 65.0,
    ),
    Archetype(
        "NEREID_SCOUT", "Inspection, mapping, inventory, sensor patrol",
        4, (2.0, 5.0, 8.0), (0.8, 1.2, 1.8), (180.0, 300.0, 500.0),
        (3.0, 6.0, 10.0), (0.22, 0.32, 0.42), (0.0,),
        18.0, 6.0, 0.8, 0.8, 35.0,
    ),
    Archetype(
        "OCEANUS_TITAN", "Heavy material movement and pallet-scale logistics",
        6, (80.0, 150.0, 250.0), (0.35, 0.6, 0.9), (900.0, 1500.0, 2400.0),
        (35.0, 60.0, 95.0), (1.2, 1.8, 2.4), (0.0,),
        180.0, 5.0, 0.35, 0.82, 120.0,
    ),
    Archetype(
        "LEVIATHAN_WORKCELL", "Stationary industrial manipulation and machine tending",
        0, (3.0, 8.0, 15.0), (0.0,), (0.0,), (0.0,), (0.8, 1.2, 1.8),
        (0.6, 1.0, 1.4), 95.0, 0.0, 0.0, 1.0, 0.0,
    ),
    Archetype(
        "SENTRY_INSPECTOR", "Fixed inspection, metrology, machine vision, safety monitoring",
        0, (0.5, 2.0, 5.0), (0.0,), (120.0, 240.0, 400.0), (0.0,),
        (0.12, 0.2, 0.3), (0.0,), 12.0, 0.0, 0.0, 1.0, 22.0,
    ),
    Archetype(
        "DISPENSER_LOGISTICS", "Parts kitting, replenishment, tool and consumable delivery",
        4, (15.0, 30.0, 50.0), (0.4, 0.7, 1.0), (500.0, 800.0, 1200.0),
        (12.0, 22.0, 35.0), (0.55, 0.8, 1.05), (0.0,),
        65.0, 7.0, 0.45, 0.8, 80.0,
    ),
    Archetype(
        "TELEPORTER_TRANSFER", "Conveyor handoff, docking, inter-cell transfer",
        4, (10.0, 25.0, 40.0), (0.3, 0.55, 0.8), (350.0, 600.0, 900.0),
        (10.0, 18.0, 28.0), (0.4, 0.6, 0.8), (0.0,),
        55.0, 4.0, 0.35, 0.8, 55.0,
    ),
)


def _required_wheel_torque(
    total_mass_kg: float, wheels: int, radius_m: float,
    grade_percent: float, acceleration_mps2: float, efficiency: float,
) -> float:
    if wheels == 0:
        return 0.0
    grade_force = total_mass_kg * GRAVITY * (grade_percent / 100.0)
    acceleration_force = total_mass_kg * acceleration_mps2
    return ((grade_force + acceleration_force) * radius_m) / (wheels * efficiency)


def enumerate_candidates(archetypes: Iterable[Archetype] = ARCHETYPES) -> list[Candidate]:
    """Exhaustively enumerate each declared discrete design grid."""
    results: list[Candidate] = []
    for spec in archetypes:
        dimensions = product(
            spec.payload_kg, spec.speed_mps, spec.battery_wh,
            spec.motor_torque_nm, spec.footprint_m2, spec.reach_m,
        )
        for payload, speed, battery, torque, footprint, reach in dimensions:
            total_mass = spec.base_mass_kg + payload
            if spec.wheels:
                # 100 mm effective wheel radius is an explicit screening assumption.
                required = _required_wheel_torque(
                    total_mass, spec.wheels, 0.1, spec.grade_percent,
                    spec.acceleration_mps2, spec.drivetrain_efficiency,
                )
                if torque < required:
                    continue
                traction_factor = min(1.0, torque / max(required, 1e-9))
                drive_power = total_mass * (0.18 + speed * 0.42) / spec.drivetrain_efficiency
                power = spec.auxiliary_power_w + drive_power
                runtime = (battery / power) if power > 0 else 0.0
                if traction_factor < 1.0:
                    continue
            else:
                required = 0.0
                power = spec.auxiliary_power_w
                runtime = battery / power if power > 0 else 0.0

            cost = (
                spec.base_mass_kg * 0.7 + payload * 1.8 + battery * 0.035
                + torque * max(spec.wheels, 1) * 0.9
                + footprint * 18.0 + reach * 12.0
            )
            results.append(Candidate(
                archetype=spec.name, mission=spec.mission, payload_kg=payload,
                speed_mps=speed, battery_wh=battery, motor_torque_nm=torque,
                footprint_m2=footprint, reach_m=reach, base_mass_kg=spec.base_mass_kg,
                required_wheel_torque_nm=required, estimated_runtime_h=runtime,
                estimated_power_w=power, estimated_cost_index=cost,
                payload_margin_kg=payload,
            ))
    return results


def dominates(left: Candidate, right: Candidate) -> bool:
    a, b = left.objectives(), right.objectives()
    return all(x >= y for x, y in zip(a, b)) and any(x > y for x, y in zip(a, b))


def pareto_frontier(candidates: Iterable[Candidate]) -> list[Candidate]:
    """Return non-dominated candidates within each archetype.

    Different robot classes solve different missions, so a stationary inspection
    node must not dominate a mobile material-handling platform merely because its
    footprint or cost is smaller.
    """
    groups: dict[str, list[Candidate]] = {}
    for candidate in candidates:
        groups.setdefault(candidate.archetype, []).append(candidate)
    frontier: list[Candidate] = []
    for items in groups.values():
        frontier.extend(
            candidate for i, candidate in enumerate(items)
            if not any(dominates(other, candidate) for j, other in enumerate(items) if i != j)
        )
    return sorted(frontier, key=lambda c: (c.archetype, c.estimated_cost_index, c.payload_kg))


def rank_candidates(candidates: Iterable[Candidate], limit: int = 5) -> list[Candidate]:
    if limit < 1:
        raise ValueError("limit must be positive")
    items = list(candidates)
    if not items:
        return []
    frontier = pareto_frontier(items)
    # Transparent normalized score; no learned or hidden ranking weights.
    fields = [
        (lambda c: c.payload_kg, 0.25),
        (lambda c: c.estimated_runtime_h, 0.20),
        (lambda c: c.speed_mps, 0.10),
        (lambda c: c.reach_m, 0.10),
        (lambda c: -c.footprint_m2, 0.15),
        (lambda c: -c.estimated_cost_index, 0.20),
    ]
    bounds = [(min(f(c) for c in frontier), max(f(c) for c in frontier)) for f, _ in fields]

    def score(candidate: Candidate) -> float:
        total = 0.0
        for (fn, weight), (low, high) in zip(fields, bounds):
            value = fn(candidate)
            normalized = 1.0 if high == low else (value - low) / (high - low)
            total += weight * normalized
        return total

    return sorted(frontier, key=lambda c: (-score(c), c.archetype, c.estimated_cost_index))[:limit]


def fleet_blueprint() -> dict[str, object]:
    return {
        "fleet": "NEPTUNE_ROBYTE_FLEET",
        "design_authority": "DESTRO_WARLOCK",
        "mother_robyte": "ARION_MATRIARCH",
        "classes": [
            {"name": "ARION_MATRIARCH", "role": "mobile manipulation and fleet coordination", "count_target": 1},
            {"name": "NEREID_SCOUT", "role": "inspection, mapping, inventory", "count_target": 3},
            {"name": "OCEANUS_TITAN", "role": "heavy material transport", "count_target": 2},
            {"name": "LEVIATHAN_WORKCELL", "role": "stationary manipulation and machine tending", "count_target": 2},
            {"name": "SENTRY_INSPECTOR", "role": "fixed inspection and machine vision", "count_target": 4},
            {"name": "DISPENSER_LOGISTICS", "role": "parts kitting and replenishment", "count_target": 2},
            {"name": "TELEPORTER_TRANSFER", "role": "docking and inter-cell transfer", "count_target": 2},
        ],
        "fleet_total_target": 16,
        "status": "CONCEPT_DESIGN_NOT_HARDWARE_VALIDATED",
    }
