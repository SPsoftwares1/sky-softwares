# Death Knight

<p align="center">
  <strong>A systems-engineering laboratory for runtimes, native computing, and reproducible experiments.</strong>
</p>

Death Knight (DK) is an evolving polyglot engineering project: a Rust foundation, C++ performance experiments, a Zig bootstrap, the DKL mission language, a measured optimization engine, and a software-first hardware research track. The ambition is broad; the implementation is intentionally staged.

**The rule: build it, test it, measure it, publish the evidence.** This repository distinguishes working code from scaffolds, designs, and future work.

## Why this project

DK is a practical place to explore systems problems across language boundaries: reliable state, scheduling, workload measurement, tool execution, and eventually agent-runtime and hardware co-design. Each experiment should produce a small artifact that can be inspected and reproduced—not merely an architectural promise.

## Project status

| Component | Status | Current scope |
|---|---|---|
| **Crypt · Rust** | <strong>Implemented MVP</strong> | CLI mission ledger plus DK-SUPPORTCRYPT incident triage, bounded read-only tools, PII-like redaction and six-point response evaluation; tests authored, execution not yet verified |
| **Grave Scheduler · C++20** | <strong>Prototype</strong> | Thread-pool scaffold; task queue and shutdown; tests still needed |
| **Rust / C++ benchmark** | <strong>Early experiment</strong> | Kernel comparison scaffold; methodology and CI validation being developed |
| **Rune · Zig** | <strong>Bootstrap</strong> | Minimal executable |
| **DK Language (DKL)** | <strong>Parser prototype</strong> | Rust lexer, AST, parser, validation, CLI and Necropolis campaign example; tests authored, execution not yet verified |
| **Metal Catalyst · Rust** | <strong>Measured prototype</strong> | Evidence-based strategy selector with correctness, regression, selectivity and amortized-savings gates; tests authored, execution not yet verified |
| **Dread Architecture** | <strong>Research roadmap</strong> | DDB software-board concept and simulation-first hardware/software co-design |
| **Computational Organs** | <strong>Architecture</strong> | Defined toolchain roles; integrations are not yet implemented |
| **Necropolis** | <strong>Foundation in progress</strong> | DKL campaign ingestion exists; dispatch, capability policy and bounded execution remain unimplemented |
| **Employment Engine** | <strong>Planned</strong> | Role analysis, skills-gap mapping, applications and portfolio evidence |

## Quick start: Crypt

Requirements: Rust toolchain and Cargo.

```bash
cd crypt
cargo test
cargo run -- add "Build the next milestone"
cargo run -- list
cargo run -- complete 1
```

Crypt writes `missions.json` in the current directory by default. Set `DK_CRYPT_FILE` to change the ledger path.

## System map

```mermaid
flowchart LR
  A[Crypt: mission ledger] --> B[Mission contracts]
  B --> C[Necropolis: DKL plan ingestion]
  C --> D[Capability / tool boundary]
  D --> E[Bounded execution + telemetry]
  F[Computational organs] --> C
  F --> G[Measured workloads]
  G --> H[Dread co-design]
  H --> I[Simulation / hardware research]
  J[Employment Engine] --> B
  J --> K[Portfolio evidence]
```

## Engineering focus

- **Rust:** reliable infrastructure, explicit state, ownership and safe concurrency.
- **C++:** native performance kernels, scheduler experiments and simulation.
- **Zig:** small native tooling and language exploration.
- **Python and numerical tools:** orchestration, analysis and experiment design.
- **Verification:** tests, explicit contracts, reproducible inputs, resource budgets and review.

The computational-organ model is optional and modular. We do not assume one language is universally faster or better; comparative claims require comparable workloads and disclosed measurements.

## Current Pareto roadmap

The near-term effort is concentrated on the few milestones that unlock the most credibility and capability:

1. **Validate the foundation:** tests and CI for Crypt; build and exercise the C++ scheduler.
2. **Benchmark rigorously:** identical Rust/C++ workloads, correctness checks, documented build settings and measurements.
3. **Prototype DDB-0:** a software board model, workload contracts and simulated devices.
4. **Grow mission tooling:** DKL parsing/validation prototype exists; add contract serialization and plan inspection before runtime dispatch.
5. **Bound agent execution:** permissions, resource limits, observability and explicit approval boundaries.

## Documentation

- [Architecture](docs/ARCHITECTURE.md) · [Roadmap](docs/ROADMAP.md) · [Development protocol](agents/DEVELOPMENT_PROTOCOL.md) · [DK-SUPPORTCRYPT](crypt/DK_SUPPORTCRYPT.md)
- [Pattern Atlas](docs/PATTERN_ATLAS.md) · [Employment Engine](docs/EMPLOYMENT_ENGINE.md)
- [DK Language specification](dk-lang/DKL_SPEC.md) · [Metal Catalyst Engine](docs/METAL_CATALYST_ENGINE.md) · [Polyglot ABI](polyglot/ABI.md)
- [Dread Architecture](docs/DREAD_ARCHITECTURE.md) · [Computational Organs](docs/COMPUTATIONAL_ORGANS.md) · [C++ performance roadmap](docs/CPP_PERFORMANCE_ORGAN_ROADMAP.md) · [Portfolio readiness audit](docs/PORTFOLIO_READINESS.md)\n- [Benchmark methodology and run instructions](benchmark/README.md)

## Trust and quality principles

- Working code and test evidence take precedence over claims.
- Experiments should record inputs, toolchain and limitations.
- Agent-generated output is untrusted until validated.
- Execution is least-privilege and resource-bounded; device access is disabled by default.
- Human review remains a gate for consequential actions and hardware workflows.

## License

MIT. See [LICENSE](LICENSE).
