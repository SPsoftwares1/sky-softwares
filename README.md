# Death Knight

**Death Knight (DK)** is a modular systems-engineering and agent-workflow project. It is designed to become a practical runtime and toolkit for mission tracking, automation, systems experiments, and an evidence-driven engineering portfolio.

## Modules

- **Crypt (Rust):** mission/task CLI and durable local state.
- **Grave Scheduler (C++):** initial worker-pool library scaffold; tests and validation pending.
- **Rune (Zig):** initial utility scaffold.
- **Necropolis:** planned runtime for agents, skills, tool boundaries and execution.
- **DK Language (DKL):** proposed DSL for polyglot mission plans.
- **Dread Architecture:** software/hardware co-design research, beginning with DDB-0 software simulation and resource-bounded experiments.
- **Computational Organs:** heterogeneous toolchain profiles; C++ performance organ, Rust safety/infrastructure, Python orchestration, and optional numerical, symbolic, GPU, data and formal tools.
- **Employment Engine:** workflows for researching roles, tracking applications and connecting requirements to portfolio evidence.

## Current status

**Crypt v0.1 scaffold:** mission creation, listing, completion, JSON persistence, and unit tests are implemented. CI is configured; hosted CI still needs verification.

**Dread Architecture:** research architecture and declarative DDB-0 simulation configuration committed. No physical board or RTL implementation is claimed.

## Quick start (Crypt)

```sh
cd crypt
cargo test
cargo run -- add "First mission"
cargo run -- list
```

See [architecture](docs/ARCHITECTURE.md), [roadmap](docs/ROADMAP.md), [employment engine](docs/EMPLOYMENT_ENGINE.md), [pattern atlas](docs/PATTERN_ATLAS.md), [DKL specification](dk-lang/DKL_SPEC.md), [polyglot ABI design](polyglot/ABI.md), [Dread Architecture](docs/DREAD_ARCHITECTURE.md), and [Computational Organs](docs/COMPUTATIONAL_ORGANS.md). See the [C++ performance organ roadmap](docs/CPP_PERFORMANCE_ORGAN_ROADMAP.md). The DDB-0 config is [here](dread/boards/dread-board.toml).

## Principles

- Prefer working software and verifiable tests over aspirational claims.
- Keep modules small, composable and documented.
- Track technical decisions and measured performance.
- Use automation with explicit permissions, bounded execution and observable results.

## License

MIT. See [LICENSE](LICENSE).
