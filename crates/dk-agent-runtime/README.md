# Necropolis Agent Runtime

Necropolis is the governed execution core for Death Knight agents. It separates model planning from tool execution:

- A Planner proposes one typed decision at a time.
- The runtime checks the tool allowlist, input/output byte limits, and approval gates.
- Registered Tool implementations execute capabilities; planners never receive host access.
- A JSONL journal records decisions and tool outcomes in a SHA-256 hash chain.
- Journal loading verifies sequence, previous-hash linkage, and every event hash before use.

## Current contract

The crate is synchronous and provider-neutral. It does not embed an LLM client,
spawn shell commands, browse the network, or autonomously grant approvals.
A provider adapter should implement Planner; integrations should register narrow
Tool implementations with explicit schemas and policy names.

Approval is fail-closed: tools listed in approval_required_tools cannot execute
unless their exact tool name is present in the caller-supplied approved set.
The runtime returns ApprovalRequired without calling the tool.

## Verify a journal

    cargo run -p dk-agent-runtime --bin dk-agent -- verify ./artifacts/agent-events.jsonl

## Test

    cargo test -p dk-agent-runtime
    cargo clippy -p dk-agent-runtime --all-targets -- -D warnings
    cargo fmt --all -- --check

The journal detects modification, deletion, insertion, and reordering relative to
the retained chain. It is not a signed or remotely anchored ledger: an attacker
who can rewrite the entire file can recompute the chain. Graveglass integration
must add external anchoring and access controls before treating it as tamper-proof.
