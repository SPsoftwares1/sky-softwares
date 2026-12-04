# DK Symbolic

A bounded propositional Horn-clause inference engine for the Death Knight runtime.

## Semantics

A rule has the form:

```text
premise_1 AND premise_2 AND ... AND premise_n => conclusion
```

The engine computes the least fixed point of a positive rule set. It records the first rule that derives each new fact, so policy decisions have a reproducible proof trace.

This initial engine deliberately does not claim first-order logic, negation, probabilistic inference, natural-language understanding, or general theorem proving. Callers must ground model output into named atoms and validate those atoms against typed application data.

## Execution backends

- Default: Rust semi-naive agenda, used as the correctness reference.
- `zig-ffi`: Zig CSR agenda propagation through a narrow C ABI. Rust owns all memory and passes bounded slices.

Rules are indexed by premise using compressed sparse row (CSR) adjacency. Each new fact visits only dependent rules; per-rule counters emit a rule once its final premise arrives. The inference phase is O(atoms + rules + premise edges + derived facts), excluding string interning and proof output.

## Example

```rust
use dk_symbolic::{KnowledgeBase, Limits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut kb = KnowledgeBase::new();
    kb.add_fact("task_received");
    kb.add_fact("repository_inspected");
    kb.add_fact("worker_authorized");
    kb.add_rule(
        "validate_task",
        &["task_received", "repository_inspected"],
        "task_valid",
    )?;
    kb.add_rule(
        "authorize_execution",
        &["task_valid", "worker_authorized"],
        "execution_permitted",
    )?;

    let result = kb.infer(Limits::default())?;
    assert!(result.facts.iter().any(|fact| fact == "execution_permitted"));
    assert_eq!(result.proof.len(), 2);
    Ok(())
}
```

## Verify

```sh
cargo test -p dk-symbolic
cargo clippy -p dk-symbolic --all-targets -- -D warnings
zig test engines/zig/src/lib.zig
mkdir -p target/native
zig build-lib engines/zig/src/lib.zig -O ReleaseFast -static -femit-bin=target/native/libdk_zig_engine.a
RUSTFLAGS="-L native=$PWD/target/native" cargo test -p dk-symbolic --features zig-ffi
```

## Performance contract

The engine uses interned atom IDs, CSR premise indexes, and an agenda. The Zig backend processes new-fact watcher edges in batches; the Rust implementation is the reference path. The current implementation is a measured-workload baseline, not a universal claim that Zig is faster than Rust. Benchmark throughput, memory, rule count, premise count, and inference depth before changing the execution strategy.
