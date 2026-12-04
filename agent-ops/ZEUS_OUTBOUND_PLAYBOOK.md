# Zeus / DK — Account Research & Outbound Playbook
**Version:** 0.1 · 2026-12-04 · **Branch:** zeus/market-thesis-v1
**Purpose:** replace keyword-matched mass pitches with account-specific discovery.

## Rule zero: a hiring post is a signal, not a lead

A company hiring inference, kernel, runtime, or platform engineers may be investing in those capabilities. It does not prove it has a verification problem, budget, or interest in DK. Every account must be qualified through public evidence and a human conversation. Never fabricate a named contact, private email, customer relationship, uptime, or benchmark.

## Account shortlist — research queue, not confirmed prospects

| Priority | Account | Public signal | Buyer roles to identify | Discovery hypothesis |
|---|---|---|---|---|
| A1 | Baseten | Public postings include inference performance and GPU kernel engineering | VP/Director Inference, Runtime Engineering Manager, Developer Platform lead | How do optimization and model-serving changes get regression-tested before rollout? |
| A1 | Modal | Public posting for inference runtime engineering | Runtime Engineering lead, Platform Reliability lead | How are agent-created infrastructure/runtime changes constrained and verified? |
| A1 | Together AI | Public inference/compute infrastructure engineering roles | Inference Platform lead, Reliability Engineering lead | What evidence is required before a serving/configuration change ships? |
| A1 | Fireworks AI | Public performance optimization role | Performance Engineering lead, Inference Platform lead | Can a narrow verifier catch semantic regressions in optimization/config transformations? |
| A2 | CoreWeave | Public inference and GPU-kernel optimization roles | AI Platform Engineering, Developer Infrastructure, SRE | How do teams validate infrastructure and serving changes across heterogeneous workloads? |
| A2 | Anyscale | Public distributed inference engineering roles | Ray/Runtime Engineering, Platform lead | Where do agent orchestration and runtime policy checks sit in the deployment pipeline? |
| A2 | NVIDIA | Public AI inference performance role spanning serving software, distributed runtimes, kernels and profiling | Inference Performance, Developer Tools, Systems Software | Is there a narrow reproducibility or verification toolchain gap around optimization workflows? |
| A2 | Perplexity | Public AI inference engineering role | AI Systems, Inference Infrastructure | How are tool execution and runtime changes tested and audited? |

**Evidence source:** 2026 employer-posted salary/role compilation, updated October 16, 2026: https://inferenceinterviews.com/guide/inference-engineer-salary
**Primary posting example:** NVIDIA Senior Software Engineer — AI Inference Performance: https://nvidia.wd5.myworkdayjobs.com/NVIDIAExternalCareerSite/job/US-CA-Santa-Clara/Senior-Software-Engineer---AI-Inference-Performance_JR2024262

Before sending a message, open the company's current careers page and find one current, specific posting or technical release. If the signal is stale, replace it. Do not infer that an individual hiring manager owns the problem.

## Qualification score (0–10)

Score each account before it enters active outreach:

- **Pain evidence (0–3):** public issue, engineering post, incident, or interview explicitly describing the target verification problem.
- **Technical fit (0–2):** one transformation class is within DK's supported verifier domain.
- **Buyer access (0–2):** identifiable engineering owner or warm introduction.
- **Timing (0–1):** active launch, hiring, migration, or platform change.
- **Pilot feasibility (0–2):** can isolate a 2-week workflow and agree on acceptance criteria.

A hiring signal alone scores at most 1 point. Active outreach threshold: 6/10. Below 6: research, do not pitch.

## What we sell in the first conversation

Do not pitch "zero hallucinations," "95% gross margin," "enterprise-ready," or "fully autonomous" without evidence.

Pitch one bounded outcome:

> We select one class of AI-proposed transformation, define the invariants that must hold, run deterministic checks before downstream execution, and report exactly which cases passed, failed, or require human review.

Possible pilot scopes:
1. Algebraic/symbolic rewrite verification within a defined supported domain.
2. Compiler/IR rewrite equivalence for a specific intermediate representation.
3. SQL rewrite validation against a bounded schema and test dataset.
4. Configuration/policy transformation checked against explicit invariants.

If the current implementation cannot demonstrate the chosen check end-to-end, do not sell it yet. Build the demonstrator first.

## Personalized discovery messages

These are first-contact drafts. Confirm the current public signal and personalize the bracketed line before sending.

### Baseten
**Subject:** Regression evidence for inference optimizations

