# DK_OBJECTIVES.md — Active AI Engineering Backlog

> **Operating rule:** Maximum 10 objective IDs. A new bottleneck cannot be added until an existing objective is resolved, parked, or Unsummoned. AI news without a direct target ID is archived without scoring.
>
> **Evidence rule:** Repository observations are separated from hypotheses and proposed acceptance thresholds. A branch, scaffold, or authored test is not equivalent to a merged, executed, production-verified feature.

**Last Updated:** 2026-12-27  
**Repository snapshot:** `SPsoftwares1/sky-softwares`, `main` at `0688a33bba27342621fbbecb7b39c35567b3b4c3`  
**Review cadence:** Monthly Compass (status/evidence refresh) · Weekly Deep Dive (incoming-news scoring)

---

## 1. The 10-Item Bottleneck Backlog

| ID | Subsystem | Real bottleneck (problem statement) | Current workaround / baseline | What "solved" looks like (acceptance criteria) | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **OBJ-01** | Crypt (Rust) | Mission-ledger writes are atomic-renamed but not coordinated across concurrent writers; IDs are derived from the current maximum, and malformed persistence must be proven to fail safely. | JSON file, temporary-file write + rename, sequential ID assignment, CLI tests for add/list/complete and missing IDs. | Concurrent writer tests show no lost missions or duplicate IDs; crash/recovery tests cover interrupted writes; malformed data returns a typed error without silently resetting state; documented backup/restore test passes. | `ACTIVE` |
| **OBJ-02** | Grave Scheduler (C++20) | The worker pool has an unbounded queue, silently discards task exceptions, and exposes no cancellation, capacity/backpressure, or observable task-failure contract. | Mutex/condition-variable worker pool; submit rejects empty tasks and submissions after shutdown; workers drain queued tasks on shutdown. | Configurable bounded capacity; explicit accepted/full/stopped result; defined drain-vs-cancel shutdown semantics; exception/error reporting; deterministic concurrency, saturation, shutdown-race and failure tests; benchmark with reproducible workload. | `ACTIVE` |
| **OBJ-03** | Rune / Zig | Zig ownership is split: `rune/zig/main.zig` is only a bootstrap executable while `engines/zig` contains a separate C-ABI kernel used by CI. The canonical Rune interface and integration contract are unclear. | Existing Zig dot-product engine and Rust FFI parity path under `dk-core`; Rune bootstrap prints a startup message. | One documented canonical Rune package/API; explicit allocator and error contracts; parser/binary utility with malformed-input tests; stable C ABI where needed; CI tests the canonical Rune target and Rust interop. No duplicate competing Zig entry points without a documented reason. | `ACTIVE` |
| **OBJ-04** | Local Inference (Ollama / Necropolis) | The AMD Ryzen AI Max+ 395 / Radeon 8060S / 128-GiB host has a local Ollama setup, but DK has no current reproducible latency, memory, throughput, or task-quality baseline for its preferred models and context sizes. | Prior host configuration reported Ollama with `qwen2.5-coder:7b` and `hermes3:8b`; long-context work has sometimes been offloaded. These are configuration observations, not current benchmark results. | A versioned benchmark records model/runtime versions, quantization, context length (including 16k), prompt/output tokens, TTFT, tokens/sec, p50/p95 latency, peak system/GPU memory, failures and task-quality score over repeated runs. Select local-vs-remote routing from measured results; publish reproducible artifacts. | `MONITORING` |
| **OBJ-05** | Blight (Research / Employment) | Blight acquisition and job-posting extraction are being developed on feature branches, but the inspected `main` snapshot does not contain an integrated Blight pipeline. Source provenance, safe retrieval, extraction quality, deduplication and the employment/commercial boundary must survive integration. | Active Blight branches cover JSON-LD extraction, URL/authority validation, egress policy and pinned socket connections. Open PR #47 adds validated numeric destination pinning; its latest observed workflow run succeeded. It remains an unmerged PR, not a main-branch capability. | Integrated pipeline stores source URL, retrieval time, employer identity, raw/evidence references, normalized fields and parser version; rejects unsafe destinations and oversized/untrusted input; deduplicates deterministically; has fixture-based extraction tests and false-positive metrics; emits `VerifiedEmploymentPacket` only through the employment boundary; commercial leads remain separate. | `ACTIVE` |
| **OBJ-06** | Graveglass (Verification / Evidence) | A hash-chained JSONL ledger exists on `dk/necropolis-local-ai`, but it is not present in the inspected `main` tree. Its append path verifies before writing without cross-process serialization, so concurrent appenders can race sequence/head selection. Test-runner output is not yet proven to gate all commits. | Branch implementation provides append, tail, SHA-256 chain verification, tamper detection and `sync_all`; tests are authored in `necropolis/src/ledger.rs`. | Mergeable, integrated ledger with locked/transactional append semantics and concurrent-writer tests; records command, tool/model/backend, input/output digests, source revision, test exit status and artifact references; CI emits a machine-readable verification report; commit/release gate rejects missing or failed evidence. | `ACTIVE` |
| **OBJ-07** | Omen (Orchestration) | The architecture calls for multi-step mission execution, but the inspected `main` roadmap still lists the Necropolis runtime and recoverable execution as unimplemented. Interrupted work therefore has no demonstrated, durable resume contract in the mainline. | Manual prompt-chain restart and mission records in Crypt; design specifications describe a mission state machine and execution budgets. | Persisted state machine with stable mission/step IDs, input/output references, idempotency keys, bounded retries/timeouts, explicit approval states and last-verified-step recovery; fault-injection tests prove resume does not repeat completed side effects. | `NOT STARTED` |
| **OBJ-08** | Necropolis (Context / State) | Project architecture, actual repository state, feature branches and ChatGPT Project context can drift. No mainline automated mechanism currently proves that a status claim matches files, commits, CI and release artifacts. | Markdown architecture/roadmap documents and manual context updates. | Generate or validate `DK_STATE.md` from repository evidence; each claim carries path/ref/commit/test provenance and an implementation state; CI flags stale or unsupported claims; branch-only work is never reported as merged/mainline. | `NOT STARTED` |
| **OBJ-09** | MCP / Tooling (Crypt) | The current MCP server's API-key and credit-ledger paths have unsafe failure/concurrency properties: key derivation uses an embedded constant, key-file parse/read errors fall back to an empty ledger, credit persistence errors are ignored, and read-modify-write operations are not synchronized. Tool execution also needs explicit resource bounds. | Rust `tiny_http` MCP server, Stripe webhook handling, JSON API-key file, HMAC/SHA-256 helpers, and symbolic tools (`egglog_rewrite`, `symbolic_verify`). | Cryptographically random bearer tokens; secrets supplied through managed configuration; fail-closed typed storage errors; transactional/locked credit consumption and idempotent webhook processing; bounded request bodies, tool execution deadlines/output limits, strict argument validation and stable error codes; adversarial and concurrent request tests. No credentials or raw secrets in logs. | `ACTIVE` |
| **OBJ-10** | Commercial / Revenue | The repository exposes Stripe pricing and a paid MCP verification offer, and has separate commercial feature branches, but a repeatable customer path from verified capability to safe demo, entitlement, delivery and support evidence is not established in the inspected mainline. | README advertises verification-credit packs, a dedicated node and custom integration; commercial branches include SupportCrypt and revenue work. Branch presence and published checkout links do not prove a completed customer delivery. | Reproducible demo/package with documented scope and limits; sandboxed purchase-to-entitlement-to-usage-to-receipt test; idempotent billing reconciliation; customer-visible evidence/report; support and refund path; no employment data or unverified job leads crossing into commercial revenue records. | `ACTIVE` |

