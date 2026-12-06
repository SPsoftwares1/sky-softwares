# Recording a DK-SUPPORTCRYPT prospect in Blight

Blight separates commercial opportunities from employment records. Use the commercial variant for MSP prospects, discovery calls, pilot proposals, and customer revenue.

## Record shape

Create a JSON file for each prospect using the schema below. Replace every value with evidence actually observed; do not create a record from a guessed company or unverified claim.

~~~json
{
  "source_url": "https://verified-company-domain.example/services",
  "verified_on": "2026-12-05",
  "evidence": [
    {
      "source_url": "https://verified-company-domain.example/services",
      "observed_on": "2026-12-05",
      "claim": "The organization publicly describes managed IT support services.",
      "level": "PRIMARY"
    }
  ],
  "kind": {
    "type": "COMMERCIAL",
    "details": {
      "buyer": "MSP owner or service-delivery manager",
      "problem": "Incident handoff report preparation; unvalidated until discovery",
      "proposed_solution": "Assisted DK-SUPPORTCRYPT workflow pilot",
      "commercial_stage": "PROSPECT",
      "pricing_hypothesis": "Unvalidated fixed-fee assisted pilot; confirm scope and budget with buyer",
      "measured_revenue_cents": 0
    }
  }
}
~~~

The .example hostname above is a schema illustration only and will fail evidence validation. Replace it with the verified organization's real HTTPS source before running the command.

## Commands

~~~sh
cargo run --manifest-path blight/engine/Cargo.toml -- add prospect.json
cargo run --manifest-path blight/engine/Cargo.toml -- list
~~~

Advance the acquisition evidence stage only when the corresponding work is complete:

~~~sh
cargo run --manifest-path blight/engine/Cargo.toml -- advance <opportunity-id> EXTRACT
~~~

The commercial lifecycle (PROSPECT, DISCOVERY, PILOT_PROPOSED, PILOT_PAID, CUSTOMER, REVENUE_RECOGNIZED, CLOSED_LOST) is distinct from Blight's acquisition stage. Record actual paid revenue only after payment is reconciled. Never record a proposal or forecast as revenue.
