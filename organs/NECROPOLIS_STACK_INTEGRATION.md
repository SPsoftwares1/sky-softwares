# Necropolis stack integration

This change brings the supplied CPU Hunter and SHADOW engineering assets into Death Knight as maintained organs rather than copying their prototype claims or dependency-heavy implementations.

## Ownership

- **Necropolis / Rust:** mission policy, symbolic inference, proof traces, resource limits.
- **Rune / Zig:** native symbolic agenda propagation and numeric C ABI kernels.
- **Grave Scheduler / C++20:** bounded concurrent execution after authorization.
- **CPU Hunter / Python:** read-only hardware inventory and reproducible CPU workload measurements.
- **SHADOW / Python:** role/capability ontology, dependency-ordered mission plans, deterministic checks, and SHA-256 evidence ledger.
- **Graveyard:** durable mission/evidence storage and provenance.

## CPU Hunter

The uploaded prototype contains useful ideas—AMD host inspection, workload benchmarking, BeastCoder task families, and Red Ripper parallel experiments—but also contains ungrounded claims such as infinite memory/compute, fabricated exaflop figures, simulated quantum boosts, and model generation without a trained language model. Those claims are not carried forward as runtime behavior.

The maintained organ uses the Python standard library by default. Optional `psutil` adds physical-core, memory, and temperature telemetry when the host exposes it. Its microbenchmark emits a deterministic checksum and measured elapsed time; it does not claim a speedup or alter CPU clock, affinity, voltage, or thermal controls.

## SHADOW

The supplied role families and capability graph are preserved as the basis for the planner. Role identifiers and capability identifiers are now validated against the same graph. Mission plans include explicit prerequisite edges and can be checked for dependency order. The evidence ledger stores artifact SHA-256 hashes and detects post-record modification.

## Symbolic policy

The Rust example `death_knight_mission` shows how trusted adapters ground SHADOW validation results, worker identity, capability allow-list membership, resource reservation, and operator approval into facts. Positive Horn rules derive a mission permit and retain a proof trace. Model output is never an authorization fact.

## Commands

```sh
PYTHONPATH=organs/cpu-hunter python -m cpu_hunter.cli inspect
PYTHONPATH=organs/cpu-hunter python -m cpu_hunter.cli benchmark --length 65536 --iterations 20 --repeats 5

PYTHONPATH=organs/shadow-engineering python -m shadow.cli check-ontology
PYTHONPATH=organs/shadow-engineering python -m shadow.cli plan organs/shadow-engineering/examples/mission.json

cargo run -p dk-symbolic --example death_knight_mission
```

Install optional host telemetry with `python -m pip install -e 'organs/cpu-hunter[telemetry]'`.

## Verification boundaries

The Python tests run without third-party packages. CI tests Rust, Zig, C++ and Python components independently. Cross-language process orchestration, an LLM provider, persistent mission dispatch, and automatic artifact ingestion are not claimed by this integration. CI is enabled for stacked pull requests so the integration is tested before its symbolic-runtime parent is merged.
