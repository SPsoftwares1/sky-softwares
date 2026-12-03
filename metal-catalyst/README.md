# Death Knight Metal Catalyst Engine

A measured optimization-strategy selector inspired by heterogeneous metal catalysis.

The engine does not multiply arbitrary power values or claim unmeasured speedups. It compares a candidate transformation against a baseline using supplied observations, requires correctness verification, rejects regressions and low-selectivity candidates, accounts for setup cost, and selects the candidate with the highest positive net savings.

## Run

    cargo test --manifest-path metal-catalyst/Cargo.toml

## Measurement model

- **Activation barrier analogue:** one-time strategy setup cost.
- **Active site analogue:** a specialized transformation strategy.
- **Selectivity:** accepted outputs / total attempts.
- **Turnover frequency analogue:** accepted outputs per elapsed second.
- **Catalyst lifetime/deactivation analogue:** sustained measurements and regression tracking across repeated trials.
- **Poisoning analogue:** correctness failures, regressions, or selectivity below policy.
- **Regeneration analogue:** rebuild/reconfigure a strategy and submit a new independently verified trial.

The software analogy is intentionally limited. Chemistry does not imply that a particular metal is inherently suited to a particular programming language or workload.

## Safety properties

- No infinite daemon loop.
- No background thread or hidden work.
- No synthetic multipliers or random metrics.
- No strategy is selected without verified correctness.
- Invalid trial evidence fails selection closed.
- No candidate is selected unless measured savings exceed setup and execution costs.
- This crate does not execute code, call external tools, or modify repositories.
