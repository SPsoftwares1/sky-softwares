# DK-SUPPORTCRYPT demonstration and pilot measurement

## Prerequisites

- Rust stable toolchain.
- Repository checkout.
- No customer credentials, production logs, or external system access.

## 1. Run the synthetic incident

From the repository root:

~~~sh
cargo run --manifest-path crypt/Cargo.toml --bin dk-support -- agent-solve crypt/examples/incident-vpn.json
~~~

The fixture uses a reserved example email domain and a private IPv4 address. Show that the output redacts those tokens and proposes a read-only diagnostic. Explain that the current detector is limited and is not a DLP system.

## 2. Run the response evaluator

~~~sh
cargo run --manifest-path crypt/Cargo.toml --bin dk-support -- evaluate crypt/examples/response-review.json
~~~

Explain that this is a deterministic first-pass rubric. A score is not proof of correctness and a human reviewer remains responsible for the response.

## 3. Measure the workflow

For each of up to 10 comparable examples, record:

- case identifier (non-sensitive synthetic identifier);
- baseline minutes to prepare the current report;
- assisted minutes to prepare and review the DK report;
- whether the report was accepted without rewrite;
- factual or unsupported findings;
- unsafe recommendation severity;
- privacy tokens missed by the limited detector;
- technician and reviewer comments.

Use the same start/stop definition for baseline and assisted measurements. Report median and range, not only the best case. Do not report a time-saving claim when the sample is too small or cases are not comparable.

## 4. Calculate a customer-specific scenario

~~~sh
cargo run --manifest-path crypt/Cargo.toml --bin dk-supportcrypt-roi -- \
  --technicians 4 \
  --incidents-per-technician-week 10 \
  --minutes-saved-per-incident 6 \
  --loaded-hourly-cost-usd 45 \
  --monthly-service-fee-usd 299
~~~

Replace all sample values with customer-approved measurements. The result is modeled gross and net monthly value, not a guarantee or an observed financial result.

## 5. Generate the pilot report

Store one row per comparable test case in the versioned schema demonstrated by crypt/examples/pilot-measurements.synthetic.json. Use non-sensitive case IDs only.

~~~sh
cargo run --manifest-path crypt/Cargo.toml --bin dk-supportcrypt-pilot-report -- crypt/examples/pilot-measurements.synthetic.json
~~~

The report computes medians and acceptance/safety/privacy counts. It does not make the commercial decision; human review remains mandatory. The sample fixture is synthetic, not customer evidence.

## 6. Close the pilot

## 6. Close the pilot

Deliver the measured results, known limitations, failed cases, and a go/no-go recommendation. Ask who owns the budget and what exact procurement action would be required for a paid implementation. Record the result in the commercial Blight ledger.

## Never do during this demo

- Connect to a customer network or production ticketing system.
- Ask for passwords, tokens, unredacted logs, or personal data.
- Run a proposed remediation.
- Present a heuristic confidence or rubric score as factual confidence.
- Claim a security certification, complete redaction, autonomous resolution, or measured savings without evidence.
