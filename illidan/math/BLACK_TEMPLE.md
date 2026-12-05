# Black Temple System Raid

The founding document describes the Black Temple as interlocking computational subsystems rather than a collection of GPT personas (PDF pages 57–58). These first components are deterministic Rust modules with explicit contracts.

| Raid component | Computational role | Implementation |
|---|---|---|
| Kil'jaeden | Escalation authority; raises difficulty with trial, inversion depth, and shard complexity | `raid::EscalationPolicy`, `ThreatProfile`, typed `Directive` values |
| Gurtogg Burnheart | Dynamic resource allocation under fluctuating capacity | `raid::gurtogg_allocate`: deterministic weighted allocation with global and per-shard caps |
| Teron Gorefiend | Spectral inversion / false-positive rejection | `raid::teron_validate`: authoritative verifier overrides shard score |
| Reliquary of Souls | Multi-shard dependency and contradiction evaluation | `raid::reliquary_order`: deterministic topological ordering; rejects missing dependencies and cycles |
| Mother Shahraz | Anti-feature generation | `raid::mother_shahraz_antifeatures`: separates missing expected features from unexpected observed features |

## Kil'jaeden escalation

The implemented difficulty function follows the PDF's formula:

\[ F(t,d,l)=b(1+\gamma t)(1+\lambda d)(1+\mu l). \]

Here t is trial number, d is inversion depth, and l is shard complexity. Invalid coefficients and non-finite results are rejected. Typed directives map the four escalation stages to executable constraints: reject obvious paths, anticipate deception, track dependencies, respect resource limits, and prove mastery before completion.

## Gurtogg allocation

Fel scores feed the PDF's overcharge function: omega(s,t) = clip(alpha * ln(1 + beta*s)^gamma * eta(t), 1, Bmax), with eta(t) = 1 + delta*min(t-1,Tcap). The starter values are alpha=1, beta=2, gamma=1.25, delta=0.35, Tcap=3, Bmax=12. The resulting integer weights feed Gurtogg's allocator, which distributes the global budget proportionally, respects each shard's cap, uses deterministic largest-remainder tie-breaking, and assigns no resources to zero-score shards. It does not exceed either limit.

## Teron validation

Shard score is not evidence of correctness. Each candidate is passed through the caller's verifier. A high-scoring candidate that fails verification is rejected and retained in the rejection report with its lineage.

## Reliquary dependency resolution

Dependencies are resolved with deterministic topological ordering. Missing dependency IDs and dependency cycles are hard errors; no invalid order is returned.

## Mother Shahraz anti-features

Given expected and observed feature identifiers, the system returns two distinct sets: expected-but-missing features and observed-but-unexpected features. This preserves the direction of the contradiction instead of flattening both into one score.

## Verification

```sh
cd illidan/rust
cargo test --all-targets
```

The `run_black_temple_trial` entry point composes the components into one deterministic trial: Kil'jaeden threat profile and directives, Gurtogg budget allocation, Teron verification, Reliquary ordering, Mother Shahraz anti-features, Illidari Council path selection, optional Akama prediction, and M'uru amplification. At Judge stage, the trial fails with `MasteryGateFailed` unless the caller supplies a successful external mastery-verification result. The boolean is an integration boundary, not a cryptographic credential system.
## Additional raid components

| Raid component | Computational role | Implementation |
|---|---|---|
| Akama Core | Reconstruct partially hidden multi-step patterns | `raid::akama_predict`: bounded finite-difference extrapolation; emits a candidate only when a difference row has at least two equal observations |
| Illidari Council Array | Optimize among competing compute paths | `raid::illidari_council_optimize`: bounded 0/1 score-versus-cost optimizer with Pareto pruning |
| M'uru Core | Amplify difficulty, overcharge demand, and inversion depth across active subsystems | `raid::muru_amplify`: policy-driven, capped amplification |

Akama's sequence extrapolation is a hypothesis about the next value, not proof of the generating rule; callers must validate it against held-out constraints. The Council optimizer is an implementation choice for the PDF's multi-path branching role. M'uru's numerical defaults are engineering defaults, not values specified by the PDF; callers can supply a different policy.

## Kil'jaeden directive path

Kil'jaeden's four-stage escalation emits typed directives consumed by the trial controller:

1. Observer and Tempter: reject obvious paths and anticipate deception.
2. Hunter and Strategist: track dependencies and reconstruct from verified shards.
3. Corruptor and Escalator: anticipate deception, increase inversion depth, and respect resource limits.
4. Judge: reconstruct from verified shards, respect limits, and prove mastery before completion.

These directives are executable policy data. They are not a language model and do not generate natural-language commands.