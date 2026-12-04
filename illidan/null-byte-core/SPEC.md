# The Betrayer: Null-Byte Core

## Source concept

The Illidan source document defines a single 0x00 byte as the canonical root of a p-adic / ultrametric computation tree. It describes the root as a zero-state, zero-information, zero-dimensional seed and proposes that the tree expands through p-adic structure (source PDF, pages 175–176).

## Implemented mathematical interpretation

The implementation treats 0x00 as a distinguished origin marker and expands it using explicit prime-base digits. It does not claim that the byte contains hidden information or that information can arise without transformation rules.

For prime p, define the root at depth zero as:

- residue r = 0
- modulus m = 1
- depth k = 0

For every node (r, p^k), create p children indexed by d in {0, ..., p-1}:

`r' = r + d p^k`, `m' = p^{k+1}`.

The children enumerate every residue class modulo p^(k+1) exactly once. Repeating this process creates a finite p-adic residue tree.

The p-adic valuation `v_p(r)` is recorded for each node. The zero residue has valuation +infinity, represented by `None`. For nonzero residues, the valuation is the number of factors of p.

## Dual-Glaive interpretation

- **Left Glaive:** converts every generated node into a shard with its digit, residue, valuation and parent provenance. A nonzero digit is recorded as an anti-feature relative to the zero digit.
- **Right Glaive:** verifies shard identity and parent congruence, then reconstructs the residue shell at the requested depth.
- **Black Temple constraint:** expansion is bounded by a caller-supplied maximum node count; prime validation, checked arithmetic, allocation reservation and lineage checks reject invalid work.

## Complexity and bounds

At depth D, the total number of nodes is:

`N(D,p) = 1 + p + p^2 + ... + p^D`.

The leaf shell contains exactly `p^D` residues, representing every class modulo `p^D`. Time and memory are O(N). The implementation refuses to exceed max_nodes and rejects integer overflow before expansion.

## What this proves—and does not prove

The tests establish finite residue-shell completeness, deterministic ordering, p-adic valuation labeling, dual-Glaive round-trip integrity and rejection of corrupted provenance. They do not establish infinite computation, emergent intelligence, a new number system, or a speed advantage over established p-adic libraries.

## Research connections

- FLINT documents p-adic precision models, valuation-aware arithmetic, Hensel lifting and Newton lifting. Illidan's finite residue tree is a small explicit primitive, not a replacement for FLINT's mature arithmetic kernels.
- The Rust e-graph library egg provides equality saturation and rewrite-based optimization as a potential future reconstruction layer.
- SMT solvers such as Z3 or Rust-native OxiZ can independently validate arithmetic constraints and transition invariants.

## Next measurable experiment

Compare the generated shell against exhaustive enumeration for several primes and depths, then add polynomial constraints and Hensel lifting as a filter over the shell. Record node counts, polynomial evaluations, wall-clock time and exact root equality. Do not report operation-count reduction as a wall-clock speedup.
