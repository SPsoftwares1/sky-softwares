# DK-SUPPORTCRYPT

DK-SUPPORTCRYPT is a local-first incident triage and response-quality tool for IT service teams. The current implementation is deterministic, read-only, and human-reviewed.

It is not an autonomous remediation agent, a ticketing-system integration, a complete data-loss-prevention system, or a certified security product.

## Product wedge

**Buyer hypothesis:** owners and service-delivery managers at small managed service providers (MSPs), with internal IT service-desk managers as a secondary segment.

**Workflow hypothesis:** technicians repeatedly turn incident notes and logs into a sanitized triage summary, evidence-backed findings, and a safe next step. DK-SUPPORTCRYPT may reduce the time and inconsistency involved in preparing that report.

The buyer, frequency, time savings, willingness to pay, and price are unvalidated. The first objective is customer discovery and a measured pilot, not adding more agent capabilities.

## Run the product

From the repository root:

~~~sh
cargo run --manifest-path crypt/Cargo.toml --bin dk-support -- agent-solve crypt/examples/incident-vpn.json
cargo run --manifest-path crypt/Cargo.toml --bin dk-support -- evaluate crypt/examples/response-review.json
cargo test --manifest-path crypt/Cargo.toml
~~~

The example incident is synthetic. Use synthetic or explicitly sanitized input during demonstrations.

## Pilot economics

The ROI estimator only models values supplied by the prospective customer and measured during a pilot. It does not claim that the product has already produced savings.

~~~sh
cargo run --manifest-path crypt/Cargo.toml --bin dk-supportcrypt-roi -- \
  --technicians 4 \
  --incidents-per-technician-week 10 \
  --minutes-saved-per-incident 6 \
  --loaded-hourly-cost-usd 45 \
  --monthly-service-fee-usd 299
~~~

Replace every example value with measured customer inputs before presenting an estimate.

Generate a pilot results report from a versioned JSON measurement set:

~~~sh
cargo run --manifest-path crypt/Cargo.toml --bin dk-supportcrypt-pilot-report -- crypt/examples/pilot-measurements.synthetic.json
~~~

The report calculates medians, report acceptance, unsupported findings, unsafe recommendations, and privacy misses. It always marks human review as required. The included fixture is synthetic and is not a customer result.

## Commercial assets

- [Pilot offer and boundaries](PILOT_OFFER.md)
- [Discovery and qualification script](CUSTOMER_DISCOVERY.md)
- [Founder-led outreach templates](OUTREACH.md)
- [Demonstration and measurement runbook](DEMO_RUNBOOK.md)
- [Blight prospect-record instructions](BLIGHT_PROSPECT_RECORD.md)

## Data handling

Do not send customer production logs, credentials, access tokens, personal data, or confidential records to the current demo. The redactor detects only a limited set of email-like strings, IPv4 addresses, and phone-like tokens. It is not a DLP control. A real customer pilot requires explicit written authorization, a data-handling agreement appropriate to the customer, a defined retention/deletion procedure, and a secure execution environment before sensitive data is accepted.
