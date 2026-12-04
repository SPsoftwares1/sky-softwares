"""ΖΕΥΣ runtime: deterministic, permissioned execution of mission capabilities.

The runtime deliberately does not call an LLM or execute arbitrary shell commands.
Models propose MissionCalls; registered capabilities perform bounded work.
"""
from __future__ import annotations

from dataclasses import dataclass
from enum import Enum
from threading import Event
from typing import Any, Callable, Iterable, Mapping

from .core import CyclopsReview, dike_verdict


class TaskState(str, Enum):
    SUCCEEDED = "succeeded"
    FAILED = "failed"
    BLOCKED = "blocked"
    CANCELLED = "cancelled"


@dataclass(frozen=True)
class MissionCall:
    task_id: str
    capability: str
    payload: Mapping[str, Any]
    depends_on: tuple[str, ...] = ()


@dataclass(frozen=True)
class RegisteredCapability:
    name: str
    handler: Callable[[Mapping[str, Any]], Any]
    permitted: bool = True
    requires_dike: bool = False


@dataclass(frozen=True)
class TaskOutcome:
    task_id: str
    state: TaskState
    value: Any = None
    error: str | None = None


@dataclass(frozen=True)
class RuntimeEvent:
    sequence: int
    task_id: str
    event: str
    detail: str = ""


@dataclass(frozen=True)
class MissionReport:
    outcomes: tuple[TaskOutcome, ...]
    events: tuple[RuntimeEvent, ...]

    @property
    def succeeded(self) -> bool:
        return bool(self.outcomes) and all(
            item.state == TaskState.SUCCEEDED for item in self.outcomes
        )


class CapabilityRegistry:
    """Explicit allowlist; duplicate names are rejected rather than shadowed."""

    def __init__(self, capabilities: Iterable[RegisteredCapability] = ()) -> None:
        self._items: dict[str, RegisteredCapability] = {}
        for capability in capabilities:
            self.register(capability)

    def register(self, capability: RegisteredCapability) -> None:
        if not capability.name or capability.name in self._items:
            raise ValueError("capability name must be non-empty and unique")
        self._items[capability.name] = capability

    def resolve(self, name: str) -> RegisteredCapability:
        capability = self._items.get(name)
        if capability is None or not capability.permitted:
            raise PermissionError(f"capability absent or denied: {name}")
        return capability


class ZeusRuntime:
    """Run a mission in dependency order with fail-closed Δίκη checks."""

    def __init__(
        self,
        registry: CapabilityRegistry,
        *,
        max_steps: int = 64,
    ) -> None:
        if max_steps < 1:
            raise ValueError("max_steps must be at least one")
        self.registry = registry
        self.max_steps = max_steps

    @staticmethod
    def _ordered(calls: tuple[MissionCall, ...]) -> tuple[MissionCall, ...]:
        by_id = {call.task_id: call for call in calls}
        if len(by_id) != len(calls) or any(not call.task_id for call in calls):
            raise ValueError("mission task IDs must be non-empty and unique")
        for call in calls:
            missing = set(call.depends_on) - by_id.keys()
            if missing:
                raise ValueError(f"{call.task_id} has unknown dependencies: {sorted(missing)}")

        pending = {call.task_id: set(call.depends_on) for call in calls}
        ordered: list[MissionCall] = []
        while pending:
            ready = [call.task_id for call in calls
                     if call.task_id in pending and not pending[call.task_id]]
            if not ready:
                raise ValueError("mission dependency cycle detected")
            for task_id in ready:
                ordered.append(by_id[task_id])
                del pending[task_id]
            for dependencies in pending.values():
                dependencies.difference_update(ready)
        return tuple(ordered)

    def run(
        self,
        calls: Iterable[MissionCall],
        *,
        reviews: Iterable[CyclopsReview] = (),
        cancel: Event | None = None,
    ) -> MissionReport:
        calls = tuple(calls)
        if len(calls) > self.max_steps:
            raise ValueError(f"mission exceeds max_steps={self.max_steps}")
        ordered = self._ordered(calls)
        authorized = dike_verdict(reviews)
        cancel = cancel or Event()
        outcomes: dict[str, TaskOutcome] = {}
        events: list[RuntimeEvent] = []

        def emit(task_id: str, event: str, detail: str = "") -> None:
            events.append(RuntimeEvent(len(events), task_id, event, detail))

        for call in ordered:
            if cancel.is_set():
                outcome = TaskOutcome(call.task_id, TaskState.CANCELLED,
                                      error="mission cancelled before execution")
                outcomes[call.task_id] = outcome
                emit(call.task_id, "cancelled")
                continue

            failed_dependencies = [
                dependency for dependency in call.depends_on
                if outcomes[dependency].state != TaskState.SUCCEEDED
            ]
            if failed_dependencies:
                detail = f"dependencies did not succeed: {failed_dependencies}"
                outcomes[call.task_id] = TaskOutcome(
                    call.task_id, TaskState.BLOCKED, error=detail
                )
                emit(call.task_id, "blocked", detail)
                continue

            try:
                capability = self.registry.resolve(call.capability)
                if capability.requires_dike and not authorized:
                    raise PermissionError("Δίκη authorization requires three clean Cyclops reviews")
                emit(call.task_id, "started", capability.name)
                value = capability.handler(call.payload)
                outcomes[call.task_id] = TaskOutcome(
                    call.task_id, TaskState.SUCCEEDED, value=value
                )
                emit(call.task_id, "succeeded")
            except Exception as exc:
                detail = f"{type(exc).__name__}: {exc}"
                outcomes[call.task_id] = TaskOutcome(
                    call.task_id, TaskState.FAILED, error=detail
                )
                emit(call.task_id, "failed", detail)

        return MissionReport(
            outcomes=tuple(outcomes[call.task_id] for call in ordered),
            events=tuple(events),
        )
