# Ζ Ε Υ Σ — ZEUS BOLT
## The executable mythic control system

Zeus is not a mythology-themed chatbot. The mythic language is the control protocol: each law and ability maps to an executable subsystem with typed inputs, state transitions, limits, and verification.

**Runtime doctrine:** NullClaw remains the agent runtime. Local Qwen is the reasoning engine. Zeus Bolt is the orchestration and evidence-control layer. DK is the first proving ground. No model is trusted to authorize its own actions.

## The seven laws — executable semantics

| Law | Engineering subsystem | Enforced behavior |
|---|---|---|
| **Κόσμος — Kosmos** | Mission topology | Typed dependency DAG; rejects missing dependencies and cycles. |
| **Φορτίο — Phortio** | Evidence charge | Three evidence charges maximum; each expires after 5 seconds; duplicate evidence cannot stack. |
| **Ἀστραπή — Astrapē** | Intent/tool router | Maps mission intent to declared capabilities; unknown tools are rejected. |
| **Κεραυνόκτυπος — Keraunoktypos** | Execution strike | Full Keraunos requires three live charges plus Dike authorization. |
| **Καταιγίδα — Kataigida** | Parallel exploration | Fans out independent probes under an explicit concurrency budget. |
| **Χρυσῆ Τομή — Chryse Tome** | Context allocator | Φ≈1.618 allocates 61.8% to mission-critical context and 38.2% to supporting context. |
| **Δίκη — Dike** | Verification/judgment | A mission is COMPLETE only when every required check passes. |

Charge amplification is Λ(N)=1+0.15N. At N=3, Λ=1.45 and Full Keraunos becomes available. This is a scheduling/priority signal, not a claim that model intelligence physically increases by 45%.

## The four abilities

- **Chain Lightning:** routes dependency-linked work through the mission graph.
- **Thunderclap:** interrupts active work and cancels cancellable actions.
- **Detonate Charge:** attempts execution; blocked unless all three live charges exist and Dike authorizes the action.
- **Lightning Storm:** explores independent hypotheses/tests concurrently, within a declared resource budget.

## The Cyclopes — specialist review lenses

- **Brontes:** architecture and correctness.
- **Steropes:** security, permissions, and tool integrity.
- **Arges:** performance, resource budgets, and observability.

These are distinct review contracts, not a claim that three independent models are running. A deployment may assign them to separate local model instances.

## Greek numerals

Mission/event labels use additive Milesian Greek numerals (αʹ, ιβʹ, ͵αʹ). Numeric values remain separately stored for machines; Greek notation is never the sole identifier.

## Frontier-AI thesis

Zeus is an **evidence-gated, interruptible, resource-bounded agent control plane**. Its research hypothesis: long-horizon agent reliability improves when work is represented as a typed mission graph, evidence expires, tools are capability-routed, parallel exploration is budgeted, and results must pass an independent verifier.

Qwen3-Coder supplies local reasoning; NullClaw supplies the agent runtime; Zeus supplies the control law. This model-agnostic protocol can be benchmarked across local open-weight models without changing the orchestration contract.

## Executable kernel

- `zeus/core/zeus_bolt.py`: charge expiry, abilities, DAG validation, Φ context allocation, Greek numeral encoding, Cyclopes review lenses, and Dike completion semantics.
- `zeus/tests/test_zeus_bolt.py`: deterministic tests of the mythic mechanics.

Run:

```bash
PYTHONPATH=zeus/core python -m unittest discover -s zeus/tests -v
```

This is a deterministic reference kernel, not yet a production multi-agent runtime. Next: connect typed Zeus events to tools actually registered in NullClaw, then measure task success, recovery rate, tool-call efficiency, and verification pass rate on a fixed DK mission suite.

## First proving workload

Paid-MCP security hardening remains Mission 001. It is a workload Zeus governs—not Zeus's identity. See [Mission 001](missions/001-dk-mcp-hardening.md).
