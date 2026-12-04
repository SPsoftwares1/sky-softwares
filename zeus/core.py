"""ΖΕΥΣ — deterministic reference kernel for Zeus Bolt.

The mythology is the public architecture vocabulary; these classes make its
mechanics executable. No model, network, shell, or implicit tool access lives here.
"""
from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import dataclass, field
from enum import Enum
from threading import Event
from typing import Callable, Iterable, TypeVar


class Law(str, Enum):
    KOSMOS = "Κόσμος"          # Order: mission structure and dependencies
    FORTIO = "Φορτίο"          # Charge: evidence accumulation
    ASTRAPE = "Ἀστραπή"        # Lightning: capability routing
    KERAUNOKTYPOS = "Κεραυνοκτύπος"  # Thunderclap: interruption/cancellation
    KATAIGIDA = "Καταιγίδα"    # Storm: bounded parallel work
    CHRYSE_TOME = "Χρυσῆ Τομή" # Golden Ratio: context budgeting
    DIKE = "Δίκη"              # Justice: verification and authorization


CYCLOPES = ("Brontes", "Steropes", "Arges")
STACK_TTL_SECONDS = 5.0
MAX_CHARGES = 3
GOLDEN_RATIO = (1.0 + 5.0 ** 0.5) / 2.0


@dataclass(frozen=True)
class Charge:
    cyclops: str
    evidence_id: str
    applied_at: float
    expires_at: float


@dataclass
class ChargeLedger:
    """Per-target FIFO charge stacks with independent five-second expiry."""

    ttl_seconds: float = STACK_TTL_SECONDS
    max_charges: int = MAX_CHARGES
    _targets: dict[str, list[Charge]] = field(default_factory=dict)

    def _live(self, target: str, now: float) -> list[Charge]:
        live = [c for c in self._targets.get(target, []) if now < c.expires_at]
        self._targets[target] = live
        return live

    def apply(self, target: str, cyclops: str, evidence_id: str, now: float) -> int:
        if not target or not evidence_id:
            raise ValueError("target and evidence_id must be non-empty")
        if cyclops not in CYCLOPES:
            raise ValueError(f"unknown Cyclops: {cyclops}")
        live = self._live(target, now)
        # A repeated evidence event cannot manufacture another stack.
        if any(c.evidence_id == evidence_id for c in live):
            return len(live)
        if any(c.cyclops == cyclops for c in live):
            raise ValueError(f"{cyclops} already contributed a live charge")
        live.append(Charge(cyclops, evidence_id, now, now + self.ttl_seconds))
        if len(live) > self.max_charges:
            live.pop(0)
        self._targets[target] = live
        return len(live)

    def charges(self, target: str, now: float) -> tuple[Charge, ...]:
        return tuple(self._live(target, now))

    def count(self, target: str, now: float) -> int:
        return len(self._live(target, now))

    def damage_scalar(self, target: str, now: float) -> float:
        return 1.0 + 0.15 * self.count(target, now)

    def detonate(self, target: str, now: float, dike_authorized: bool) -> "Detonation":
        n = self.count(target, now)
        if n != self.max_charges:
            raise PermissionError(f"Full Keraunos requires 3 live charges; found {n}")
        if not dike_authorized:
            raise PermissionError("Δίκη authorization is required before Detonate Charge")
        damage_scalar = 1.0 + 0.15 * n
        self._targets[target] = []
        return Detonation(target, n, damage_scalar, stun_seconds=0.5)


@dataclass(frozen=True)
class Detonation:
    target: str
    charges_consumed: int
    damage_scalar: float
    stun_seconds: float


@dataclass(frozen=True)
class MissionTask:
    task_id: str
    description: str
    depends_on: tuple[str, ...] = ()


class MissionGraph:
    """Κόσμος: dependency graph with deterministic topological ordering."""

    def __init__(self) -> None:
        self._tasks: dict[str, MissionTask] = {}

    def add(self, task: MissionTask) -> None:
        if not task.task_id or task.task_id in self._tasks:
            raise ValueError("task_id must be non-empty and unique")
        missing = set(task.depends_on) - self._tasks.keys()
        if missing:
            raise ValueError(f"dependencies must exist before task: {sorted(missing)}")
        self._tasks[task.task_id] = task
        try:
            self.topological_order()
        except ValueError:
            del self._tasks[task.task_id]
            raise

    def topological_order(self) -> tuple[str, ...]:
        pending = {k: set(v.depends_on) for k, v in self._tasks.items()}
        result: list[str] = []
        while pending:
            ready = sorted(k for k, deps in pending.items() if not deps)
            if not ready:
                raise ValueError("mission graph contains a dependency cycle")
            for key in ready:
                result.append(key)
                del pending[key]
            for deps in pending.values():
                deps.difference_update(ready)
        return tuple(result)

    def __len__(self) -> int:
        return len(self._tasks)


