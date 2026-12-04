# DK Core Zig engine

The Zig implementation exports one C ABI function:

`dk_dot_u64_wrapping(left, right, len, output) -> i32`

It computes the wrapping u64 dot product used by the Rust reference implementation. It has no allocator, global state, I/O, or external dependencies.

## Build and test

Run from the repository root:

```sh
zig test engines/zig/src/lib.zig
mkdir -p target/native
zig build-lib engines/zig/src/lib.zig -O ReleaseFast -static -femit-bin=target/native/libdk_zig_engine.a
```

## Link it into Rust

```sh
RUSTFLAGS="-L native=target/native" cargo test -p dk-core --features zig-ffi
RUSTFLAGS="-L native=target/native" cargo run --release -p dk-core --features zig-ffi --bin dk-bench -- 4096 1000
```

The Rust wrapper validates equal slice lengths and keeps both input buffers alive for the entire call. The Zig function reads exactly `len` values and writes one result. No language-specific container or allocator crosses the ABI.

## ABI status codes

- `0`: success
- `1`: null output pointer
- `2`: null left pointer for non-empty input
- `3`: null right pointer for non-empty input

Empty inputs are valid and produce zero.
