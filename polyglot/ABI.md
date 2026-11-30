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

## Status
Boundary design document only. Integration code is not yet implemented.