@dataclass(frozen=True)
class CyclopsReview:
    reviewer: str
    passed: bool
    findings: tuple[str, ...] = ()


def dike_verdict(reviews: Iterable[CyclopsReview], required: int = 3) -> bool:
    """Require all three named Cyclopes to pass; missing reviews fail closed."""
    reviews = tuple(reviews)
    by_name = {r.reviewer: r for r in reviews}
    return (
        required == 3
        and set(by_name) == set(CYCLOPES)
        and all(by_name[name].passed and not by_name[name].findings for name in CYCLOPES)
    )


def allocate_context(total_tokens: int) -> tuple[int, int]:
    """Χρυσῆ Τομή: 61.8% mission-critical, remainder supporting context."""
    if total_tokens < 0:
        raise ValueError("total_tokens cannot be negative")
    mission = round(total_tokens / GOLDEN_RATIO)
    return mission, total_tokens - mission


@dataclass(frozen=True)
class ToolCapability:
    name: str
    permitted: bool


def route_capability(capabilities: Iterable[ToolCapability], requested: str) -> ToolCapability:
    """Ἀστραπή: route only to a capability explicitly registered and permitted."""
    matches = [c for c in capabilities if c.name == requested and c.permitted]
    if len(matches) != 1:
        raise PermissionError(f"capability is absent, ambiguous, or not permitted: {requested}")
    return matches[0]


def thunderclap(cancel_signal: Event) -> bool:
    """Κεραυνοκτύπος: signal cancellation of active work."""
    was_set = cancel_signal.is_set()
    cancel_signal.set()
    return not was_set


T = TypeVar("T")
R = TypeVar("R")


@dataclass(frozen=True)
class StormResult:
    index: int
    value: object | None = None
    error: str | None = None


def lightning_storm(
    jobs: Iterable[T],
    operation: Callable[[T], R],
    max_parallel: int = 3,
) -> tuple[StormResult, ...]:
    """Καταιγίδα: run independent jobs with a hard concurrency bound."""
    jobs = tuple(jobs)
    if max_parallel < 1:
        raise ValueError("max_parallel must be at least one")
    results: dict[int, StormResult] = {}
    with ThreadPoolExecutor(max_workers=max_parallel) as pool:
        futures = {pool.submit(operation, job): i for i, job in enumerate(jobs)}
        for future in as_completed(futures):
            index = futures[future]
            try:
                results[index] = StormResult(index=index, value=future.result())
            except Exception as exc:  # preserve per-bolt failure; do not hide it
                results[index] = StormResult(index=index, error=f"{type(exc).__name__}: {exc}")
    return tuple(results[i] for i in range(len(jobs)))


MILESIAN = {
    "α": 1, "β": 2, "γ": 3, "δ": 4, "ε": 5, "ϛ": 6, "ζ": 7, "η": 8, "θ": 9,
    "ι": 10, "κ": 20, "λ": 30, "μ": 40, "ν": 50, "ξ": 60, "ο": 70, "π": 80, "ϟ": 90,
    "ρ": 100, "σ": 200, "τ": 300, "υ": 400, "φ": 500, "χ": 600, "ψ": 700, "ω": 800, "ϡ": 900,
}


def milesian_value(numeral: str) -> int:
    """Decode a simple Milesian numeral (1–999); ignores the numeral mark ʹ."""
    total = 0
    for char in numeral.replace("ʹ", "").replace("'", ""):
        if char not in MILESIAN:
            raise ValueError(f"unsupported Milesian numeral character: {char}")
        total += MILESIAN[char]
    return total


def milesian_encode(value: int) -> str:
    """Encode an additive Milesian numeral from 1 through 999."""
    if not 1 <= value <= 999:
        raise ValueError("value must be between 1 and 999")
    parts: list[str] = []
    for amount, symbol in (
        (900, "ϡ"), (800, "ω"), (700, "ψ"), (600, "χ"), (500, "φ"),
        (400, "υ"), (300, "τ"), (200, "σ"), (100, "ρ"),
        (90, "ϟ"), (80, "π"), (70, "ο"), (60, "ξ"), (50, "ν"),
        (40, "μ"), (30, "λ"), (20, "κ"), (10, "ι"),
        (9, "θ"), (8, "η"), (7, "ζ"), (6, "ϛ"), (5, "ε"),
        (4, "δ"), (3, "γ"), (2, "β"), (1, "α"),
    ):
        while value >= amount:
            parts.append(symbol)
            value -= amount
    return "".join(parts)
