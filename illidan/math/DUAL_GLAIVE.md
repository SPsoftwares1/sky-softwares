# Dual-Glaive Congruence Engine

This is the first executable, exact mathematical specialization of the Fel Metamorphosis State Machine and Dual-Glaive Compute Cycle described in the founding document (PDF pages 34–42).

## Mapping from the founding specification

| Founding term | Executable behavior |
|---|---|
| InversionPrep | Convert the target equation into a modular residual constraint: f(x)-y = 0 mod p^k |
| Left Glaive / Fel Destructive Compression | Expand one residue shard into its p possible next digits; reject every digit whose residual is nonzero |
| Shards | Surviving residue classes, including their parent residue and accepted digit |
| OverchargeSchedule | Enter an explicit resource-guard stage before reconstruction; configured node and candidate ceilings bound work |
| Right Glaive / Precision Expansion | Re-evaluate each surviving candidate against the original polynomial and target before accepting it |
| AscendEvaluate | Record per-precision parent count, tested digits, rejected digits, survivors, and branching |
| Metamorphose | Advance the surviving residue classes to the next p-adic precision |
| Kil'jaeden / Fel Adversary Layer | Resource exhaustion fails closed; adversarial false candidates are explicitly rejected by reconstruction |
| Black Temple | Compare exact results and evaluation counts against bounded exhaustive enumeration |

## Mathematical contract

For an integer polynomial f, target y, prime p, and precision N, the solver returns every residue x in Z/p^N Z satisfying

\[ f(x) \equiv y \pmod{p^N}. \]

At precision k, a surviving residue x_k represents a congruence class modulo p^k. The Right Glaive tests its p extensions

\[ x_{k+1}=x_k+a p^k,\qquad a\in\{0,\ldots,p-1\}, \]

against the next modulus p^(k+1). The implementation does not assume a nonzero derivative, so singular and repeated roots are not discarded by a simple-root-only Hensel shortcut.

Coefficients and targets are signed 128-bit integers. Residue representatives and moduli are unsigned 64-bit integers. Polynomial evaluation uses modular Horner evaluation with u128 intermediates. The modulus must fit in u64.

## Resource and correctness behavior

- max_nodes bounds polynomial evaluations, including rejected branches.
- max_candidates bounds the surviving frontier at every precision.
- Exceeding either limit returns an error. The API never returns a partial root list as though it were complete.
- The exhaustive solver is a bounded reference implementation for tests and ablations.
- Prime validation uses deterministic Miller–Rabin witnesses valid over the full u64 range.

## Build and test

```sh
cd illidan/rust
cargo test --all-targets
```

## Current boundary

This is exact finite-precision congruence solving, not a general-purpose symbolic AI. It is the first concrete domain in which Illidan's inversion-first, shard-compression, and reconstruction ideas can be measured. The PDF's broader learned-basis, spectral projection, and neural reconstruction operators remain separate research work and are not claimed to exist in this kernel.