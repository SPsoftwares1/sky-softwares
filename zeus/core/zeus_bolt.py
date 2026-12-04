"""Deterministic reference kernel for the ZEUS Bolt control protocol."""
from __future__ import annotations

from dataclasses import dataclass, field
from enum import Enum
from math import floor
from typing import Iterable

PHI = 1.618033988749895
CHARGE_TTL_SECONDS = 5.0
MAX_CHARGES = 3

# Capability names are identifiers, not arbitrary executable commands.
DEFAULT_CAPABILITIES = {
    "egglog_rewrite": "symbolic.egglog",
    "symbolic_verify": "symbolic.dread_math",
    "repo_read": "repository.read",
    "repo_patch": "repository.patch",
    "run_tests": "verification.tests",
}


class Law(str, Enum):
    KOSMOS = "Κόσμος"
    PHORTIO = "Φορτίο"
    ASTRAPE = "Ἀστραπή"
    KERAUNOKTYPS = "Κεραυνόκτυπος"
    KATAIGIDA = "Καταιγίδα"
    CHRYSE_TOME = "Χρυσῆ Τομή"
    DIKE = "Δίκη"


class Ability(str, Enum):
    CHAIN_LIGHTNING = "Chain Lightning"
    THUNDERCLAP = "Thunderclap"
    DETONATE_CHARGE = "Detonate Charge"
    LIGHTNING_STORM = "Lightning Storm"


class State(str, Enum):
    DORMANT = "Dormant"
    OBSERVING = "Observing"
    CHARGED = "Charged"
    STRIKE_READY = "StrikeReady"
    EXECUTING = "Executing"
    VERIFYING = "Verifying"
    COMPLETE = "Complete"
    INTERRUPTED = "Interrupted"
    FAILED = "Failed"


@dataclass(frozen=True)
class Charge:
    source: str
    timestamp: float
    evidence_id: str


@dataclass
class ChargeStack:
    ttl: float = CHARGE_TTL_SECONDS
    maximum: int = MAX_CHARGES
    charges: list[Charge] = field(default_factory=list)

    def add(self, source: str, timestamp: float, evidence_id: str) -> int:
        self.expire(timestamp)
        if not source or not evidence_id:
            raise ValueError("charge requires source and evidence_id")
        if any(c.evidence_id == evidence_id for c in self.charges):
            return len(self.charges)
        self.charges.append(Charge(source, timestamp, evidence_id))
        self.charges = self.charges[-self.maximum:]
        return len(self.charges)

    def expire(self, now: float) -> int:
        before = len(self.charges)
        self.charges = [c for c in self.charges if 0 <= now - c.timestamp < self.ttl]
        return before - len(self.charges)

    @property
    def count(self) -> int:
        return len(self.charges)

    @property
    def multiplier(self) -> float:
        return 1.0 + 0.15 * self.count

    @property
    def full_keraunos(self) -> bool:
        return self.count == self.maximum


@dataclass(frozen=True)
class ContextAllocation:
    core_tokens: int
    auxiliary_tokens: int


def allocate_context(total_tokens: int) -> ContextAllocation:
    """Allocate 61.8% of context to mission-critical evidence, 38.2% to support."""
    if total_tokens < 0:
        raise ValueError("token budget cannot be negative")
    core = floor(total_tokens / PHI)
    return ContextAllocation(core, total_tokens - core)


def greek_numeral(number: int) -> str:
    """Encode positive integers 1..9999 using additive Milesian numerals."""
    if not 1 <= number <= 9999:
        raise ValueError("Greek numeral range is 1..9999")
    ones = ["", "α", "β", "γ", "δ", "ε", "ϛ", "ζ", "η", "θ"]
    tens = ["", "ι", "κ", "λ", "μ", "ν", "ξ", "ο", "π", "ϟ"]
    hundreds = ["", "ρ", "σ", "τ", "υ", "φ", "χ", "ψ", "ω", "ϡ"]
    thousands, rem = divmod(number, 1000)
    h, rem = divmod(rem, 100)
    t, o = divmod(rem, 10)
    return ("͵" + ones[thousands] if thousands else "") + hundreds[h] + tens[t] + ones[o] + "ʹ"


