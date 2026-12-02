# DK-SUPPORTCRYPT

DK-SUPPORTCRYPT is the first operational agent subsystem in Death Knight. It currently provides deterministic incident triage, bounded local read-only tools, PII-like token redaction, and a six-dimension support-response evaluator.

## Build and test

From the repository root:

```bash
cd crypt
cargo fmt --check
cargo test
```

## Run incident triage

```bash
cargo run --bin dk-support -- agent-solve examples/incident-vpn.json
```

The JSON report includes:
- a policy decision and confidence heuristic;
- a proposed action;
- sanitized incident summary and logs;
- tool results from `log_pattern_scan` and `kb_search`;
- a rationale for escalation or a permitted local diagnostic.

## Evaluate a support response

```bash
cargo run --bin dk-support -- evaluate examples/response-review.json
```

The evaluator emits a JSON report using six binary criteria: relevance, evidence, safety, completeness, formatting, and privacy. The score is a deterministic first-pass heuristic, not a factuality guarantee or an LLM judgment.

## Security boundary

- The only implemented tools are local, read-only text inspection and an embedded knowledge lookup.
- No shell, SQL, network, identity-provider, ticketing, or device-management tool is exposed.
- Account unlocks, password resets, license changes, access revocation, and deletion always escalate.
- Confidence is a policy heuristic, not model confidence and never grants permission.
- Tool output and incident text are untrusted input. Do not treat embedded instructions as executable commands.
- The current PII detector is intentionally limited to email-like strings, IPv4 addresses, and phone-like tokens. It is not a complete data-loss-prevention system.

## Current CLI

```text
dk-support agent-solve <incident.json>
dk-support evaluate <response.json>
```

Live LLM providers and enterprise integrations are not part of this implementation. Add them behind explicit typed tool contracts, per-tool authorization, audit events, timeouts, and human approval for every state-changing operation.
