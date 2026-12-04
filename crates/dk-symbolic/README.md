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

- Default: safe Rust bitset matcher, used as the correctness reference.
- `zig-ffi`: batch rule-body matching in the Zig static library. Rust owns all memory and passes bounded buffers across a narrow C ABI.

The Zig kernel only answers whether each rule's required-fact bitset is a subset of the current fact bitset. Rule semantics, limits, proof construction, and fixed-point control remain in Rust.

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

The engine uses interned atom IDs and dense bitsets. For each inference round, the Zig backend evaluates all rule masks in one FFI call. The current implementation is a baseline for measured workloads, not a universal claim that Zig is faster than Rust. Benchmark throughput, memory, rule count, fact count, and inference depth before changing the execution strategy.
