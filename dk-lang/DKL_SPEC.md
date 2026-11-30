# DK Language (DKL) — Polyglot Mission DSL

DKL is Death Knight's own declarative mission and workflow language. The initial version is a design and example specification, not yet a compiler.

## Goals
- Describe missions and bounded execution plans in a language-neutral form.
- Assign work to Rust, C++ or Zig capabilities.
- Preserve a portable schema at language boundaries.
- Enable validation, dry-run planning and eventually compiled execution.
- Keep DSL scripts readable and reviewable.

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
    requires "scheduler"
  }

  mission "Write parser utility" {
    engine zig
    priority 1
    requires "rune"
  }
}
```

## Initial grammar sketch
- campaign <quoted-name> { campaign items }
- mission <quoted-name> { mission properties }
- engine rust|cpp|zig
- priority integer (1 highest, 5 lowest)
- requires <quoted capability>

This is a grammar sketch; exact parser rules, escaping and diagnostics will be finalized in the prototype.

## Runtime model
DKL -> parser -> AST -> validation -> execution plan -> Necropolis dispatch.

Execution is never implicitly authorized by parsing. Plans are inspectable. The runtime policy layer handles approvals, tool permissions, budgets, logging and cancellation.

## Polyglot model
- Rust: plan parsing, validation, orchestration, state and safety-oriented APIs.
- C++: scheduling and concurrency-intensive components behind a narrow ABI.
- Zig: small explicit-memory utilities and selected low-level adapters.
- C ABI: initial stable boundary for simple scalar, byte-buffer and opaque-handle interfaces; never exchange language-native object layouts directly.

## Status
Design v0.1. No parser, compiler, or full runtime is claimed yet.
