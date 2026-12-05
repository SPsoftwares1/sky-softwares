# Illidan: p-adic inversion

## First mathematical object

Let p be prime and a,b be integers. Define the p-adic valuation

\[
v_p(n)=\max\{k\in\mathbb N:p^k\mid n\},\qquad v_p(0)=+\infty,
\]

and the p-adic distance

\[
d_p(a,b)=|a-b|_p=
\begin{cases}
0,&a=b,\\
p^{-v_p(a-b)},&a\ne b.
\end{cases}
\]

For p=2, two integers are close when their binary representations agree in many low-order bits. A large numerical difference can therefore be 2-adically small.

## Inversion-first problem

Given a map F:X to Z and target y, define the defect order

\[
\delta_{p,F,y}(x)=v_p(F(x)-y).
\]

The exact solution set is S_y={x:F(x)=y}. Instead of searching only for S_y, study the defect shells

\[
A_k(F,y)=\{x\in X:\delta_{p,F,y}(x)=k\}.
\]

A point in A_k satisfies the target congruence modulo p^k, but fails it modulo p^(k+1). The shell identifies the first digit at which a candidate diverges from the target.

Reconstruction is a lifting problem. Given a residue x_k satisfying

\[
F(x_k)\equiv y\pmod{p^k},
\]

search for a in {0,...,p-1} such that

\[
x_{k+1}=x_k+a p^k,\qquad F(x_{k+1})\equiv y\pmod{p^{k+1}}.
\]

This is related to Hensel lifting. It is not a new theorem, and the code must not claim otherwise.

## The research question

Does inversion-first traversal of p-adic defect shells reduce search cost or expose structure that ordinary forward enumeration misses on selected polynomial congruence and decoding problems?

Compare:
1. forward enumeration;
2. defect-shell enumeration;
3. shell enumeration followed by congruence lifting.

Record solution count, nodes visited, maximum depth, and runtime. A method is not better merely because its narrative is interesting.

## Null-byte interpretation

0x00 is the canonical zero residue and initial test vector. It is not a source of free information or computation. The meaningful structure comes from the modulus tower

\[
\mathbb Z/p\mathbb Z\leftarrow\mathbb Z/p^2\mathbb Z
\leftarrow\mathbb Z/p^3\mathbb Z\leftarrow\cdots
\]

and from the maps and constraints defined over it.

## Scope

The first kernel implements finite-width valuations and distances. It does not claim to implement an infinite p-adic field, a new branch of mathematics, or a superintelligence. Those claims require definitions and proofs beyond this prototype.

## Defect spectrum and local zeta approximation

For a polynomial f and precision N, count residues by their first failed congruence digit:

\[
c_k=\#\{x\in\mathbb Z/p^N\mathbb Z:
\min(v_p(f(x)),N)=k\},\quad 0\le k\le N.
\]

The finite defect-spectrum polynomial is

\[
Z_{f,p,N}(T)=p^{-N}\sum_{x=0}^{p^N-1}
T^{\min(v_p(f(x)),N)}
=\sum_{k=0}^{N}\frac{c_k}{p^N}T^k.
\]

The coefficients form a probability distribution over defect depth. As precision grows, these finite sums approximate the p-adic integral

\[
Z_{f,p}(T)=\int_{\mathbb Z_p}T^{v_p(f(x))}\,d\mu(x),
\]

which is a form of the Igusa local zeta function (with T=p^{-s}). This is established mathematics, not a new invention by Illidan.

The Illidan research question is computational: can defect-shell traversal and residue lifting calculate these distributions more efficiently than direct enumeration, especially near singular roots where naive assumptions about uniform lifting fail?
