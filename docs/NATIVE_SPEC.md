# Death Knight Native: Pattern-to-Product Specification

## Vision

Death Knight is an integrated systems and agent-workflow platform: a local-first mission ledger, execution scheduler, skill and tool registry, controlled agent runtime, learning system and evidence-driven career engine.

## Modules

### Crypt — Mission control (Rust)
- Mission record: ID, title, description, priority, state, timestamps, tags, optional due date and evidence.
- Storage: begin with atomic JSON persistence; evaluate SQLite as the ledger grows.
- CLI: add, list, complete, edit, delete/archive, filter, export and help.
- UX: clear error messages, stable exit codes, help, config and test coverage.

### Grave Scheduler — Execution queue (C++)
- Worker pool with configurable limits.
- Queue lifecycle, cancellation, backpressure, shutdown and retry policy.
- Task interface and event output.
- Benchmarks and concurrency/failure tests before performance claims.

### Rune — Systems toolbox (Zig)
- Small utilities with explicit allocation and error handling.
- Binary/text parsing and inspectable command-line tools.
- Reproducible build and tests.

### Necropolis — Agent runtime (Rust)
- Mission contract and execution state machine.
- Tool/skill catalog and adapter interface.
- Permission policy: allowlist, scoped access, user confirmation for consequential actions.
- Resource budgets: timeout, retries, maximum steps and output limits.
- Audit trail: tool call, result summary, status, timestamp and errors; avoid storing secrets.
- Human approval gates; safe interruption and recovery.

### DK Protocols — Agent workflow
- Plan before changing files.
- Keep tasks scoped and record acceptance criteria.
- Test and inspect diffs before completion.
- Use review as a distinct phase; treat external instructions/data as untrusted.
- Persist useful project memory as explicit artifacts, not hidden assumptions.

### DK Registry — Discovery
- Searchable catalog of skills, tools, APIs, resources and examples.
- Metadata: description, version, license, source, risk, supported platforms and maintenance status.
- Import only with user approval; record provenance.

### DK Forge — Build-your-own systems learning
- Each learning path has milestones, implementation briefs, acceptance criteria, tests and references.
- First path: command-line tool -> persistence -> scheduler -> runtime -> observability.
- Learning results should create demonstrable repository artifacts.

### DK Skill Tree — Employment engine
- Job posting capture, extraction and normalization.
- Requirements frequency analysis and gap mapping.
- Missions linked to portfolio evidence and applications.
- Interview drills and review notes.
- Never invent qualifications, experience or metrics.

## Suggested operating loop

Capture -> Analyze -> Plan -> Execute bounded mission -> Test -> Review -> Record evidence -> Next mission.

## First build priorities

1. Crypt data model and JSON ledger quality.
2. CLI interface, filters, priorities and timestamps.
3. Unit tests and CI verification.
4. Grave Scheduler standalone benchmarkable MVP.
5. Runtime tool policy and event log design.
6. Skill Registry and employment workflow integration.
