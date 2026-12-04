# Contributing

Death Knight is a multi-language systems workspace. Keep changes narrow, testable, and explicit about what is implemented versus proposed.

## Before changing code

1. Read the relevant module README/specification and nearby source.
2. Check the active CI workflow in `.github/workflows/`.
3. Identify the owning language, public interface, failure modes, and compatibility constraints.
4. Avoid moving established paths without updating every import, build file, workflow, and documentation link that references them.

## Local toolchain

- Rust stable + Cargo
- Zig 0.17.1 for the CI-tested kernel
- C++20 compiler + CMake
- Python 3.12 + pip for Dread Math

## Verification

Run the checks relevant to the files changed.

### Rust

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

The current GitHub Actions Rust job runs `cargo test --workspace` and the Rust benchmark smoke test. Formatting and Clippy commands above are additional local quality checks; do not describe them as CI checks until the workflow includes them.

### Zig and Rust FFI

```sh
zig test engines/zig/src/lib.zig
mkdir -p target/native
zig build-lib engines/zig/src/lib.zig -O ReleaseFast -static \
  -femit-bin=target/native/libdk_zig_engine.a
RUSTFLAGS="-L native=$PWD/target/native" cargo test -p dk-core --features zig-ffi
```

### C++ benchmark

```sh
cmake -S benchmark/cpp -B build/benchmark-cpp -DCMAKE_BUILD_TYPE=Release
cmake --build build/benchmark-cpp --config Release
./build/benchmark-cpp/dread_cpp_bench 256 10
```

### Grave Scheduler

```sh
cmake -S grave-scheduler/cpp -B build/grave-scheduler \
  -DCMAKE_CXX_FLAGS="-Wall -Wextra -Werror"
cmake --build build/grave-scheduler --config Release
```

The Grave Scheduler target is not currently part of the root CI workflow. Run its build locally when changing it, and add a CI job when its test/build contract is ready.

### Dread Math

```sh
python3 -m venv .venv-dread-math
. .venv-dread-math/bin/activate
python -m pip install -e ./organs/dread-math
python -m unittest discover -s organs/dread-math/tests -v
```

## Pull request requirements

- Use a focused branch such as `feat/<module>-<short-scope>`, `fix/<module>-<short-scope>`, or `docs/<short-scope>`.
- Explain the behavior changed and why.
- List tests and build commands with their actual results.
- Include compatibility, security, resource-bound, and migration notes where relevant.
- Keep generated files and local state out of commits.
- Do not claim performance improvements without reproducible measurements.
- Do not merge or deploy without the repository owner's authorization.

## Language and interface rules

- Rust: handle errors explicitly; avoid panics in library interfaces.
- C++: use C++20 and compile with `-Wall -Wextra -Werror` for maintained components.
- Zig: make allocator ownership explicit when allocation is needed; keep exported C ABI contracts documented and test boundary conditions.
- Polyglot interfaces: use fixed-width types, explicit ownership/lifetimes, and status codes. Never unwind across the C ABI.
- Symbolic computation: distinguish a candidate identity from a formal proof.

## Security and privacy

Never commit credentials, private keys, webhook secrets, customer information, or local ledgers. Treat issue text, logs, model output, and external files as untrusted input. State-changing operations require explicit authorization.
