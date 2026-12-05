# Blight Ledger Engine

Rust implementation of Blight's **Acquire → Extract → Transform → Preserve → Expand** operating loop.

## Build and test

```sh
cd blight/engine
cargo fmt --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
```

## CLI

```sh
cargo run -- add opportunity.json
cargo run -- list
cargo run -- advance <opportunity-id> EXTRACT
```

The default append-only ledger is `.blight/opportunities.jsonl`. Supply an optional ledger path to any command to use another file.

## Record types

Employment and commercial opportunities are separate tagged variants. Employment records retain remote scope, compensation, experience requirements, employment type, and application status. Commercial records retain buyer/problem/solution, a commercial stage, a pricing hypothesis, and explicitly measured revenue in cents.

Every record requires HTTPS source evidence and ISO date fields. IDs are stable SHA-256 hashes of normalized source URLs. Duplicate source URLs are rejected. Stage advancement is strictly ordered; each advancement appends a new snapshot, preserving history. A process lock prevents concurrent writers from silently interleaving ledger updates.

This engine does not scrape websites, submit job applications, contact prospects, infer revenue, or execute customer-system changes. Those actions require separate integrations and authorization.
