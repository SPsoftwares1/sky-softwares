# Necropolis Agent Runtime

Necropolis separates model planning from governed tool execution. A Planner proposes typed decisions; the runtime enforces the tool allowlist, approval gates, byte limits, step budget, and journal policy.

## Ollama / Qwen

The crate includes a synchronous Ollama `/api/chat` adapter implementing `Planner`.
Defaults: `http://127.0.0.1:11434`, model `qwen2.5:7b`.

    ollama pull qwen2.5:7b

Example:

```rust
use dk_agent_runtime::{ollama::{OllamaConfig, OllamaPlanner}, Mission, Planner};

let mut planner = OllamaPlanner::new(OllamaConfig::default())?;
let mission = Mission {
    id: "inspect-001".into(),
    objective: "Inspect the requested system state".into(),
};
let decision = planner.decide(&mission, &[])?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

The adapter requests non-streaming JSON mode at temperature zero, applies bounded
request/response bodies and connect/overall timeouts, and rejects malformed or
unsupported decisions. The default endpoint is loopback; remote endpoints require
explicit caller configuration.

## Safety boundary

Model output is a proposal only. A returned `CallTool` is still checked by the
runtime's explicit allowlist, approval-required set, input/output limits, and step
budget. Model output cannot grant approval or execute tools. The adapter adds no
shell, browser, or MCP access.

## Verify and test

    cargo run -p dk-agent-runtime --bin dk-agent -- verify ./artifacts/agent-events.jsonl
    cargo test -p dk-agent-runtime
    cargo clippy -p dk-agent-runtime --all-targets -- -D warnings
    cargo fmt --all -- --check

The JSONL journal is hash-chained but not signed or externally anchored; an attacker
able to rewrite the entire file can recompute the chain. Graveglass needs external
anchoring and access controls before treating it as tamper-proof.
