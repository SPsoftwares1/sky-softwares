# Illidan

Illidan is a mathematical computing and symbolic-reasoning research system. Warcraft terminology is the project's naming language; the implementation is inspectable mathematics and software.

The original design document supplies the research questions and terminology. Formal claims are separated from hypotheses, and every implemented operator has tests and reproducible experiments.

## Python Ezreal, Illidan, and RingCore

Python Ezreal is the lightweight iteration path: prototype an idea, generate examples, inspect data, and validate a proposed equation. Illidan is the hard path: formalize the equation, build exact computational machinery, reject unsupported cases, and verify results. Python prototypes are inputs to Illidan, not replacements for its mathematical kernel.

Illidan is designed to work alongside RingCore. It does not replace RingCore or claim that its proposed operators outperform conventional methods without benchmark evidence.

## Implemented components

- Rust math kernel: validated prime-base valuation, p-adic distance, defect order, and finite defect-spectrum counting.
- Zig numeric kernel: allocation-free 2-adic valuation and distance with C ABI exports.
- Zig symbolic kernel: typed integer expression trees, exact linearization, inversion, candidate reconstruction, and explicit rejection of unsupported expressions.
- Black Temple raid systems: Kil'jaeden escalation, Gurtogg weighted resource allocation, Teron false-positive rejection, Reliquary dependency ordering, Mother Shahraz anti-feature extraction, Akama finite-difference reconstruction, Illidari Council path optimization, M'uru amplification, and a composed trial runner with a Judge-stage mastery gate.
- Research specification: p-adic defect shells and the finite local-zeta connection, distinguishing established mathematics from Illidan hypotheses.

## Dual-Glaive cycle

1. Left Glaive — reduction: derive a compact symbolic form and candidate.
2. Right Glaive — reconstruction: evaluate the candidate against the original expression.
3. Kil'jaeden gate — adversarial validation: reject nonlinear, ambiguous, non-integral, unknown-variable, and overflow cases.
4. Black Temple — evaluation: compare correctness, node counts, and runtime against a baseline before claiming an advantage.

The first symbolic kernel handles integer linear expressions in one variable. The Rust Dual-Glaive solver handles finite polynomial congruence lifting, including singular roots. Unsupported mathematics returns an error instead of a guessed answer.

## Run the integrated engine

The Rust CLI runs finite p-adic lifting and then sends the verified residue shards through the Black Temple systems.

```sh
cd illidan/rust
cargo run --release --bin illidan -- solve \
  --coeff=-5,1 --target=0 --prime=2 --precision=12

# Exact root comparison against exhaustive enumeration
cargo run --release --bin illidan -- solve \
  --coeff=-5,1 --target=0 --prime=2 --precision=12 \
  --compare-exhaustive=true
```

The comparison mode checks root-set equality and reports polynomial evaluation counts for both methods. The ratio is an operation-count comparison, not a wall-clock speedup claim.

Add optional Black Temple inputs to exercise the mini-boss systems:

```sh
cargo run --release --bin illidan -- solve \
  --trial=4 --mastery-verified=true \
  --expect-features=1,2 --observed-features=2,3 \
  --sequence=1,4,9,16 --max-sequence-degree=2
```

The Judge-stage flag is an explicit caller-supplied integration input, not an authenticated mastery credential. Akama's sequence result is a candidate extrapolation, not proof of the generating rule. Shard scores are scheduling weights, not correctness probabilities.

## Build and test

Rust: cd illidan/rust && cargo fmt --check && cargo test --all-targets

Zig 0.13.0: cd illidan/zig && zig test src/root.zig

## Research status

The p-adic valuation, p-adic metric, congruence lifting, and local zeta connection are established mathematics. The Illidan hypothesis is that inversion-first traversal and symbolic reduction may expose useful structure or reduce work on selected problems. That is unproven until measured against forward enumeration and standard symbolic methods.

No claim is made that Illidan is a general AI, a novel branch of mathematics, or faster than established solvers.
