# ΖΕΥΣ — Zeus Bolt Engine 001

Zeus is a mythologically grounded, executable agent-control architecture.
The Greek identity is the architecture's vocabulary and behavior contract.

## First reference kernel

- **Κόσμος:** deterministic mission dependency graph.
- **Φορτίο:** three Cyclops evidence stacks per target, FIFO, each expiring after five seconds.
- **Ἀστραπή:** explicit capability routing; unregistered or denied tools fail closed.
- **Κεραυνοκτύπος:** cancellation signal for active work.
- **Καταιγίδα:** bounded parallel independent work with ordered, isolated results.
- **Χρυσῆ Τομή:** 61.8% mission-critical / 38.2% supporting context allocation.
- **Δίκη:** all three Cyclops review records must pass before authorization.

## Cyclopes

- **Brontes:** architecture and correctness review.
- **Steropes:** security and tool-integrity review.
- **Arges:** performance and observability review.

These are review records and policy checks in this milestone, not three autonomous LLM agents.

## Charge mechanics

A target can hold three live charges, one from each Cyclops. Each charge expires independently after five seconds. Repeated evidence IDs do not create duplicate stacks. Full Keraunos requires three live stacks and explicit Δίκη authorization. Detonation consumes the stacks and returns a 1.45 damage scalar and 0.5-second mythic-stun parameter.

## Run tests

From the repository root:

```sh
python -m unittest discover -s zeus/tests -v
```

This milestone is intentionally model- and runtime-independent. Qwen inference, NullClaw tool adapters, durable mission storage, and live agent execution are subsequent integrations; no external capability is claimed until connected and exercised.
