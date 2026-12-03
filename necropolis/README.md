# Necropolis

Necropolis is the Rust control plane for Death Knight's local-first AI runtime. It detects a local Ollama server first, then an OpenAI-compatible local inference server (including llama.cpp server deployments). Plaguegate adds an opt-in DeepSeek cloud provider after local discovery. Hosted inference is never used unless explicitly enabled.

## Build and test

```bash
cargo fmt --manifest-path necropolis/Cargo.toml -- --check
cargo test --manifest-path necropolis/Cargo.toml
cargo clippy --manifest-path necropolis/Cargo.toml --all-targets -- -D warnings
cargo run --manifest-path necropolis/Cargo.toml -- status
```

## Commands

```bash
cargo run --manifest-path necropolis/Cargo.toml -- status
cargo run --manifest-path necropolis/Cargo.toml -- models
cargo run --manifest-path necropolis/Cargo.toml -- chat <model> "prompt"
cargo run --manifest-path necropolis/Cargo.toml -- task add "Implement a parser"
cargo run --manifest-path necropolis/Cargo.toml -- task list
cargo run --manifest-path necropolis/Cargo.toml -- omen rank candidates.json
```

## Inference discovery

1. Ollama: `DK_OLLAMA_URL`, default `http://127.0.0.1:11434`.
2. OpenAI-compatible server: `DK_OPENAI_BASE_URL`, default `http://127.0.0.1:8080/v1`.
3. Optional bearer token: `DK_OPENAI_API_KEY`.

Ollama is checked first. The compatible endpoint is checked second. Both are local by default. Set an explicit endpoint to use a LAN-hosted inference server. No model is downloaded automatically.


### Plaguegate: explicit DeepSeek federation

DeepSeek is considered only after local inference discovery fails, and only when both environment variables are set:

```bash
export DK_PROVIDER=deepseek
export DK_ALLOW_REMOTE=1
export DK_DEEPSEEK_API_KEY='your-deepseek-api-key'
cargo run --manifest-path necropolis/Cargo.toml -- models
cargo run --manifest-path necropolis/Cargo.toml -- chat deepseek-flash "Explain this Rust compiler error"
```

Plaguegate uses DeepSeek's OpenAI-compatible API at `https://api.deepseek.com`; `deepseek-flash` is the current Flash model identifier. Set `DK_PROVIDER=deepseek` to select DeepSeek even when a local server is running. Without that override, local providers retain priority. The API key alone does not enable remote access: `DK_ALLOW_REMOTE=1` is also required. Local Ollama and compatible servers always take priority. The status command identifies the active data boundary, and Echo Protocol records whether inference was local or remote without recording prompt/response text. DeepSeek requests transmit prompt content to DeepSeek; do not send secrets or proprietary source unless authorized. The gateway does not silently retry a failed local request against the cloud.

## Hardware detection

The status command reports AMD compute device node presence, NVIDIA driver presence, or AMD DRM vendor detection. This is hardware discovery only; it does not claim that ROCm, CUDA, Vulkan, or a particular model is operational. Actual inference-server availability is checked independently.

## Safety boundary

The initial control plane only performs inference requests and writes its own task ledger under `.dk/tasks.json` (or `DK_HOME`). It does not execute model-generated shell commands, modify repositories, or push commits. Those capabilities require separate, explicit capability grants and an isolated execution worker.


## Graveglass and Echo Protocol

Graveglass is an append-only JSONL event ledger. Each event commits to its sequence, timestamp, kind, payload, and predecessor hash using SHA-256. Appending verifies the existing chain first; modified, reordered, malformed, or truncated records fail verification. This is tamper-evident, not an authenticated signature or protection against an attacker who can rewrite the entire ledger.

Echo Protocol records inference provenance (backend, model, SHA-256 of prompt, SHA-256 of response) without storing prompt or response text. Task creation is also recorded. The ledger lives at `.dk/graveglass.jsonl` or `$DK_HOME/graveglass.jsonl`.

```bash
dk ledger verify
dk ledger tail 20
dk ledger record build.completed '{"commit":"abc123"}'
```

## Omen Engine — C++20 candidate evaluation

Omen uses a bounded C++20 worker pool through a Rust/C ABI boundary to rank candidate measurements. Compilation and test success are correctness gates; passing candidates rank by lower latency, then lower cost. The result and its metrics are recorded in Graveglass. Omen currently ranks supplied measurements; it does not yet execute generated source or independently attest that a supplied test result is genuine.

See [the Omen Engine guide](omen/README.md) for the input schema and CMake test commands.
