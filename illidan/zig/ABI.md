# C ABI contract

Both exports use the Zig 0.13 C calling convention.

- `illidan_v2_valuation` returns 0..63 for a finite valuation and 255 for equality (+infinity).
- `illidan_distance_2` returns 0 for equality and 2^-k for valuation k.

Inputs are unsigned 64-bit integers. The valuation of their difference is computed from the least-significant differing bit.
