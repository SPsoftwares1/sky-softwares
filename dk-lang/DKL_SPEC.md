# DK Language (DKL) — Polyglot Mission DSL

DKL is Death Knight's declarative mission and workflow language. Version 0.1 has a Rust parser and validator; it is not a compiler and does not execute missions.

## Goals

- Describe missions and bounded execution plans in a language-neutral form.
- Assign work to Rust, C++ or Zig capabilities.
- Preserve a portable schema at language boundaries.
- Enable validation, dry-run planning and eventually compiled execution.
- Keep DSL scripts readable and reviewable.

## Grammar v0.1

```text
campaign <quoted-name> {
    mission <quoted-name> {
        engine rust|cpp|zig
        priority <integer 1..5>
        requires <quoted-capability>
    }
}
```

Each mission must contain exactly one `engine`, `priority`, and `requires` property. Properties may appear in any order. Mission names must be unique within a campaign (case-insensitive). Line comments begin with `//`.

Quoted strings support the escapes `\\"`, `\\\\`, `\\n`, `\\r`, and `\\t`. Identifiers are ASCII letters/digits/underscores/hyphens, beginning with a letter or underscore.

## Example

```dk
campaign "Systems portfolio" {
    mission "Implement ledger filters" {
        engine rust
        priority 2
        requires "crypt"
    }
    mission "Build worker pool" {
        engine cpp
        priority 3
        requires "grave-scheduler"
    }
    mission "Write parser utility" {
        engine zig
        priority 1
        requires "rune"
    }
}
```

## Parser

The Rust crate lives in `dk-lang/`.

```bash
cargo test --manifest-path dk-lang/Cargo.toml
cargo run --manifest-path dk-lang/Cargo.toml -- dk-lang/examples/necropolis.dk
```

The `dkl` CLI parses a campaign and prints its validated mission plan. Diagnostics include source line and column. The parser rejects unsupported engines, unknown or duplicate properties, missing properties, priorities outside 1–5, duplicate mission names, malformed strings/blocks and trailing content.

## Runtime and safety boundary

`DKL -> lexer/parser -> AST -> validation -> inspectable plan -> Necropolis policy -> dispatch`.

Parsing and validation never authorize execution. The parser has no tool adapters, credential access, network access, or dispatch path. Necropolis must independently enforce capability allowlists, approval gates, budgets, cancellation, audit logging and resource limits before any task can run.

## Polyglot model

- Rust: plan parsing, validation, orchestration, state and safety-oriented APIs.
- C++20: scheduling and concurrency-intensive components behind a narrow ABI.
- Zig: small explicit-memory utilities and selected low-level adapters.
- C ABI: stable boundary for scalar values, byte buffers and opaque handles; never exchange language-native object layouts directly.

## Status

Parser/validator prototype implemented. Unit tests are authored but execution is not yet verified. No compiler, runtime dispatcher, or full Necropolis agent execution is claimed.
