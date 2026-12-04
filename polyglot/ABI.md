# Death Knight Polyglot ABI

## First boundary
DK initially uses a narrow C ABI for cross-language interfaces, with ownership and lifetime documented explicitly. Native structs, C++ exceptions, Rust panics, Zig allocator objects and language-specific containers do not cross directly.

## Rules
- Version interface symbols and structs.
- Use fixed-width integer types and byte buffers.
- Return status codes; expose errors through bounded output buffers or a documented result protocol.
- Define who allocates and frees memory.
- Never unwind or throw across the ABI.
- Keep calls small and coarse enough to avoid unnecessary overhead.
- Add tests for boundary conditions and ownership.

## Intended responsibilities
- Rust: primary runtime, mission model, DSL parser and policy.
- C++: scheduler, threading and performance-oriented work.
- Zig: selected utilities and explicit memory-oriented helpers.

## Implemented first boundary: DK Core 001

`engines/zig/src/lib.zig` exports `dk_dot_u64_wrapping` using a C ABI. `crates/dk-core` validates Rust slice lengths, owns the input buffers, and calls the Zig function only when built with the `zig-ffi` feature. The interface uses fixed-width `u64` values, pointer + length, one output pointer and integer status codes. No allocator or language-specific container crosses the boundary.

Build and test instructions: [DK Core Zig engine](../engines/zig/README.md).

## Status
The first scalar kernel boundary is implemented. Versioned general-purpose structs, byte-buffer protocols and higher-level runtime interfaces remain future work.
