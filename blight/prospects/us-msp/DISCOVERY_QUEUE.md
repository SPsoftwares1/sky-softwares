# Blight US MSP discovery queue

The machine-readable queue is `discovery-queue.json`. It references the 20 evidence-backed prospect records in this directory and keeps these states independent:

- **Company fit:** a public service-page signal; it is not proof of buyer pain.
- **Decision maker:** role targets versus a named person. A named person is recorded only when an official leadership source states the role.
- **Contact route:** only public channels shown by an official source are marked `VERIFIED_PUBLIC`. Missing routes remain unverified; do not guess email formats.
- **Discovery:** workflow frequency, report-preparation minutes, and baseline/assisted sample counts are empty until a buyer supplies measurements.
- **Pilot qualification:** cannot become `QUALIFIED` until discovery is complete, a workflow and baseline sample are measured, data scope is confirmed, measurement is agreed, and human review remains required.
- **Outreach authorization:** starts false. To mark it true, record both an authorization date and an HTTPS authorization source. This is an audit field, not an instruction to send a message.

Production access is prohibited by this queue. Use synthetic or explicitly sanitized cases only. Never store customer incident content, credentials, personal data, or confidential notes in this prospect queue.

## Validate and print the queue

From the repository root:

~~~sh
cargo run --manifest-path blight/engine/Cargo.toml --bin blight-discovery-queue -- blight/prospects/us-msp/discovery-queue.json
cargo test --manifest-path blight/engine/Cargo.toml --bin blight-discovery-queue
cargo clippy --manifest-path blight/engine/Cargo.toml --bin blight-discovery-queue -- -D warnings
~~~

The CLI validates the versioned JSON and prints current states. It intentionally does not send email, call prospects, scrape private data, or alter authorization.
