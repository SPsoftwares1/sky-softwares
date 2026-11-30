# Portfolio readiness audit

This is an evidence audit of the public DK repository—not an assessment of the owner's potential, experience outside this repository, or eligibility for any specific job.

## Snapshot

**Repository evidence: early-stage (roughly 2/10 for a systems-job portfolio).** This qualitative rating is deliberately conservative. The project has scaffolds and thoughtful architecture, but limited demonstrated implementation, validation and operating evidence.

## Target lanes and gaps

| Lane | Evidence in DK | Highest-impact gaps |
|---|---|---|
| Junior systems software | Rust CLI, C++ worker-pool scaffold | build/test evidence, Linux fundamentals, profiling, concurrency and debugging |
| Backend/platform | architecture and mission ledger | network service, persistence model, API, deployment and observability |
| Rust | CLI and JSON storage | integration tests, Clippy, error model, async/networking, property tests |
| C++ | scheduler scaffold and benchmark experiment | scheduler tests, error reporting, build verification, profiling |
| Agent runtime | proposed capability architecture | enforceable tool permissions, execution sandbox, audit trail, failure tests |
| Hardware research | Dread architecture and board config | measured baseline, simulator/RTL and reproducible validation |

## Pareto priority

1. Make Rust CI reliable and expand Crypt test coverage.
2. Compile, test and improve the C++ scheduler.
3. Establish an honest, repeatable Rust/C++ benchmark with matched workload semantics.
4. Implement one useful Linux-facing tool or networked service.
5. Add runtime permissions and auditability only when the runtime is real.
6. Build the DDB-0 simulation after profiling a concrete workload.

## Remote-role signals

Representative recent job descriptions and listings emphasize Linux, networking, concurrency, distributed systems, profiling, observability, cloud/container tooling, C++/Rust, and evidence of shipped software. Some roles are senior and require years of experience. A portfolio cannot substitute for those requirements; it can demonstrate practical skills and help target entry-level, junior, transitional, or contract roles that match actual qualifications.

## Evidence-based application rule

Do not describe a planned module as implemented. Link applications to code, test logs, CI, measurements and demos. Tailor applications to the requirements actually met, and explicitly distinguish learning goals from professional experience.
