# Rust / C++ kernel benchmark

This is a controlled, introductory comparison of a scalar integer dot-product kernel. Both programs generate the same vectors, run the same operation, and check a checksum.

## Run

Rust:
```sh
cargo run --release --manifest-path benchmark/rust/Cargo.toml -- 4096 1000
```

C++:
```sh
cmake -S benchmark/cpp -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build
./build/dread_cpp_bench 4096 1000
```

Arguments are vector length and iteration count. Defaults: 4096 elements and 1000 iterations.

## Kernel and input

Each vector element is generated from its index using modular arithmetic. The kernel computes a 64-bit wrapping sum of pairwise products. Both implementations verify the accumulated checksum.

## Limitations and protocol

- This is a smoke-level benchmark, not a general language ranking.
- Run both binaries on the same machine, under similar conditions, using optimized/release builds.
- Run multiple trials, record median and spread; avoid conclusions from a single run.
- Compiler versions, flags, OS, CPU, vector length and iteration count should accompany any reported result.
- The kernel may be optimized or vectorized differently; inspect assembly and profiling if investigating causes.
- CI smoke runs validate build and basic execution, not performance claims.
