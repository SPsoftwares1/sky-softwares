# Zig Kernel

Zig 0.13.0 implementation of Illidan's exact integer kernels.

- src/root.zig: allocation-free 2-adic numeric primitives and C ABI exports.
- src/symbolic.zig: allocator-explicit symbolic expression tree, exact linearization, and inversion with reconstruction verification.
- SYMBOLIC.md: symbolic API and mathematical boundary.
- ABI.md: stable numeric C ABI contract.

Run tests with zig test src/root.zig.
