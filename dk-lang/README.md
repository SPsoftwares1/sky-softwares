# DK Language (DKL)

A small Rust parser and validator for the DKL v0.1 campaign/mission grammar.

## Run

```bash
cargo test --manifest-path dk-lang/Cargo.toml
cargo run --manifest-path dk-lang/Cargo.toml -- dk-lang/examples/necropolis.dk
```

## Grammar

```text
campaign <quoted-name> {
    mission <quoted-name> {
        engine rust|cpp|zig
        priority 1..5
        requires <quoted-capability>
    }
}
```

Properties may appear in any order, but each is required exactly once. Quoted strings support
`\"`, `\\`, `\n`, `\r`, and `\t`. Line comments begin with `//`.

The parser rejects unknown properties and engines, duplicate mission names (case-insensitive),
invalid priorities, unterminated blocks/strings, and trailing content. Errors include source
line and column.

**Safety boundary:** parsing and validation only produce an inspectable plan. They do not
dispatch work, execute tools, access credentials, or authorize side effects. Necropolis
must apply its own capability and approval policy before execution.
