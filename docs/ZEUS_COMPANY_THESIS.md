# ZEUS — Company Thesis & Market Attack Plan
**Version:** 0.1 · **Date:** 2026-12-04 · **Status:** thesis to validate, not a claim of product-market fit

## Executive decision

Build **Zeus: the Proof-Carrying Execution System**.

Zeus is not another chatbot, agent framework, or prompt manager. It compiles a human objective into an execution contract, routes work to the best available agents/tools, enforces authority and resource limits, verifies outcomes where possible, and emits an evidence-backed receipt.

**Core promise:** "Tell Zeus what must become true. Zeus plans, executes within approved boundaries, proves what changed, and tells you what remains unverified."

This translates the Zeus specification's interaction model — **Intent → Reality** — into a sellable software primitive.

### Why this is a real market, not just a clever interface

- Gartner forecast worldwide AI spending of $2.7T in 2026 and $4.0T in 2027; its November 2026 forecast places AI infrastructure at $2.4T in 2027. These are analyst forecasts, not Zeus's addressable market. Source: https://www.gartner.com/en/newsroom/press-releases/2026-11-12-gartner-forecasts-artificial-intelligence-infrastructure-spending-in-2027
- IDC's November 2026 summary reports $121.4B AI infrastructure spending in Q2 2026 (+53% YoY) and says CPU-based infrastructure grew 61%, driven partly by agent orchestration and data pipelines. This matters because the control plane around models is also becoming infrastructure. Source: https://www.idc.com/resource-center/blog/ai-infrastructure-spending-jumps-to-121-billion-in-q2-2026/
- IDC's 2026 agentic-platform assessment describes three converging capabilities: build/deploy, orchestration, and security/governance. It reports that 95% of surveyed organizations had at least one agent workflow in production by July 2026. This means "we orchestrate agents" is not differentiated enough. Zeus must own the stronger layer: execution contracts, evidence, and outcome accountability. Source: https://www.sas.com/content/dam/sasdam/documents/2026-11/idc-marketscape-worldwide-agentic-ai-platforms-2026-vendor-assessment.pdf

## The distinctive product category

### Proof-Carrying Execution (PCE)

Every Zeus mission becomes a typed, versioned contract:

1. **Intent** — desired state, not a vague task description.
2. **Constraints** — budget, deadline, allowed systems, data boundaries, risk class.
3. **Plan** — a dependency graph with preconditions, expected effects, and rollback strategy.
4. **Authority** — capability tokens specifying which operations can run automatically and which require approval.
5. **Execution** — delegated to NullClaw, local models, remote models, C++ workers, and approved APIs.
6. **Verification** — tests, invariants, signatures, reconciliation, independent checks, or explicit "not verifiable".
7. **Receipt** — proposed / executed / tested / verified states, artifacts, logs, cost, latency, and unresolved risks.

The product does **not** claim every real-world outcome can be mathematically proven. It records the exact verification method and confidence boundary. This honesty is a feature.

### Zeus concepts become concrete mechanisms

| Zeus source concept | Product mechanism |
|---|---|
| Intent Capture | Typed Intent Contract (goal, constraints, unknowns, success criteria) |
| Charge | Context/evidence accumulator with provenance and confidence |
| Temple Compression | Planner that reduces the mission to a dependency DAG and minimal tool calls |
| Bolt Routing | Cost/latency/capability-aware model and tool router |
| Lightning Threshold | Risk gate: auto-execute, ask one question, or request approval |
| Strike | Execute approved plan and produce a receipt |
| Cyclopean charge stacks | Independent evidence sources/checks; no fake "full charge" from repeated model opinions |
| Lightning Storm | Multi-stage execution with checkpoints, budgets, and cancellation |

The Greek/mythic language is the product identity. Internally, the implementation remains measurable engineering.

## The billion-dollar-scale hypotheses

These are **venture-scale hypotheses**, not revenue forecasts or promises. Each can grow from a narrow paid product into a platform.

### 1. Zeus PCE — the execution-contract layer (FLAGSHIP)

**What it does:** An agent-independent runtime that converts intent into constrained, observable, verifiable actions across code repositories, cloud infrastructure, APIs, and business systems.

**Why it could become large:** Every enterprise adding agents needs to control what those agents can change, how they prove it, and who is accountable when a workflow fails. The durable asset is the contract/evidence protocol and the execution history, not a model wrapper.

**First wedge:** AI software engineering teams running coding agents with repository write access. Zeus wraps one bounded change workflow: issue → plan → patch → build/test → diff review → evidence receipt. It never merges or deploys without explicit policy approval.

