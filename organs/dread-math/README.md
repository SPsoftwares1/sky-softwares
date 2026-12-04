# Dread Math Organ 001

The first Dread Math organ is a deterministic symbolic worker built on SymPy.
It is intentionally a separate process boundary from the Rust/Zig native
execution kernel.

## Supported operations

Requests are one JSON object per line:

- `{"operation":"simplify","expression":"sin(x)**2 + cos(x)**2"}`
- `{"operation":"differentiate","expression":"x**3","variable":"x"}`
- `{"operation":"integrate","expression":"x**2","variable":"x"}`
- `{"operation":"equivalent","left":"x+x","right":"2*x"}`

The equivalence operation reports `verified` only when SymPy simplifies the
exact difference to zero. Otherwise it reports `not_proven`; it does not
misrepresent failure to prove equivalence as proof of inequality.

## Install and run

From the repository root:

```sh
python3 -m venv .venv-dread-math
. .venv-dread-math/bin/activate
python -m pip install -e ./organs/dread-math
python -m unittest discover -s organs/dread-math/tests -v
python -m dread_math.cli
```

Example:

```sh
printf '%s\\n' '{"operation":"differentiate","expression":"x**3 + 2*x","variable":"x"}' | python -m dread_math.cli
```

## Safety and scope

The parser accepts a small arithmetic grammar and an explicit mathematical
function allowlist. It does not call `eval`, `exec`, or SymPy's string
evaluation helpers, and it rejects Python attributes, imports, indexing,
comprehensions, and arbitrary function calls.

These parser limits are not a complete sandbox. Symbolic algorithms can consume
substantial CPU or memory on adversarial expressions. Production deployment
must place the worker behind a supervisor with wall-clock, memory, request-size,
and concurrency limits. The worker has no network or filesystem tools and does
not update DreadMemory; it returns results for a separate verifier/controller
to inspect.

## Status

This is the first symbolic organ prototype. Before production exposure, DK must
wrap it in a supervisor that enforces execution deadlines, memory ceilings,
bounded concurrency, cancellation, and structured audit records. A successful
symbolic transformation is not automatically a formal proof; use Lean or a
separate proof checker for claims requiring machine-checked guarantees.
