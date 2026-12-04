# DK Core 001 — Native Execution Engine

## Objective

Establish the first working Rust-to-Zig execution boundary inside the existing Death Knight repository. The Rust implementation is the correctness reference; Zig is a separately compiled native kernel; the C ABI is the stable integration seam.

## First workload

A wrapping unsigned 64-bit dot product:

`result = Σ (left[i] × right[i]) mod 2^64`

This workload is deliberately small. It tests input validation, deterministic arithmetic, ABI calling, native compilation, correctness parity and benchmark methodology before the project adds scheduling or hardware-specific kernels.

## Components

- `crates/dk-core`: Rust reference function, error contract, optional Zig FFI wrapper and benchmark executable.
- `engines/zig/src/lib.zig`: dependency-free Zig implementation exported as a C ABI function.
- `engines/zig/README.md`: native build, test and linking instructions.
- `Cargo.toml`: Cargo workspace for existing Rust packages plus DK Core.
- `polyglot/ABI.md`: broader ABI design; this milestone implements its first concrete boundary.

## Contract

- Both inputs must have equal lengths.
- Empty input returns zero.
- Multiplication and accumulation use explicitly wrapping u64 arithmetic.
- The Zig ABI uses fixed-width values, pointer + length, one output pointer and integer status codes.
- No allocator, Rust panic, Zig error union, C++ exception or language-specific container crosses the boundary.
- Rust validates slice lengths and owns buffer lifetimes.

## Build and test

Rust reference:

```sh
cargo test -p dk-core
cargo run --release -p dk-core --bin dk-bench -- 4096 1000
```

Zig implementation and Rust FFI parity:

```sh
zig test engines/zig/src/lib.zig
mkdir -p target/native
zig build-lib engines/zig/src/lib.zig -O ReleaseFast -static -femit-bin=target/native/libdk_zig_engine.a
RUSTFLAGS="-L native=target/native" cargo test -p dk-core --features zig-ffi
RUSTFLAGS="-L native=target/native" cargo run --release -p dk-core --features zig-ffi --bin dk-bench -- 4096 1000
```

## Benchmark rules

- Rust and Zig receive identical vectors and iteration counts.
- The benchmark checks the accumulated checksum before reporting parity.
- Run release builds, warm the machine, repeat trials and report median and spread.
- Record compiler versions, OS, CPU, kernel, power profile and input sizes.
- A single run is a smoke measurement, not evidence of a general language speed ranking.
- The FFI call overhead is included in the Zig measurement; this is intentional for the end-to-end call path.
- No performance result is claimed until the binaries have been run on the target machine.

## Acceptance criteria

1. Workspace Rust tests pass.
2. Zig unit tests pass.
3. Rust tests with `zig-ffi` pass and compare results.
4. Release benchmark runs both engines with matching checksums.
5. CI builds and tests the same path.
6. No changes are made to NullClaw or existing product behavior.

## Next milestones

- DK Core 002: stable task descriptor and bounded batch execution.
- DK Core 003: memory-aligned buffers and streaming workloads.
- DK Core 004: profiling, CPU feature dispatch and AMD-specific experiments.
- DK Core 005: integrate the execution API as an explicitly permissioned NullClaw tool.

GPU and NPU execution are not part of DK Core 001. They require a separate backend and hardware-specific verification.