**Status counts:** 7 `ACTIVE` · 1 `MONITORING` · 2 `NOT STARTED` · 0 `BLOCKED` · 0 `PARKED` · 0 `RESOLVED`.

### Evidence and interpretation notes

- The repository snapshot is the public `main` branch at commit `0688a33`. The latest observed main-branch DK CI run is run #81 (2026-12-04), completed successfully. This does not verify later feature branches or current local machine state.
- PR #47 (`blight/pinned-socket-egress-001`) is open and unmerged. Its latest observed workflow run (#51) completed successfully on 2026-12-27. The PR description explicitly excludes TLS, HTTP, redirects, response streaming and employer-domain ownership verification.
- The Graveglass ledger is on `dk/necropolis-local-ai`, not in the inspected main tree. Its authored tests are not represented here as a verified current CI result.
- Hardware and Ollama model names are carried forward from previously reported host configuration. No current benchmark numbers are asserted.
- Acceptance thresholds that depend on measured latency, throughput or extraction quality must be set after collecting a baseline; do not invent a performance improvement percentage before measurement.

---

## 2. Graveglass Gate — Incoming AI News Filter

When Blight discovers a model, paper, library or tool, it must map to exactly one or more existing objective IDs before scoring. If no objective is directly addressed, archive immediately.

