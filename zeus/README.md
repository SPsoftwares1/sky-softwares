# Zeus PCE — C++20 starter

This is the first C++ implementation slice of Zeus's Proof-Carrying Execution architecture.

## Current capabilities

- Typed mission status: planned, approved, executed, tested, verified, partially verified, failed, blocked.
- Guarded in-memory state transitions.
- Evidence records with kind, description, and source.
- Append-only JSONL event writer that serializes the mission and attached evidence.
- CLI command that creates a mission and emits an honest `PLANNED_NOT_EXECUTED` receipt.

## Explicitly not implemented yet

- No LLM/model adapter.
- No NullClaw adapter or local process invocation.
- No shell, Git, cloud, or MCP execution.
- No persistent mission recovery/state reconstruction.
- No cryptographic hash-chain/signature for the ledger.
- No production security boundary or multi-user authorization.

The CLI deliberately does not claim to execute the goal.

## Build and test

Run these commands from this `zeus/` directory, not from the repository root:

```bash
cmake -S . -B build -DCMAKE_BUILD_TYPE=Debug
cmake --build build -j2
ctest --test-dir build --output-on-failure
./build/zeus plan "Build a proof-carrying execution mission" build/events.jsonl
```

Expected CLI state: `PLANNED_NOT_EXECUTED`.

## Architecture sequence

1. Mission contract and state machine (this slice).
2. Durable event replay and receipt reconstruction.
3. Capability/policy model and human approval gate.
4. C++ worker interface and a verified NullClaw adapter.
5. DK Rust/egglog/SymPy verifier adapter.
6. Sandboxed Git/build/test executor.
7. Evidence hashing, signing, and reproducible receipt export.
8. Benchmarks and a buyer-facing demonstration.

## Design rule

A mission may only become `VERIFIED` after it has reached `TESTED` and has at least one evidence record. This is an initial guard, not a formal proof system. Future verifier adapters must define the exact claim, domain, and limitations of each evidence item.
