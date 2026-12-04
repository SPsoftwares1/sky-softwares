# Repository Map

This document describes the paths that exist on the default branch, `main`, and distinguishes implemented code from specifications and prototypes.

## Top-level layout

| Path | Responsibility | Current maturity |
|---|---|---|
| `crypt/` | Rust mission ledger CLI and experimental MCP service | Implemented prototype |
| `crates/dk-core/` | Rust reference kernel and optional Zig FFI wrapper | Implemented DK Core 001 |
| `engines/zig/` | Zig implementation of the DK Core C ABI | Implemented kernel |
| `rune/zig/` | Rune Zig utility bootstrap | Bootstrap |
| `grave-scheduler/cpp/` | C++20 scheduler library | Prototype; not in root CI |
| `benchmark/` | Rust and C++ scalar-kernel benchmark plus protocol | Implemented smoke benchmark |
| `organs/dread-math/` | Restricted-input Python/SymPy worker | Prototype with tests |
| `dk-lang/` | Declarative mission DSL specification and examples | Specification; no compiler yet |
| `dread/boards/` | DDB-0 simulation configuration | Declarative simulation config |
| `docs/` | Architecture, component specifications, and design records | Documentation |
| `polyglot/` | Cross-language ABI rules | Interface specification |
| `agents/` | Agent development protocol | Initial draft |
| `agent-ops/` | Operational lead data | Local/operational data; review before publishing |
| `.github/workflows/` | Build and test automation | Active CI |

## Language ownership

### Rust

The root Cargo workspace currently includes:

- `crypt`: mission ledger and optional MCP server.
- `crates/dk-core`: deterministic wrapping-u64 reference kernel and optional Zig FFI.
- `benchmark/rust`: benchmark executable.

Run the workspace with `cargo test --workspace`.

### C++20

- `benchmark/cpp`: benchmark executable used by the root CI workflow.
- `grave-scheduler/cpp`: scheduler library prototype with its own CMake project. It is not currently built by root CI.

### Zig

- `engines/zig/src/lib.zig`: C ABI implementation used by DK Core 001 and tested in root CI.
- `rune/zig/main.zig`: minimal bootstrap; not yet a complete parser or SIMD engine.

### Python

- `organs/dread-math`: JSON-lines symbolic worker built around a restricted parser and SymPy. Its own README documents supported operations and sandbox limitations.

## Known layout cleanup

The repository contains both `benchmark/` and `bench/`. The root CI and current benchmark documentation use `benchmark/`; `bench/` contains a second, currently unwired kernel benchmark project. Treat `benchmark/` as canonical for new work. Do not add more duplicate benchmark implementations. Consolidating or removing `bench/` should be a separate change that checks references and preserves any useful history.

The repository also contains component-specific roots such as `crypt/`, `engines/`, `grave-scheduler/`, `organs/`, and `rune/`. They are retained in place in order to avoid breaking existing manifests, scripts, open feature branches, and CI paths. This map provides a consistent navigation layer without a risky bulk move.

## Development tracks outside `main`

Some work is currently in open pull requests rather than merged into the default branch:

- Illidan: [PR #15](https://github.com/SPsoftwares1/sky-softwares/pull/15), [PR #17](https://github.com/SPsoftwares1/sky-softwares/pull/17), [PR #19](https://github.com/SPsoftwares1/sky-softwares/pull/19).
- Blight: [PR #16](https://github.com/SPsoftwares1/sky-softwares/pull/16), [PR #18](https://github.com/SPsoftwares1/sky-softwares/pull/18).

Do not treat these branch paths as part of the `main` checkout until their PRs are merged.

## CI coverage

The root workflow `.github/workflows/ci.yml` currently covers:

1. Rust workspace tests and Rust benchmark smoke run.
2. Zig kernel tests, Zig static-library build, Rust/Zig FFI parity tests, and native benchmark smoke run.
3. C++ benchmark configure/build/smoke run.
4. Dread Math package installation and unit tests.

It does not currently build `grave-scheduler/cpp`, `rune/zig`, or the DKL specification. Those components require their own verification paths before being treated as CI-verified.
