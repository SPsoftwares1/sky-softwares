# Dread Architecture: Computational Organs

C++ is the dedicated systems/performance organ in Death Knight's heterogeneous computational chassis. Language-specific agent profiles are toolchain + capability + execution-policy configurations, not separate AI models.

## Organ matrix

| Organ | Toolchain | Responsibilities |
|---|---|---|
| Reasoning / orchestration | Python | Workflows, prototyping, task decomposition, experiments |
| Performance / systems | C++ | CPU engines, simulation, latency-sensitive workloads, engine logic |
| Safe infrastructure | Rust | Resource ownership, runtime, orchestration contracts, safe concurrency |
| Formal methods | Lean | Machine-checked proofs for explicit formal specifications |
| Symbolic mathematics | SymPy | Exact symbolic manipulation and equation derivation |
| Numerical exploration | NumPy / JAX | Numerics, vectorization, parameter sweeps |
| Data organ | SQL | Structured state and evidence retrieval |
| GPU organ | CUDA | GPU kernels and massive parallel computation where supported |

These are optional integration targets, not dependencies of the initial DK build. The chassis must remain usable without all organs installed.

## Computational pipeline

Problem -> symbolic analysis where appropriate -> numerical experiment -> C++ or other implementation -> differential tests/property checks -> benchmark -> evidence record.

Not every problem needs symbolic math or JAX. The runtime records the actual path taken, versions, inputs, validation results and benchmark environment.

## C++ Lord profile

A C++ Lord profile selects C++ build tools, code-analysis tools, sandbox limits, workload capabilities, benchmark harness and review requirements. It is a configurable agent profile, not a claim of an independent intelligence.

Potential tasks: simulation engines, parsers, vector kernels, CPU-bound work, scheduler extensions, native libraries and Verilator-generated model integration.

## Physica loadout

- Brain: shared agent reasoning model
- Math: domain-specific equations, uncertainty and units
- Python: high-level orchestration and analysis
- C++: performance simulation and native kernels
- Instruments: numerical solvers, symbolic tools, simulators and plotters
- Realm: bounded, reproducible computational sandbox

## Verilator and C++

Verilator translates supported SystemVerilog designs into C++ models. Generated models can be compiled and exercised by C++ harnesses. A testbench should drive inputs, sample outputs, check assertions/reference behavior and retain traces or artifacts. Verilator simulation does not alone prove correctness, nor does it imply physical performance.

## Rust and C++ contracts

For DDB-1, benchmark the same defined workload across implementations, but compare only equivalent inputs, semantics and build conditions. Rust's safety guarantees and C++'s flexibility/performance are different attributes—not speed guarantees. Measure throughput, latency distributions, allocations, memory, correctness and failure behavior. Use a narrow versioned C ABI or another explicit boundary when mixing native libraries.

## Governing invariant

AI proposes; deterministic systems verify and execute.

Agent-authored code is treated as untrusted. Compile and test in isolated environments with explicit resource budgets and review gates. Device access is disabled by default. Benchmark results are reproducible artifacts, not agent assertions.