**Expansion:** CI/CD, cloud changes, data migrations, finance operations, procurement, support operations, and robotics/industrial control where actions must be bounded.

### 2. Zeus Foundry — autonomous micro-enterprise launch and operations

**What it does:** A user states a business objective ("launch a niche compliance-reporting service for X"). Zeus researches a niche, constructs an offer, creates the website/API/workflow, configures billing, sources prospects, prepares outreach, tracks delivery, and improves margins.

**Differentiator:** Not "AI starts a business" as a demo. Each business function is an executable mission with unit economics, approvals, customer evidence, and a ledger. Human approval remains mandatory for spending, contracts, regulated advice, and outbound sending.

**Monetization:** Setup fee + recurring operations subscription + usage. The long-term platform could operate portfolios of narrow software services.

**First wedge:** Build and operate one productized technical service from DK: deterministic verification for AI-generated code/math transformations.

### 3. Zeus Sovereign Mesh — private compute and agent capacity exchange

**What it does:** A policy-aware scheduler that places inference and execution across a customer's local workstation, on-prem servers, cloud GPUs, and approved model APIs based on privacy, latency, cost, and workload requirements.

**Differentiator:** The system sells workload outcomes and policy guarantees, not raw tokens. It routes small/structured tasks to local CPU/GPU, heavy inference to the right endpoint, and sensitive tasks only to approved private nodes.

**Why now:** Inference and orchestration costs are becoming operational infrastructure concerns. IDC reports CPU infrastructure growth alongside accelerated infrastructure growth; Gartner expects inference demand to keep expanding.

**First wedge:** Local-first execution on AMD Halo with a measured fallback path to cloud APIs. Do not claim "zero cost": local compute has hardware depreciation, power, maintenance, and opportunity cost.

### 4. Zeus Design-to-Artifact — verified engineering from specification to manufacturable design

**What it does:** Turns engineering intent into a traceable chain: requirements → parameterized CAD/code → simulation → constraints → bill of materials → manufacturing instructions → inspection plan.

**Differentiator:** Every artifact carries requirement links, assumptions, simulation results, and failed checks. Start in software-defined systems and electronics enclosures before high-stakes hardware.

**Long-term domains:** Robotics, edge AI devices, industrial equipment, specialized compute modules, and Neptune/Poseidon research. This is a longer-horizon R&D line, not the first cash-flow wedge.

### 5. Zeus Exchange — escrow and settlement for machine work

**What it does:** A marketplace where a company publishes a machine-readable intent contract, qualified agents or specialist services propose execution plans, and work is paid for only when the agreed acceptance evidence is delivered.

**The transaction:** buyer intent → scoped contract → worker/agent selection → budget escrow → bounded execution → independent verification → approval/dispute → settlement.

**Why it could become unusually large:** If agent work becomes a meaningful share of digital labor, businesses will need a neutral way to define tasks, grant authority, compare providers, measure outcomes, and settle payment. Zeus could become the transaction protocol and trust layer for that market rather than owning every worker.

**Differentiator:** the unit of exchange is not a token or API call. It is a mission with explicit preconditions, allowed actions, acceptance tests, provenance, and a receipt. Providers compete on verified outcomes, price, latency, and reliability.

**Hard problems:** acceptance criteria are difficult to standardize; verification can be subjective; disputes and fraud require governance; escrow and payouts introduce payment, tax, and regulatory obligations; marketplace liquidity is a cold-start problem.

**First wedge:** do not launch an open marketplace. First operate Zeus Foundry internally, then sell PCE to a small number of service providers, and only later allow approved providers to fulfill standardized mission types.

## Which one to build first

**Choose Zeus PCE as the platform, and Zeus Foundry as its first internal customer.**

Use Zeus to build and operate a narrow commercial service. That gives two loops:
- External revenue from the first service.
- Product improvement from using Zeus on real work every day.

Do not start with four products. Keep the other three as expansion theses.

## First commercial offer: DK Verification Mission

The current public repository README describes a Rust MCP gateway using egglog and bounded SymPy, an HTTP MCP endpoint, credit packs, a dedicated node, and custom integration work. These are the current product claims in the README; endpoint uptime, Stripe fulfillment, metering correctness, security, and customer outcomes must be independently checked before marketing them as verified.

**Offer:** "We add a deterministic verification checkpoint to one AI-generated transformation in your engineering pipeline."

Initial target transformations:
- Algebraic or symbolic transformations with supported domains.
- Compiler/IR rewrite equivalence.
- SQL/query rewrite equivalence where semantics can be modeled.
- Configuration or policy transformations with explicit invariants.

