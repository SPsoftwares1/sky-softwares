# Illidan

Illidan is a mathematical computing experiment implemented in Rust and Zig. Its first subject is inversion-first search over p-adic defect shells.

The first kernel implements p-adic valuation and distance over finite machine integers. It then provides the primitive needed to ask whether searching the first point of failure in a congruence tower can expose structure that ordinary forward enumeration misses.

See [the mathematical foundation](math/FOUNDATION.md).

## Run

Rust:
```sh
cd illidan/rust
cargo test
```

Zig:
```sh
cd illidan/zig
zig test src/root.zig
```

## Current implementation

- Rust: validated prime-base valuation, p-adic distance, and defect-order primitive.
- Zig: allocation-free 2-adic valuation and distance exported through a C ABI.
- Tests: divisibility, exact equality, non-prime rejection, and low-bit behavior.

This is a finite-width prototype, not an implementation of the complete p-adic field. No novelty or performance advantage is claimed until proved or benchmarked.