def route_capability(tool_name: str, capabilities: dict[str, str] | None = None) -> str:
    """Astrapē: exact allow-list routing; never infer a fallback tool."""
    routes = DEFAULT_CAPABILITIES if capabilities is None else capabilities
    if tool_name not in routes:
        raise ValueError(f"Astrapē rejects undeclared capability: {tool_name}")
    return routes[tool_name]


@dataclass(frozen=True)
class MissionNode:
    node_id: str
    dependencies: tuple[str, ...] = ()


def validate_kosmos(nodes: Iterable[MissionNode]) -> list[str]:
    """Kosmos: validate a mission DAG and return dependency-first order."""
    items = {n.node_id: n for n in nodes}
    if not items:
        raise ValueError("Kosmos requires at least one mission node")
    for node in items.values():
        missing = set(node.dependencies) - items.keys()
        if missing:
            raise ValueError(f"{node.node_id}: missing dependencies {sorted(missing)}")
    visiting: set[str] = set()
    visited: set[str] = set()
    order: list[str] = []

    def visit(node_id: str) -> None:
        if node_id in visiting:
            raise ValueError(f"Kosmos cycle detected at {node_id}")
        if node_id in visited:
            return
        visiting.add(node_id)
        for dep in items[node_id].dependencies:
            visit(dep)
        visiting.remove(node_id)
        visited.add(node_id)
        order.append(node_id)

    for key in items:
        visit(key)
    return order


@dataclass
class ZeusBolt:
    mission_id: str
    charges: ChargeStack = field(default_factory=ChargeStack)
    state: State = State.DORMANT
    active_actions: set[str] = field(default_factory=set)
    evidence: list[str] = field(default_factory=list)

    def observe(self, source: str, evidence_id: str, now: float) -> State:
        self.state = State.OBSERVING
        self.charges.add(source, now, evidence_id)
        self.evidence.append(evidence_id)
        self.state = State.STRIKE_READY if self.charges.full_keraunos else State.CHARGED
        return self.state

    def ability(self, ability: Ability, *, now: float, safe: bool = False,
                independent_tasks: int = 0, concurrency_limit: int = 4) -> dict:
        self.charges.expire(now)
        if concurrency_limit < 1:
            raise ValueError("concurrency_limit must be positive")
        if ability is Ability.CHAIN_LIGHTNING:
            if independent_tasks < 1:
                raise ValueError("Chain Lightning requires at least one task")
            return {"route": "dependency_fanout", "tasks": independent_tasks,
                    "max_concurrency": min(independent_tasks, concurrency_limit)}
        if ability is Ability.THUNDERCLAP:
            cancelled = sorted(self.active_actions)
            self.active_actions.clear()
            self.state = State.INTERRUPTED
            return {"interrupt": True, "cancelled": cancelled}
        if ability is Ability.LIGHTNING_STORM:
            if independent_tasks < 1:
                raise ValueError("Lightning Storm requires independent probes")
            return {"route": "bounded_parallel_probes", "tasks": independent_tasks,
                    "max_concurrency": min(independent_tasks, concurrency_limit)}
        if ability is Ability.DETONATE_CHARGE:
            if not self.charges.full_keraunos:
                return {"authorized": False, "reason": "Full Keraunos requires three live charges",
                        "charges": self.charges.count, "state": self.state.value}
            if not safe:
                return {"authorized": False, "reason": "Dike safety gate not satisfied",
                        "charges": self.charges.count, "state": self.state.value}
            self.state = State.EXECUTING
            return {"authorized": True, "strike": "Keraunos", "multiplier": self.charges.multiplier,
                    "evidence": list(self.evidence)}
        raise ValueError(f"Unknown Zeus ability: {ability}")

    def verify(self, checks: dict[str, bool]) -> State:
        self.state = State.VERIFYING
        self.state = State.COMPLETE if checks and all(checks.values()) else State.FAILED
        return self.state


def cyclopes_review() -> tuple[str, ...]:
    return ("Brontes: correctness and architecture",
            "Steropes: security and tool-boundary integrity",
            "Arges: performance, resource budgets, and observability")
