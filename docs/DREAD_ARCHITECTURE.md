# Dread Architecture

Dread Architecture is Death Knight's long-range hardware/software co-design research branch. It begins with reproducible software workloads and evolves only measured, verified kernels toward FPGA and ASIC experiments. Agent-generated proposals are hypotheses—not trusted hardware.

## Principle

Software is the experimental laboratory; hardware is the crystallized result of what software learned.

## Architecture layers

1. **Dread Cognitive Layer** — agents formulate workload hypotheses, propose kernels, analyze results, and produce design artifacts. Agents have no direct actuator access.
2. **Dread Control / Reflex Layer** — deterministic scheduler, resource budget enforcement, validation gates, watchdogs, and safety interlocks.
3. **Dread Hardware Layer** — simulation or explicitly authorized devices, with documented interfaces and timing/energy constraints.

## DDB progression

- **DDB-0 Software prototype:** model board state, workload contracts, resource limits, mission logs and simulated devices in Rust.
- **DDB-1 Multi-agent runtime:** capability interfaces, typed messages, bounded concurrency, state validation and telemetry.
- **DDB-2 Distributed backplane:** transport-independent messages, node identity, fault handling and shared experiment records.
- **DDB-3 FPGA experiments:** only kernels with reproducible baselines and verification; report synthesis and board measurements.
- **DDB-4 ASIC exploration:** physical-design estimates and open-PDK flows; fabrication is not presumed.

## Rust chassis concepts

- DreadCore: register-like software state, resource counters, board configuration and experiment metadata.
- LordState: explicit finite-state machine (Dormant, Observing, Planning, Computing, Verifying, Learning, Failed).
- Action: typed actions constrained by validation and permissions.
- DreadDevice: capability abstraction for simulation or hardware adapters.
- Typed DreadMessage: hypotheses, equations, simulation results, discoveries and failure reports.
- Ownership and borrowing express resource access; runtime budgets and locks still need explicit implementation and testing.

## Initial research SoC: DREAD-0

A candidate small research design—not a committed silicon design—could pair an RV32IM control core with optional math and logic accelerators, SRAM, timers and simple peripheral interfaces. Keep accelerator interfaces narrow, versioned and testable.

### D-MATH candidate workloads
- fixed-point vector operations and coordinate transforms
- small matrix kernels
- selected equation stepping kernels, with precision and error budgets specified

### D-LOGIC candidate workloads
- bounded finite-state-machine transition evaluation
- compact validation and constraint-checking experiments
- testable control-flow primitives

Candidate workload selection requires profiling against CPU software, documenting accuracy, area, latency, power and verification effort.

## Research hypotheses (not designs)

- **State-matter / in-memory computing:** explore analog or nonvolatile compute arrays through published models and simulation; account for noise, drift, precision, endurance and conversion overhead.
- **Computational sensors:** study processing at the sensor/front-end and compare total pipeline latency, energy and accuracy.
- **Parallel exploration rack:** independent nodes explore bounded search spaces and record reproducible results in a knowledge store.
- **BodyLogic:** passive mechanical structures can reduce control/computation demands; evaluate with simulation and appropriate mechanical engineering expertise.

## Autonomous design loop

Workload specification -> baseline profiling -> hypothesis -> candidate architecture -> RTL generation -> lint and simulation -> verification -> synthesis -> physical-design estimates -> measured comparison -> archive/revise.

Every stage has a gate. RTL generation never bypasses verification; synthesis figures are not physical measurements; simulated performance is not claimed as board performance.

Suggested tools (availability and versions to be established in CI or local environments): Verilator, Yosys, OpenROAD/OpenLane, KLayout, open PDKs, and proof tools such as Lean 4 where a formal specification and proof strategy exist. These tools do not automatically prove end-to-end hardware correctness.

## Metrics

- **DOPS:** verified useful state transitions per second, defined per workload.
- **DOPS/W:** useful verified transitions per joule; energy measurement boundary must be disclosed.
- **Dread density:** DOPS per unit area, with the reported area metric specified.
- **DUPW:** verified useful work divided by documented compute cost; cost weights must be explicit.
- Always report correctness, throughput, latency distribution, memory use, energy (if measured), area (if synthesized), toolchain versions and reproducibility details.

## Trust and safety boundaries

- Agent outputs are untrusted input. Validate generated code and configuration.
- No unrestricted agent control of physical devices. Device adapters require explicit authorization, deterministic limits, interlocks, emergency stop and human review for hazardous operations.
- Keep simulation and hardware execution clearly separated.
- Preserve artifacts, logs, test vectors, source hashes and configuration for reproducibility.

## First deliverables

1. Rust DDB-0 state model and configuration loader.
2. Workload interface and simulated device.
3. A reproducible fixed-point/vector benchmark with correctness tests.
4. DKL campaign describing a bounded experiment.
5. RTL only after a software workload is measured and scoped.