**Do not market 'zero hallucinations'.** Market a bounded claim: "For supported transformations, Zeus checks specified invariants/equivalence before the downstream action is accepted."

### Pricing experiments (not established prices)

| Offer | Test price | What buyer receives |
|---|---:|---|
| Verification assessment | $500–$1,500 fixed | One workflow mapped, risk analysis, demo, baseline |
| 2-week proof-of-value | $3,000–$7,500 fixed | One integration, test corpus, before/after report |
| Production deployment | $1,000–$5,000/month | Hosted/private endpoint, usage, monitoring, rule maintenance |
| Custom runtime integration | $10,000–$30,000 fixed | Scoped integration and acceptance tests |

These are proposed experiments. Do not assume willingness to pay. Ask for a paid pilot; discount only in exchange for access to a measurable workflow and permission to publish an anonymized case study.

## Initial account map — targets to research, not claimed leads

Prioritize organizations whose products depend on inference performance, agent execution, code transformation, or model serving. The hiring signal is a conversation opener, not proof they need Zeus.

| Account | Why it belongs on the map | First buyer/persona | Zeus angle |
|---|---|---|---|
| Baseten | Public inference-performance and GPU-kernel hiring signals | Inference platform engineering lead | Verification of model-serving config and deployment changes |
| Modal | Inference runtime engineering roles | Runtime/platform engineering | Policy-bounded execution and regression receipts |
| Together AI | Inference/compute infrastructure hiring | Platform reliability lead | Reproducible workload and deployment verification |
| Fireworks AI | Performance optimization hiring | Inference engineering lead | Verified optimization and regression gates |
| CoreWeave | Inference and GPU-kernel roles | Platform engineering / reliability | Evidence-backed infrastructure change workflows |
| Anyscale | Distributed inference roles | Runtime/platform lead | Safe orchestration and reproducible execution |
| NVIDIA | AI inference performance roles | Developer infrastructure / systems team | C++ performance tooling and verified optimization harnesses |
| Perplexity | AI inference engineering roles | AI systems lead | Safe, auditable tool execution around inference services |

Public job-posting evidence and salary bands are summarized in the companion market research below. Treat these as account hypotheses; qualify product fit before outreach.

## High-value engineering career map — build the skills that command premium compensation

The best-aligned specialty for Zeus is **C++ inference/runtime and systems performance engineering**. It directly advances the product and maps to high-paying roles.

| Specialty | Example employer-posted US base bands (2026 postings) | Why it compounds Zeus |
|---|---:|---|
| Inference systems / inference engine | $350K–$850K at some Anthropic postings | Runtime architecture, scheduling, serving |
| GPU/TPU kernel performance | $280K–$850K at some Anthropic postings | Hardware utilization, profiling, kernel design |
| OpenAI inference performance | $266K–$500K | C++ runtime, latency/throughput optimization |
| NVIDIA inference performance | $184K–$356.5K across listed levels 4–5 | CUDA/GPU performance, systems engineering |
| xAI kernels/C++ | $180K–$440K | C++ kernels and performance |

These are unusually broad posting ranges, not typical offers. They are base salary, not total compensation; top endpoints are not normal expectations. Source: https://inferenceinterviews.com/guide/inference-engineer-salary (updated October 16, 2026); NVIDIA role: https://nvidia.wd5.myworkdayjobs.com/NVIDIAExternalCareerSite/job/US-CA-Santa-Clara/Senior-Software-Engineer---AI-Inference-Performance_JR2024262

**C++ capability roadmap:** modern C++20/23, concurrency, memory models, profiling, Linux systems, networking, serialization, inference runtimes, GPU programming, numerical correctness, benchmarking, and distributed systems. Keep Zig for NullClaw/agent integration and Rust for existing DK verification components; do not rewrite working components merely for language purity.

## Product architecture — C++ core, existing systems retained

### Proposed modules

- `zeus::intent` — schema, constraints, success criteria, unknowns.
- `zeus::evidence` — provenance, evidence graph, confidence, freshness.
- `zeus::planner` — task DAG, dependencies, budgets, retry policy.
- `zeus::router` — local model / remote model / deterministic tool selection.
- `zeus::policy` — capability scopes, approval gates, allow/deny rules.
- `zeus::executor` — adapters for NullClaw, MCP, Git, shell sandbox, HTTP.
- `zeus::verifier` — tests, invariants, signatures, reconciliation, proof status.
- `zeus::ledger` — append-only mission events and cost accounting.
- `zeus::receipt` — machine-readable and human-readable outcome reports.

### Keep the existing assets