Score each axis 0–3. Experiment only when the total is at least 6/9.

- **Impact**
  - 0 — Cosmetic or marginal.
  - 1 — Minor convenience.
  - 2 — Measurable speed, quality, cost or reliability improvement.
  - 3 — Removes a demonstrated blocker or enables a required capability.
- **Credibility**
  - 0 — Rumor, hype thread or marketing teaser.
  - 1 — Blog with non-reproducible or cherry-picked examples.
  - 2 — Official release notes with relevant benchmarks or implementation detail.
  - 3 — Primary paper, reproducible code, independently reproducible benchmark, or inspectable open weights.
- **Recency / Usability**
  - 0 — Rumored, waitlist-only or inaccessible.
  - 1 — Restricted API or material integration barriers.
  - 2 — Publicly usable now.
  - 3 — Tested drop-in fit for the relevant DK stack and host.

**Gate record must include:** target OBJ-ID, score and evidence for each axis, original URL/version/release date, license, hardware/runtime requirements, experiment budget, and a falsifiable success condition. A score is a triage decision, not proof that a tool works.

---

## 3. Necropolis Log — Surviving Items (score ≥ 6)

No incoming model, paper, library or tool has been entered as a passing Graveglass experiment in this initial backlog. Existing repository components and feature branches are engineering evidence, not AI-news candidates.

Use this record for each passing item:

### `[YYYY-MM-DD]` — [Item / Model / Tool]
- **Target:** `OBJ-XX`
- **Graveglass Score:** `X/9` (Impact: `X` · Credibility: `X` · Usability: `X`)
- **Original:** [URL, version, release date]
- **Claim:** [What was actually released or tested; no marketing language]
- **Limits:** [Hardware, license, benchmark, compatibility and security constraints]
- **Experiment:** [One falsifiable 30–60 minute test]
- **Next Action:** `TRY` | `MONITOR` | `DISCARD`
- **Experiment Result:** [Branch, commit, CI run, benchmark artifact or explicit failure]

---

## 4. Unsummoned — Retired / Resolved

Move an objective here only after its acceptance criteria are satisfied or its scope is obsolete. Preserve reusable code, benchmark data and lessons. Reopening requires a new evidence-backed reason and must respect the ten-ID limit.

| ID | Retired Date | Reason (`RESOLVED` / `OBSOLETE`) | Reusable Artifact / Lesson Preserved |
| :--- | :--- | :--- | :--- |
| — | — | No objectives retired in this initial snapshot. | — |

---

## 5. Source Index

- [Repository main snapshot](https://github.com/SPsoftwares1/sky-softwares/tree/main)
- [Crypt mission ledger](https://github.com/SPsoftwares1/sky-softwares/blob/main/crypt/src/main.rs)
- [Crypt MCP server](https://github.com/SPsoftwares1/sky-softwares/blob/main/crypt/src/mcp_server.rs)
- [Grave Scheduler header](https://github.com/SPsoftwares1/sky-softwares/blob/main/grave-scheduler/cpp/scheduler.hpp)
- [Grave Scheduler implementation](https://github.com/SPsoftwares1/sky-softwares/blob/main/grave-scheduler/cpp/scheduler.cpp)
- [Rune Zig bootstrap](https://github.com/SPsoftwares1/sky-softwares/blob/main/rune/zig/main.zig)
- [Zig engine integration notes](https://github.com/SPsoftwares1/sky-softwares/blob/main/engines/zig/README.md)
- [CI workflow](https://github.com/SPsoftwares1/sky-softwares/blob/main/.github/workflows/ci.yml)
- [Architecture roadmap](https://github.com/SPsoftwares1/sky-softwares/blob/main/docs/ROADMAP.md)
- [Necropolis / Graveglass branch implementation](https://github.com/SPsoftwares1/sky-softwares/blob/dk/necropolis-local-ai/necropolis/src/ledger.rs)
- [Blight pinned-egress PR #47](https://github.com/SPsoftwares1/sky-softwares/pull/47)
- [Main-branch DK CI run #81](https://github.com/SPsoftwares1/sky-softwares/actions/runs/47343340040)
- [Blight PR workflow run #51](https://github.com/SPsoftwares1/sky-softwares/actions/runs/52135101809)