Hi Baseten team — I noticed your public hiring around inference performance and GPU kernels. I'm researching how inference teams prove that performance-oriented changes preserve the intended behavior across supported workloads. We're building DK/Zeus, a bounded verification layer for selected transformations, and I'm looking for one engineering team willing to pressure-test a narrowly scoped proof-of-value. Is semantic regression checking for optimization/config changes owned by your inference runtime group, or another team?

### Modal
**Subject:** Verification gates around inference runtime changes

Hi Modal team — I saw the public focus on inference runtime engineering. I'm trying to understand how runtime changes and agent-created infrastructure operations are constrained and verified before they affect production workloads. DK/Zeus is developing execution contracts plus deterministic checks for supported transformation classes; I would value 20 minutes to compare the problem definition with your current workflow. If there's no fit, a pointer to the right owner is enough.

### Together AI
**Subject:** Reproducible checks for serving changes

Hi Together AI team — your public inference/compute engineering activity makes your platform a useful place to study serving-change verification. How do you currently capture reproducible evidence that a proposed serving or configuration transformation preserves required behavior? We're exploring a small integration that gates one transformation class with explicit invariants and a machine-readable receipt. Would a short technical discovery call be appropriate?

### Fireworks AI
**Subject:** A narrow verifier for performance changes

Hi Fireworks AI team — I noticed public hiring related to performance optimization. I'm exploring whether a deterministic verification step can complement performance benchmarks by checking semantic invariants before an optimized path is accepted. DK/Zeus is not a general AI safety claim; the pilot would cover one precisely defined transformation and publish pass/fail evidence. Is that a problem your performance engineering group is actively evaluating?

### CoreWeave
**Subject:** Evidence-backed validation for AI infrastructure changes

Hi CoreWeave team — I saw public engineering activity around inference and GPU performance. I'm researching how platform teams validate changes to serving configuration and workload execution across different environments. DK/Zeus is building a bounded execution-contract and verification layer; could I ask which group owns this class of pre-deployment checks?

## Follow-up sequence

- Day 0: one tailored email or professional-network message.
- Day 4: one follow-up with a concrete technical example, not a generic reminder.
- Day 10: close the loop politely; stop unless they respond or a new relevant signal appears.

No scraping personal emails, no bulk sending, no false urgency, no repeated messages after opt-out. Keep a human approval gate before every outbound send.

## CRM record schema

Each account row should contain:
- `account`, `domain`, `source_url`, `source_date`
- `signal_summary`, `signal_type`, `signal_freshness`
- `buyer_role`, `verified_contact_name`, `contact_source`
- `pain_hypothesis`, `supported_DK_operation`, `pilot_acceptance_criteria`
- `qualification_score`, `status`, `last_touch`, `next_action`
- `consent_or_opt_out`, `notes`

Statuses: `RESEARCH` → `QUALIFIED` → `DRAFT_READY` → `APPROVED_TO_SEND` → `SENT` → `REPLIED` → `DISCOVERY` → `PILOT_PROPOSED` → `WON/LOST`.

## Replace the old lead-generation logic

The previous proposed scout approach searched a broad job feed and filtered on generic words such as "mcp", "rust", "llm", "agent", "python", "c++", and "zig". That finds engineering hiring, not necessarily buyers. A useful Zeus scout must:
1. Discover accounts from product launches, technical posts, incidents, open-source issue discussions, and relevant hiring.
2. Store the source URL and observed date for every signal.
3. Identify the exact workflow potentially affected.
4. Map the likely buyer role (not invent a person's identity).
5. Score pain, technical fit, access, timing, and pilot feasibility.
6. Generate a message only after qualification.
7. Require human approval before sending.
8. Record replies and update the hypothesis based on actual evidence.

## Daily operating cadence

- 08:00 — refresh signals and mark stale evidence.
- 08:15 — score accounts; surface only the top 5 new/changed accounts.
- 08:30 — prepare 1–3 personalized drafts with source links.
- Human review — approve, edit, or reject.
- End of day — log responses, objections, next actions, and learnings.

Do not automate outbound sending until deliverability, compliance, suppression lists, and approval workflows are implemented.

## Success criteria for the first 14 days

- 30 researched accounts with source-backed signals.
- 10 accounts scoring 6/10 or higher.
- 10 personalized, human-reviewed first contacts.
- 3 substantive technical conversations.
- 1 paid assessment or a documented reason the offer failed.

These are execution targets, not a prediction of conversion.
