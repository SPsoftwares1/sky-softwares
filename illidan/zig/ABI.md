# C ABI contract

The numeric exports use the Zig 0.13 C calling convention.

- illidan_v2_valuation(a, b) returns 0..63 for a finite valuation and 255 for equality (+infinity).
- illidan_distance_2(a, b) returns 0 for equality and 2^-k for valuation k.
- Inputs are unsigned 64-bit integers. The valuation of their difference is computed from the least-significant differing bit.

The symbolic expression API is Zig-native and is not exported through the C ABI. This avoids exposing allocator-owned recursive nodes across an ABI boundary before an explicit ownership contract exists.
