# Architecture

Death Knight is organized around small, independently testable modules.

## Planned components

- **Crypt:** task/missions, local persistence, CLI, status and history.
- **Grave Scheduler:** C++ scheduling primitives, worker pool, queue controls, benchmarks.
- **Rune:** Zig utilities and parsing/memory experiments.
- **Necropolis:** runtime integration, mission contracts, tool adapters, agent execution and telemetry.
- **Employment Engine:** role discovery, requirement mapping, project evidence and application tracking.

## Design constraints

1. Local-first data and clear data formats.
2. Explicit module boundaries.
3. Tests for behavior and failure cases.
4. Automation must be auditable and constrained.
5. Avoid claiming performance without reproducible benchmarks.

The initial implementation will be deliberately small; architecture evolves with working code.
