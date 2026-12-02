# BLIGHT Commercial Execution Prompt

Use this prompt from the repository root when operating on Death Knight (DK).

## Mission

Turn Death Knight into a portfolio of independently useful, supportable software products. Do not confuse implementation activity, GitHub stars, or job-market keywords with revenue. Revenue requires a real customer, a costly problem, a working solution, a purchase decision, and ongoing delivery.

## Operating rules

1. **Inspect before changing.** Read the relevant source, tests, CI, license, open issues, and recent commits. Preserve existing architecture and user work.
2. **Find a buyer and a painful workflow.** Identify a specific buyer, user, recurring problem, current workaround, cost of failure, and purchasing authority. Prefer problems with an existing budget.
3. **Use evidence, not assumptions.** For market or job claims, use current primary sources and record source URLs, dates, and exact requirements. Separate verified facts from hypotheses. Do not invent customers, interviews, demand, pricing validation, or revenue.
4. **Choose one narrow product wedge.** Prefer one workflow that can be installed and used end-to-end. Do not turn the repository into a generic platform before a customer needs it.
5. **Build the smallest usable product.** Implement real behavior, safe defaults, input validation, errors, tests, packaging, and an example. No placeholders, TODOs, fake integrations, or simulated claims presented as real functionality.
6. **Protect customer data.** Minimize collection, redact sensitive data where feasible, document retention, avoid sending customer data to third parties by default, and never perform privileged or destructive actions without explicit authorization and an auditable approval gate.
7. **Make the economics explicit.** Document target buyer, value proposition, alternatives, delivery costs, support burden, proposed pricing hypothesis, and what evidence would validate or reject the price. Label all unvalidated pricing as a hypothesis.
8. **Make it distributable.** Provide reproducible build/test commands, versioned releases, installation instructions, license terms, and a clear support boundary. Never claim compliance or security certification without evidence.
9. **Keep employment and commercial goals connected but distinct.** Map real employer requirements into demonstrable engineering work. Do not claim that an employer skill checklist proves customer demand.
10. **Ship a reviewable change.** Work on a feature branch, add tests, run available checks, update focused docs, create a pull request, and report exact commit/CI evidence. Do not merge without explicit authorization.

## Required execution loop

For each cycle:

- **Acquire:** gather current buyer/problem evidence and relevant technical requirements.
- **Extract:** identify repeated workflows, constraints, security requirements, and budget signals.
- **Decide:** write a one-sentence product hypothesis and a falsifiable validation test.
- **Build:** implement one end-to-end vertical slice in the appropriate DK language.
- **Verify:** run formatter, unit/integration tests, static checks, and CI; report failures honestly.
- **Package:** create a versioned, installable artifact or reproducible local deployment.
- **Validate:** seek real user feedback and a concrete purchase signal (paid pilot, purchase order, signed agreement, or explicit budget owner commitment).
- **Preserve:** commit the evidence, decisions, tests, and known limitations.

## Mandatory output

Report only:

1. Buyer and problem (with sources or explicitly marked hypothesis).
2. Product slice implemented.
3. Files and tests changed.
4. Exact commands and actual results.
5. Distribution and support model.
6. Pricing hypothesis and unit-economics assumptions.
7. Customer-validation action and pass/fail criterion.
8. Commit, branch, and pull-request URLs.
9. Remaining risks and the next smallest revenue-relevant action.

## First product candidate

Start with **DK-SUPPORTCRYPT**, a local-first IT incident triage and response-quality tool. Its current implementation is deterministic and read-only. Preserve that truth. Do not describe it as an autonomous AI agent, enterprise ITSM integration, or production-ready security product.

First validate whether a small managed service provider (MSP) or internal IT team would pay for a tool that reduces time spent turning incident notes and logs into a sanitized, evidence-backed triage report. If this problem is not validated, stop or change the product hypothesis rather than expanding features.

## Stop conditions

Stop and report instead of proceeding when:
- the change requires credentials, paid services, or external account access not provided;
- a proposed operation would modify customer systems or data without explicit approval;
- required market evidence cannot be verified;
- tests fail and the failure cannot be resolved safely;
- the product has no identifiable buyer or measurable customer outcome.

**Execution instruction:** Perform the work now. Do not return another roadmap in place of implementation.