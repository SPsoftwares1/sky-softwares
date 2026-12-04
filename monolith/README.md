# Monolith Ontology Kernel 001

Monolith is the industrial knowledge and evidence layer for DK. This first C++23 slice provides a real SQLite-backed graph foundation: entities, typed relationships, and source evidence.

## What exists in this milestone

- C++23 library with a narrow public API.
- SQLite persistence with foreign-key enforcement and indexes.
- Entity records with typed kinds and JSON-object attributes.
- Evidence records with source URI, SHA-256 digest, capture time, and bounded confidence.
- Relationships connecting entities, optionally anchored to evidence.
- Queries by entity kind and a SQLite integrity check.
- CTest smoke tests for inserts, queries, invalid JSON, confidence bounds, and persistence integrity.

This is a foundational storage kernel, not yet a complete ontology reasoner, regulatory interpretation engine, robotics digital twin, or production multi-tenant service. Evidence confidence is a recorded metadata field; it is not an automatically calibrated probability.

## Build

Debian/Ubuntu packages:

```sh
sudo apt-get update
sudo apt-get install -y cmake g++ libsqlite3-dev nlohmann-json3-dev
cmake -S monolith -B build/monolith -DCMAKE_BUILD_TYPE=Release
cmake --build build/monolith --parallel
ctest --test-dir build/monolith --output-on-failure
```

## Initial ontology vocabulary

The storage layer intentionally permits domain-specific kinds and predicates. Initial Monolith vocabulary can include:

- Entity kinds: robot, controller, tool, facility, process, hazard, safeguard, requirement, procedure, incident, inspection, evidence_source, supplier, component.
- Relationship predicates: installed_at, controls, connected_to, performs, exposes_to, mitigated_by, requires, verified_by, supplied_by, supersedes, derived_from.

These are application vocabulary proposals, not claims about any regulation or standard.

## Provenance contract

Every externally sourced claim should eventually be represented as a claim linked to one or more evidence records. Preserve source URI, source digest, retrieval time, extraction method, and the original passage or structured datum. Do not promote an agent summary into verified fact without a source and an explicit validation step.

## Next engineering milestones

1. Add evidence retrieval and relationship traversal APIs.
2. Add typed claim/assertion records with provenance and conflict handling.
3. Add JSONL import/export and a read-only query CLI.
4. Add Monolith-to-Zeus capability adapters with explicit read/write permissions.
5. Add robotics asset, hazard, safeguard, procedure, and maintenance schemas.
6. Add reproducible validation suites and source-version tracking.

The model may propose ontology changes. Deterministic code validates schema constraints and provenance before persistence.
