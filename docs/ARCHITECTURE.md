# Architecture

Death Knight is organized around small, independently testable modules.

## Implemented foundations

- **Crypt:** Rust task/missions CLI, local persistence, status and history; DK-SUPPORTCRYPT incident triage capabilities.
- **DK Language:** Rust DKL v0.1 lexer, parser, AST, validation and CLI under `dk-lang/`; accepts declarative campaign plans and does not execute them.
- **Metal Catalyst Engine:** measured Rust strategy selector under `metal-catalyst/`; gates on verified correctness, regression-free results, selectivity and positive amortized savings. It assesses supplied trials and does not execute candidate code.

## In progress or planned

- **Grave Scheduler:** C++20 bounded worker pool, queue controls, cancellation and benchmarks.
- **Rune:** Zig utilities and parsing/memory experiments.
- **Necropolis:** runtime integration, DKL plan ingestion, capability policy, tool adapters, bounded agent execution and telemetry. The current DKL parser is only the input/validation layer.
- **Employment Engine:** role discovery, requirement mapping, project evidence and application tracking.

## Design constraints

1. Local-first data and clear data formats.
2. Explicit module boundaries.
3. Tests for behavior and failure cases.
4. Automation must be auditable and constrained.
5. Parsing is not authorization; dispatch requires an independent policy gate.
6. Avoid claiming performance without reproducible benchmarks.

Architecture evolves with working code. Components marked planned or in progress must not be represented as implemented.
