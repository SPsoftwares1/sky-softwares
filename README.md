# Death Knight

**Death Knight (DK)** is a modular systems-engineering and agent-workflow project. It is designed to become a practical runtime and toolkit for mission tracking, automation, systems experiments, and an evidence-driven engineering portfolio.

## Modules

- **Crypt (Rust):** mission/task CLI and durable local state.
- **Grave Scheduler (C++):** initial worker-pool library scaffold committed; tests and validation pending.
- **Rune (Zig):** initial Zig utility scaffold committed; implementation is minimal.
- **Necropolis:** planned modular runtime for agents, skills, tool boundaries and execution.\n- **DK Language (DKL):** proposed DSL for polyglot mission plans, specification and sample committed.
- **Employment Engine:** workflows for researching roles, tracking applications and connecting requirements to portfolio evidence.

## Current status

**Crypt v0.1 scaffold:** mission creation, listing, completion, JSON persistence, and unit tests are implemented. CI is configured; the first hosted CI run still needs verification.

## Quick start (Crypt)

```sh
cd crypt
cargo test
cargo run -- add "First mission"
cargo run -- list
```

See [architecture](docs/ARCHITECTURE.md), [roadmap](docs/ROADMAP.md), [employment engine](docs/EMPLOYMENT_ENGINE.md), the [pattern atlas](docs/PATTERN_ATLAS.md), [DKL specification](dk-lang/DKL_SPEC.md), and [polyglot ABI design](polyglot/ABI.md).

## Principles

- Prefer working software and verifiable tests over aspirational claims.
- Keep modules small, composable and documented.
- Track technical decisions and measured performance.
- Use automation with explicit permissions, bounded execution and observable results.

## License

MIT. See [LICENSE](LICENSE).
