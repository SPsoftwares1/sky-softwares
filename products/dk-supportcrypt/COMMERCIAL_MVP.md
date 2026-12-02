# DK-SUPPORTCRYPT Commercial MVP

## Product hypothesis

Small managed service providers (MSPs) and internal IT teams may pay for a local-first tool that converts raw support incident notes and logs into a consistent, privacy-conscious triage report with evidence, recommended next steps, and explicit escalation boundaries.

This is a hypothesis, not validated demand. No customer interviews, paid pilots, purchase commitments, or revenue are claimed.

## Initial buyer and user

- **Buyer hypothesis:** MSP owner/service-delivery manager or IT operations manager at a small organization.
- **User:** Tier 1/Tier 2 support technician.
- **Workflow:** Read an incoming incident, inspect supplied logs, identify likely failure signatures, redact common sensitive tokens, draft a safe next action, and escalate privileged changes.
- **Cost hypothesis:** Technician time is repeatedly spent producing consistent incident notes and checking the same basic diagnostic steps.

## Current product capability

The repository currently contains a Rust CLI with:
- deterministic local incident triage;
- local read-only log-pattern scanning and embedded knowledge lookup;
- limited email, IPv4, and phone-like token redaction;
- explicit escalation for account, access, and license changes;
- a deterministic six-criterion response evaluator.

It does **not** currently provide hosted multi-tenancy, a web UI, ticketing/identity integrations, an LLM, remote execution, billing, team accounts, enterprise policy management, or a complete DLP system.

## First commercial milestone

Package the existing local CLI as a reproducible, clearly documented pilot that a technician can install and run against sample or locally supplied incident JSON without granting it access to customer systems.

### Acceptance criteria

1. Build and test from documented commands on a clean Rust toolchain.
2. Include a realistic sanitized sample incident and expected JSON output.
3. Document input schema, output fields, supported patterns, and failure behavior.
4. Document privacy limitations and explicitly state that no data leaves the local machine.
5. Preserve the non-mutating tool boundary; privileged actions remain escalation-only.
6. Provide a license and a support/contact path before commercial distribution.
7. Record a customer-validation script and a measurable pilot success criterion.
8. Do not add telemetry, hosted storage, external API calls, or payment collection in this milestone.

## Proposed pilot validation

Conduct 5 workflow walkthroughs with MSP or internal IT technicians. Ask each participant to run the tool on a sanitized incident they are permitted to share.

Measure:
- time to produce a triage report using their current process;
- time using DK-SUPPORTCRYPT;
- percentage of reports accepted with minor/no edits;
- incorrect or unsupported recommendations;
- willingness and authority to pay for a defined pilot.

**Initial pass criterion (hypothesis):** at least 3 of 5 participants report a recurring workflow fit, at least 2 request a follow-up pilot, and no critical unsafe recommendation occurs in the test set. This is a discovery threshold, not proof of a viable business.

## Pricing hypothesis

Test a paid, time-limited pilot rather than assuming a subscription price. Candidate experiments:
- fixed-fee onboarding and pilot for one small team;
- per-technician monthly pricing only after usage and support costs are known;
- self-hosted commercial license for organizations that require local processing.

Do not publish a final price until interviews establish buyer, procurement route, deployment burden, support expectations, and measurable value.

## Unit economics to measure

- onboarding and support hours per customer;
- average active technicians;
- incidents processed per month;
- time saved per incident, validated against the customer's baseline;
- hosting and third-party costs (currently intended to be zero for local-only mode);
- refunds, churn, and renewal intent once paid pilots exist.

## Explicit non-goals

- claiming autonomous remediation;
- modifying accounts, permissions, licenses, endpoints, or network policy;
- claiming complete PII detection or regulatory compliance;
- inventing customer testimonials, market size, or revenue;
- building a multi-tenant SaaS before a buyer requires it.

## Next decision

Do not expand the feature set until the first customer walkthroughs identify a specific gap that blocks adoption.