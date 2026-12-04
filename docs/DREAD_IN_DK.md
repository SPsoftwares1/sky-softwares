# Dread in DK — Production Architecture

## Governing invariant

**The model proposes; deterministic organs calculate; independent verifiers authorize; the controller records provenance.**

A model response is a hypothesis, not a result. A SymPy simplification is a symbolic candidate, not a formal proof. A numerical simulation is evidence under stated assumptions, not proof of physical truth. Only the appropriate verifier can promote an artifact to a stronger trust level.

## Computational organs

| Dread organ | Implementation in DK | Responsibility | Trust boundary |
|---|---|---|---|
| Cognitive / Lord controller | Existing NullClaw initially; DK Rust controller over time | Plans, routes, asks for approval, coordinates work | Cannot directly mutate protected state or invoke arbitrary host commands |
| Native execution | Rust `dk-core` | Typed tasks, resource budgets, safe APIs, scheduling | Validates every task and result envelope |
| Native kernels | Zig static libraries behind narrow C ABI | Specialized deterministic CPU kernels | Fixed-width ABI, pointer/length validation, parity tests |
| Symbolic math | Python + SymPy worker | Algebra, calculus, simplification, candidate identities | Restricted AST grammar; isolated process; never declares formal proof |
| Formal verification | Lean 4 / Mathlib (planned) | Prove invariants, contracts, and selected mathematical claims | Lean kernel acceptance is the proof boundary |
| Numerical science | NumPy / SciPy initially; JAX/ROCm only after local validation | Simulations, parameter sweeps, numerical checks | Explicit units, tolerances, assumptions, seeds, and error bounds |
| Memory / evidence | SQLite first; content-addressed artifacts | Store tasks, inputs, outputs, provenance, test evidence | Append-only audit events; no unverified claim promoted to verified knowledge |
| Local model | User's local inference endpoint | Generate hypotheses, plans, code candidates, explanations | No direct authority to execute, write persistent memory, or grant capabilities |
| Hardware design | Verilator, Yosys, OpenROAD, KLayout and an appropriate PDK (planned) | Simulate, synthesize, verify and evaluate candidate hardware | No tapeout claim without complete reproducible physical-design evidence |

## Dread Lord loadouts

A Lord is a task role and capability manifest, not a separate foundation model. Initial roles:

- **ARCHITECT:** decomposes goals and chooses organs.
- **MATHEMATICA:** calls symbolic operations and records assumptions.
- **PHYSICA:** runs numerical models and compares simulation with analytic results.
- **THEOREMA:** requests Lean proofs and checks theorem status.
- **COMPILER:** builds Rust/Zig or RTL candidates and runs tests.
- **CHIP LORD:** explores RTL and EDA design spaces under explicit resource budgets.
- **RESEARCH:** retrieves source material and stores citations/provenance.

The same local model may serve multiple roles. The role determines allowed tools, budgets, and required verification.

## Typed execution lifecycle

1. **Propose:** model emits a structured task, not shell text.
2. **Validate:** Rust checks schema, capability, budget, preconditions, and resource limits.
3. **Execute:** a named organ receives only its declared inputs.
4. **Check:** output schema, deterministic tests, symbolic checks, numerical tolerances, or Lean proof are applied as appropriate.
5. **Record:** store input hash, organ/version, parameters, output hash, timing, resource use, and verifier outcome.
6. **Promote:** only artifacts satisfying their declared verification policy can become reusable capabilities or trusted memory.

A failed check produces a diagnostic and a bounded repair request. It does not silently commit a result.

## AMD Halo efficiency policy

The Ryzen AI Max+ 395 is a unified-memory workstation. Optimize end-to-end useful work, not isolated peak FLOPS:

- Profile CPU, memory bandwidth, GPU, model inference, and organ handoff separately.
- Keep symbolic work on CPU unless measurements justify another backend.
- Use the Radeon 8060S for measured parallel numerical workloads through a verified ROCm stack; do not assume every Python/JAX build uses it.
- Treat the XDNA NPU as a separate backend requiring its own supported runtime and model compatibility checks.
- Use bounded worker pools and queue backpressure; avoid oversubscribing 32 logical CPUs with every organ at once.
- Batch small tasks to amortize process and FFI overhead; use streaming for large inputs.
- Track peak resident memory, GPU memory/TTM pressure, latency percentiles, throughput, energy where measurable, and correctness.
- Do not change kernel, firmware, IOMMU, or memory settings without a measured bottleneck and rollback plan.

## Production gates

No component is called production-ready merely because it compiles.

- **Correctness:** unit, property, fuzz, differential, and regression tests.
- **Safety:** narrow capabilities, no arbitrary evaluation, process isolation, timeouts, memory and concurrency limits.
- **Reliability:** structured errors, cancellation, restart behavior, versioned protocols, deterministic replay where possible.
- **Observability:** structured logs, traces, resource metrics, and immutable run manifests.
- **Reproducibility:** pinned toolchain/dependency versions and benchmark datasets.
- **Security:** secrets outside source control, least privilege, explicit approvals for external side effects.
- **Performance:** representative workloads, warmups, repeated trials, median and spread; optimize only after profiling.

## Delivery sequence

1. **DK Core 001 — Native Rust/Zig kernel:** implemented and locally tested by the user on AMD Halo.
2. **Dread Math 001 — Symbolic organ:** initial SymPy worker and parser tests; local validation pending.
3. **Dread Runtime 001 — Typed task envelope:** Rust task IDs, organ routing, resource budgets, result/error contracts.
4. **Dread Supervisor 001 — Process isolation:** timeouts, memory limits, cancellation, concurrency, and audit manifests.
5. **Dread Verify 001 — Lean boundary:** formalize task-state transitions, permissions, and promotion rules; integrate Lean checks.
6. **DreadMemory 001 — Evidence store:** SQLite schema for tasks, claims, assumptions, artifacts, citations, and verification outcomes.
7. **Dread Local AI 001 — Model adapter:** connect the existing local inference endpoint through a structured proposal protocol.
8. **AMD Compute 001 — ROCm experiments:** benchmark verified GPU workloads and only then add GPU dispatch.
9. **DREAD-0 — Hardware research loop:** emit and verify small RTL candidates; run Verilator/Yosys/OpenROAD before considering FPGA or silicon.

## Non-goals for the first production slice

- Replacing NullClaw.
- Rewriting SymPy, Lean, an LLM inference engine, SQL, or ROCm.
- Claiming a custom ASIC, memristor, or in-memory-compute design is feasible before simulation and physical measurements.
- Allowing a model to bypass Rust policy checks or Lean proof requirements.