- **NullClaw (Zig):** agent/runtime worker. Zeus supervises it; Zeus does not replace it.
- **DK Rust + egglog + SymPy:** deterministic verification organ for supported domains.
- **AMD Halo:** local development, local inference, integration and benchmark node.
- **Google Cloud:** optional remote edge/compute when needed; no assumption that the endpoint is currently healthy.
- **Stripe:** billing integration only after test-mode and live-mode end-to-end reconciliation.
- **GitHub:** versioned source, CI, release artifacts, issue-driven missions.

### Required C++ contracts

Every mission must produce:
- `intent.json` — normalized intent and constraints.
- `plan.json` — versioned DAG and required capabilities.
- `events.jsonl` — append-only execution events.
- `evidence/` — test logs, diffs, signatures, external references.
- `receipt.json` — status, costs, evidence IDs, verification method, unresolved risks.

Statuses must never collapse into a single "DONE":
- `PLANNED`
- `APPROVED`
- `EXECUTED`
- `TESTED`
- `VERIFIED`
- `PARTIALLY_VERIFIED`
- `FAILED`
- `BLOCKED`

## 30-day execution campaign

### Days 1–3: establish truth
- Inventory DK repo and preserve all uncommitted work.
- Verify the actual public MCP endpoint, tools, auth, rate limits, and error behavior.
- Run Stripe test-mode purchase → webhook → credit issuance → metered call → refund/reconciliation.
- Publish a reproducible benchmark and threat model.
- Replace unsupported marketing phrases with exact supported guarantees.

### Days 4–10: build the proof loop
- Implement a narrow C++ mission contract and append-only receipt ledger.
- Integrate one existing DK verification operation through a stable adapter.
- Use NullClaw as a delegated worker only through a verified interface.
- Add a human approval gate before external writes, deployment, billing, or outbound communication.
- Build a 20–50 case regression corpus.

### Days 11–17: create a buyer-facing demo
- Demo a code/IR or symbolic rewrite that an LLM proposes.
- Show a valid rewrite accepted, invalid rewrite rejected, and ambiguous rewrite sent to review.
- Report latency, throughput, false acceptance/rejection, cost per verification, and reproducibility.
- Produce a 3-minute demo and technical deployment guide.

### Days 18–24: paid pilot sales
- Build a 30-account list with named engineering leaders, evidence of relevant workflow, and tailored reason-to-contact.
- Contact 5 carefully qualified prospects per business day; no bulk spam.
- Offer a fixed-scope paid assessment and 2-week proof-of-value.
- Do not send automated email or claim customer results without approval and evidence.

### Days 25–30: decide from data
- Target: 10 discovery conversations, 3 technical evaluations, 1 paid pilot. These are operating targets, not forecasts.
- Measure pilot conversion, deployment time, verification accuracy, gross margin, support load, and repeat usage.
- If no one pays, change the workflow/buyer/offer before adding more platform features.

## Sales playbook: first message

**Subject:** A verification gate for AI-generated [specific transformation]

Hi [Name] — I saw [specific public engineering signal] and wanted to ask about one narrow problem: how do you currently verify that an AI-proposed [code/IR/query/config] transformation preserves the required behavior before it is merged or executed?

We're building DK/Zeus, a bounded verification layer using deterministic checks for supported transformations. It is not a claim that all model output can be proven correct; the pilot would select one transformation class, define invariants, and measure accepted/rejected cases against your existing process.

Would a 25-minute technical review of one example be useful? If there's a fit, we can scope a paid two-week proof-of-value with explicit acceptance criteria.

— Sky

## Metrics that make this a company rather than a demo

**Product:** mission completion rate, verified completion rate, false acceptance rate, false rejection rate, approval rate, rollback rate, p50/p95 latency, cost per mission, tool failure rate.

**Business:** qualified conversations, paid assessments, pilot conversion, annual recurring revenue, gross margin after compute/support, time-to-value, churn, expansion, customer acquisition cost, payback period.

**Trust:** every claim linked to a test, log, source, or customer permission. Never label an action "verified" merely because an LLM said it succeeded.

## Immediate next build

Implement the C++ **Mission Contract + Evidence Ledger** in a new `zeus/` subtree without moving or overwriting DK's existing Rust, Zig, Python, or uncommitted files. The first milestone is not a grand autonomous company: it is one real mission that can be planned, approved, executed by a real adapter, tested, and emitted as a tamper-evident receipt.

**The moat to pursue:** a growing corpus of intent contracts, execution traces, verification rules, and outcome data across business workflows — paired with a runtime that can enforce them across models and tools. That is a more defensible ambition than another general-purpose agent.
