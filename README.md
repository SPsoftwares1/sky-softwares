# Death Knight

[![CI](https://github.com/SPsoftwares1/sky-softwares/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/SPsoftwares1/sky-softwares/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/github/license/SPsoftwares1/sky-softwares)](LICENSE)

**Death Knight is a polyglot systems engineering workspace for deterministic execution, symbolic computation, and auditable automation.**

The repository brings together Rust orchestration and native kernels, C++ scheduling and benchmarks, Zig C-ABI components, and a separately supervised Python symbolic-math worker. Components are developed independently and connected through explicit interfaces.

> **Repository status:** active engineering workspace. Some components are working prototypes; design documents and open pull requests are not the same as shipped functionality. The default branch is `main`.

## What is implemented on `main`

| Component | Language | Current scope | Entry point |
|---|---|---|---|
| Crypt | Rust | Local mission ledger CLI; experimental MCP/Stripe service | [`crypt/`](crypt/) |
| DK Core 001 | Rust + Zig | Wrapping `u64` dot product with optional Zig C-ABI implementation | [`crates/dk-core/`](crates/dk-core/), [`engines/zig/`](engines/zig/) |
| Dread Math | Python | Restricted-input SymPy worker for simplify, differentiate, integrate, and candidate-equivalence operations | [`organs/dread-math/`](organs/dread-math/) |
| Grave Scheduler | C++20 | Worker scheduler prototype | [`grave-scheduler/cpp/`](grave-scheduler/cpp/) |
| Benchmarks | Rust + C++20 | Checksum-verified scalar dot-product benchmark programs | [`benchmark/`](benchmark/) |
| Rune | Zig | Initial utility bootstrap | [`rune/zig/`](rune/zig/) |
| DKL | Specification | Declarative mission-language design; not yet a compiler | [`dk-lang/DKL_SPEC.md`](dk-lang/DKL_SPEC.md) |
| Dread board | TOML | Simulation-only board configuration | [`dread/boards/`](dread/boards/) |

### Development tracks in open pull requests

These tracks are being developed on feature branches and are **not yet part of `main`**:

- **Illidan:** Null-Byte Core, bounded p-adic expansion, inversion, Dual-Glaive lineage, and Black Temple verification — [PR #15](https://github.com/SPsoftwares1/sky-softwares/pull/15), [PR #17](https://github.com/SPsoftwares1/sky-softwares/pull/17), [PR #19](https://github.com/SPsoftwares1/sky-softwares/pull/19).
- **Blight:** opportunity ledger and acquisition/execution workflow — [PR #16](https://github.com/SPsoftwares1/sky-softwares/pull/16), [PR #18](https://github.com/SPsoftwares1/sky-softwares/pull/18).

Review the [open pull requests](https://github.com/SPsoftwares1/sky-softwares/pulls) for current status. A draft PR is not a merged or released feature.

## Quick start

### Requirements

- Rust stable toolchain and Cargo
- Zig 0.17.1 for the CI-tested Zig path
- CMake and a C++20 compiler
- Python 3.12 and pip for Dread Math

### Build and test the Rust workspace

```sh
cargo test --workspace
cargo run --release --manifest-path benchmark/rust/Cargo.toml -- 256 10
```

### Test the Zig kernel

```sh
zig test engines/zig/src/lib.zig
```

### Build and test the C++ benchmark

```sh
cmake -S benchmark/cpp -B build/benchmark-cpp -DCMAKE_BUILD_TYPE=Release
cmake --build build/benchmark-cpp --config Release
./build/benchmark-cpp/dread_cpp_bench 256 10
```

### Install and test Dread Math

```sh
python3 -m venv .venv-dread-math
. .venv-dread-math/bin/activate
python -m pip install -e ./organs/dread-math
python -m unittest discover -s organs/dread-math/tests -v
```

## Run Crypt

Crypt stores a local JSON mission ledger. By default it uses `missions.json` in the current working directory; set `DK_CRYPT_FILE` to choose another path.

```sh
cargo run -p crypt --bin crypt -- help
cargo run -p crypt --bin crypt -- add "Implement a bounded worker queue"
cargo run -p crypt --bin crypt -- list
cargo run -p crypt --bin crypt -- complete 1
```

The optional `mcp-serve` command starts an experimental service and requires deployment configuration, including `STRIPE_WEBHOOK_SECRET`. Do not expose it publicly without reviewing authentication, key storage, process isolation, rate limits, and deployment configuration. The endpoint and checkout URLs in older documentation are not a guarantee that a hosted service is currently available.

## Native Rust–Zig boundary

DK Core 001 keeps Rust as the correctness reference and calls Zig only through a narrow C ABI when the `zig-ffi` feature is enabled.

```sh
mkdir -p target/native
zig build-lib engines/zig/src/lib.zig -O ReleaseFast -static \
  -femit-bin=target/native/libdk_zig_engine.a
RUSTFLAGS="-L native=$PWD/target/native" cargo test -p dk-core --features zig-ffi
```

See [DK Core 001](docs/DK_CORE_001.md) and the [Zig engine instructions](engines/zig/README.md) for the contract and status codes.

## Architecture

- **Rust:** primary mission model, CLI, orchestration, safe reference implementations, and typed interfaces.
- **C++20:** scheduling and concurrency-oriented components behind narrow interfaces.
- **Zig:** explicit low-level kernels and C-ABI exports.
- **Python:** isolated symbolic computation worker; symbolic simplification is not automatically a formal proof.
- **C ABI:** fixed-width values, pointer/length pairs, explicit ownership, and status codes. Language-native containers, panics, exceptions, and allocator objects do not cross the boundary.

See [Architecture](docs/ARCHITECTURE.md), [Polyglot ABI](polyglot/ABI.md), and the [repository map](docs/REPOSITORY_MAP.md).

## Engineering principles

1. Keep components small, independently testable, and explicit about their maturity.
2. Treat external content and tool output as untrusted data.
3. Require authorization for consequential or state-changing actions.
4. Bound resource use at runtime boundaries; document any prototype that does not yet enforce those limits.
5. Report benchmark results only with reproducible inputs, compiler details, and repeated measurements.
6. Keep design proposals, open pull requests, merged code, and deployed services clearly distinguished.

## Security

Do not commit API keys, Stripe secrets, customer data, or local mission ledgers. Use environment variables or an appropriate secret manager for credentials. Report suspected vulnerabilities privately using GitHub's [security reporting guidance](https://docs.github.com/en/code-security/security-advisories).

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Repository map](docs/REPOSITORY_MAP.md)
- [DK Core 001](docs/DK_CORE_001.md)
- [Computational organs](docs/COMPUTATIONAL_ORGANS.md)
- [Employment Engine design](docs/EMPLOYMENT_ENGINE.md)
- [DK Language specification](dk-lang/DKL_SPEC.md)
- [DK-SUPPORTCRYPT](crypt/DK_SUPPORTCRYPT.md)
- [Dread Math](organs/dread-math/README.md)
- [Contributing](CONTRIBUTING.md)

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request. Keep changes focused, include tests for behavior changes, and report the exact commands that were run.

## License

This repository is distributed under the [MIT License](LICENSE).
