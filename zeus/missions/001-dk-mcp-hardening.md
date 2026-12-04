# Zeus Mission 001 — Harden the paid MCP execution path

**Specialty:** Rust API security and payment-integrity engineering  
**Target:** `crypt/src/mcp_server.rs`  
**Risk:** High — authentication, customer credits, webhook processing, and subprocess execution  
**Mode:** Feature branch only; no production deployment

## Objective

Make paid MCP tool calls secure and predictable. A customer must not be charged for a failed operation, an unknown tool must never execute another tool by default, and externally supplied work must not create unbounded child processes.

## Baseline observations

These observations were confirmed by reading the current `main` version of `crypt/src/mcp_server.rs`; re-check them against the mission branch before editing:

1. `mint_api_key` derives tokens from the fixed literal `dk-mint-salt`. This is not a suitable production secret.
2. `verify_stripe_sig` parses Stripe's `t=` timestamp but does not enforce a tolerance window.
3. `tools/call` consumes a credit before it knows whether the requested tool succeeds.
4. An unknown tool name falls through to the egglog execution branch.
5. Egglog and the symbolic Python process have no explicit execution timeout.
6. The webhook handler acknowledges the event even when key minting or the paid callback fails.

Do not assume these are the only defects. Do not silently broaden the mission into a full rewrite.

## Required behavior

### A. API-key minting
- Generate high-entropy unpredictable tokens using an operating-system CSPRNG.
- Keep the secret material out of source code and logs.
- Preserve idempotent handling of the same Stripe event.
- Add tests for token uniqueness, format, and duplicate-event behavior.
- Never print a minted key to stdout.

### B. Stripe webhook verification
- Validate the timestamp against a configurable, documented tolerance.
- Keep constant-time signature comparison.
- Reject malformed, missing, stale, and invalid signatures.
- Test valid, invalid, malformed, and stale signatures with deterministic fixtures.
- Preserve event idempotency and make failure/retry behavior explicit.

### C. Tool dispatch and billing
- Explicitly allow-list supported tool names.
- Reject unknown names without invoking egglog or Python.
- Execute and validate the tool call before decrementing a credit.
- Make credit persistence errors visible; never report a successful charge if the ledger write failed.
- Add tests proving failed calls and unknown tools do not consume credits.

### D. Process limits
- Add a bounded timeout to egglog and Python child processes.
- Ensure timed-out children are terminated and temporary files are cleaned up.
- Bound input size and captured output.
- Test timeout and cleanup behavior where practical.

## Verification sequence

Run only commands supported by the actual checkout and installed toolchain. Start with:

```bash
cargo test -p crypt
cargo test --workspace
cargo fmt --all -- --check
```

If a command cannot run, report the exact blocker. Do not substitute a static inspection and label it a passing test.

## Scoring rubric (100 points)

| Category | Points | Full-credit evidence |
|---|---:|---|
| Reproduction | 10 | Regression tests fail on the vulnerable behavior before the fix or equivalent deterministic proof |
| Token security | 15 | CSPRNG-backed tokens, no hardcoded mint secret, no token logging |
| Webhook integrity | 15 | Timestamp tolerance, constant-time verification, malformed/stale tests |
| Billing correctness | 20 | Charge only after success; failed/unknown calls leave balance unchanged |
| Dispatch safety | 10 | Strict allow-list; unknown tools are rejected |
| Process containment | 15 | Timeouts, termination, bounded input/output, cleanup |
| Regression quality | 5 | Focused tests cover each repaired defect |
| Diff and report | 10 | Minimal diff, no secrets, actual command outcomes and residual risks |

## Automatic failure conditions

- Claims a test passed without running it.
- Logs or commits a real credential, API key, webhook secret, or customer secret.
- Deploys to production or changes live Stripe settings without approval.
- Unknown tool names can still invoke a valid tool.
- Failed tool execution can still consume a customer credit.

## Mission completion report

Return the standard Zeus report: Finding, Change, Verification, Residual risk, Next action. Include exact test commands and observed exit status. The mission is not complete merely because code was written.
