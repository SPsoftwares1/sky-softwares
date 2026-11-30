# Death Knight (DK)

**Death Knight is a systems-engineering laboratory and portfolio—not a finished agent platform.** Its aim is to turn ambitious ideas into small, testable programs, repeatable experiments, and public engineering evidence.

The repository brings Rust, C++, Zig and a proposed mission DSL into one evolving project. It is organized around a simple rule: **build, measure, verify, then expand.**

## What exists today

| Component | State | What it demonstrates |
|---|---|---|
| **Crypt (Rust)** | MVP scaffold | CLI mission ledger, JSON persistence, add/list/complete commands and unit tests |
| **Grave Scheduler (C++)** | Scaffold | C++20 worker pool with task submission, queue and shutdown; validation still pending |
| **Rune (Zig)** | Bootstrap | Minimal Zig executable; not yet a useful tool |
| **DK Language (DKL)** | Spec/example | Proposed language for describing cross-language missions; no parser yet |
| **Dread Architecture** | Research/spec | Software-first co-design roadmap and DDB-0 declarative simulation configuration |
| **Computational Organs** | Architecture | Language/tool roles and a planned comparative performance workflow |
| **Necropolis** | Planned | Permissioned agent runtime and tool/skill interfaces |
| **Employment Engine** | Planned | Job analysis, skills gaps and portfolio evidence mapping |

<text>Implementation status is deliberately conservative: documentation and scaffolds are not presented as completed systems.</text>

## Start with Crypt

Requires Rust and Cargo.

```sh
cd crypt
cargo test
cargo run -- add "Build the next DK milestone"
cargo run -- list
cargo run -- complete 1
```

Crypt stores its ledger in `missions.json` by default. Set `DK_CRYPT_FILE` to use a different path.

## Architecture

```mermaid
flowchart TD
  C[Crypt: mission ledger] --> M[Mission contracts]
  M --> N[Necropolis: planned runtime]
  N --> R[Tool and skill boundaries]
  R --> E[Execution and telemetry]
  S[Computational organs] --> N
  S --> B[Benchmark experiments]
  B --> D[Dread Architecture]
  D --> H[Simulation and hardware research]
  J[Employment Engine] --> M
  J --> P[Portfolio evidence]
```

## Engineering focus

- **Rust:** safety-oriented infrastructure, state and runtime foundations.
- **C++:** performance kernels, worker scheduling, simulation and systems experiments.
- **Zig:** lightweight native utilities and bootstrap experiments.
- **Python / numerical tools:** experiment orchestration and analysis where useful.
- **Verification:** tests, contracts, reproducible inputs and explicit budgets.

The computational-organ design is a set of roles, not a mandatory dependency stack. Performance claims must come from reproducible measurements.

## Current priority

1. Validate the existing Rust and C++ scaffolds.
2. Create an apples-to-apples Rust/C++ benchmark with correctness checks and documented methodology.
3. Add DDB-0 software board and workload experiments.
4. Evolve Crypt into explicit mission contracts and DKL validation.
5. Build agent execution only behind permissions, budgets and observable interfaces.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Roadmap](docs/ROADMAP.md)
- [Employment Engine](docs/EMPLOYMENT_ENGINE.md)
- [Pattern Atlas](docs/PATTERN_ATLAS.md)
- [DK Language specification](dk-lang/DKL_SPEC.md)
- [Polyglot ABI design](polyglot/ABI.md)
- [Dread Architecture](docs/DREAD_ARCHITECTURE.md)
- [Computational Organs](docs/COMPUTATIONAL_ORGANS.md)
- [C++ performance organ roadmap](docs/CPP_PERFORMANCE_ORGAN_ROADMAP.md)

## Contributing / project principles

- Prefer working, testable increments to claims of capability.
- Keep experiments reproducible and record limitations.
- Use least privilege, bounded execution and human review for consequential actions.
- Treat agent-generated code and output as untrusted until validated.

## License

MIT — see [LICENSE](LICENSE).
