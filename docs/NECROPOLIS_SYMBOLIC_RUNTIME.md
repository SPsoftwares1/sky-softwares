# Necropolis Symbolic Runtime

Necropolis is the policy and reasoning control plane for Death Knight. Its first executable reasoning substrate is the `dk-symbolic` Rust crate, with an optional Zig agenda-propagation kernel.

## Runtime boundary

1. A model or operator proposes a structured task.
2. Trusted Rust adapters validate and ground the proposal into typed facts.
3. The symbolic engine derives permitted states from positive Horn rules.
4. Necropolis checks the derived permit and the task's concrete capability and argument schema.
5. Grave Scheduler executes only an explicitly authorized task.
6. The runtime records input facts, rule-set version, proof trace, and execution result.

A model-generated string is never itself an authorization fact. Worker identity, capability registration, budget reservation, repository snapshot validation, and approval must originate from trusted runtime checks.

## Current reasoning semantics

The initial engine supports propositional positive Horn clauses:

```text
A AND B AND C => D
```

It computes a bounded least fixed point and emits a first-derivation proof trace. It has explicit fact and round limits. It does not currently support first-order unification, negation-as-failure, temporal logic, probabilistic logic, or general theorem proving.

Negative policy must be handled by a trusted precondition layer before facts are admitted. Do not model a deny rule as an ordinary positive Horn rule and assume it overrides an allow rule.

## Performance design

- Interned atom IDs remove repeated string comparisons from inference.
- Rules are indexed by premise using compressed sparse row (CSR) adjacency.
- A semi-naive agenda processes only rules touched by newly derived facts.
- Per-rule counters process each premise edge once.
- The Zig kernel updates counters and emits newly ready rules in a batch.
- Rust owns memory, policy semantics, fixed-point control, limits, and proof construction.
- The pure Rust agenda remains the correctness reference and fallback.

The inference phase is O(A + R + E + F), where A is the number of atoms, R the rules, E the total number of unique rule-premise edges, and F the facts visited during inference. This excludes string interning, proof serialization, and output materialization.

The benchmark executable reports rule activations and premise-edge throughput for a fan-out workload:

```sh
cargo run --release -p dk-symbolic --bin dk-symbolic-bench -- 10000 20
```

For Zig:

```sh
zig test engines/zig/src/lib.zig
mkdir -p target/native
zig build-lib engines/zig/src/lib.zig -O ReleaseFast -static -femit-bin=target/native/libdk_zig_engine.a
RUSTFLAGS="-L native=$PWD/target/native" cargo run --release -p dk-symbolic --features zig-ffi --bin dk-symbolic-bench -- 10000 20
```

Compare identical hardware, compiler versions, rule/fact counts, iteration counts, and build profiles. Measure p50/p95 latency, peak resident memory, throughput, and scaling across rule count, premise count, and inference depth. Do not assume the Zig path is faster until these measurements show it.

## Faction mapping

- Necropolis: Rust control plane and symbolic policy runtime.
- Acolytes: trusted adapters that collect facts and execute permitted tool calls.
- Necromancers: AI planners that propose structured tasks and candidate rule updates.
- Shades: observers that collect evidence and runtime state.
- Spirit Towers: trusted security and capability checks.
- Grave Scheduler: bounded execution after symbolic authorization.
- Graveyard: durable facts, rule versions, proof traces, and execution records.

The symbolic engine is a decision substrate inside this architecture, not a replacement for neural models or for conventional authorization and operating-system security controls.
