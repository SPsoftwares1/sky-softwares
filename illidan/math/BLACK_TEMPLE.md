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

Scores are integer weights. The allocator distributes the global budget proportionally, respects each shard's cap, uses deterministic largest-remainder tie-breaking, and assigns no resources to zero-score shards. It does not exceed either limit.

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

These are the first five deterministic raid components. Akama sequence reconstruction, Illidari Council multi-path optimization, and M'uru cross-subsystem amplification are not represented as implemented yet.