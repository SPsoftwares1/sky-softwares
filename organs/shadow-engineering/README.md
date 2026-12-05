# SHADOW Engineering

SHADOW converts an engineering mission and selected role tracks into a prerequisite-ordered work-package plan, then records artifact evidence in SQLite.

## Commands

```sh
PYTHONPATH=organs/shadow-engineering python -m shadow.cli roles
PYTHONPATH=organs/shadow-engineering python -m shadow.cli check-ontology
PYTHONPATH=organs/shadow-engineering python -m shadow.cli plan organs/shadow-engineering/examples/mission.json
PYTHONPATH=organs/shadow-engineering python -m shadow.cli init-ledger shadow_evidence.db
PYTHONPATH=organs/shadow-engineering python -m shadow.cli record mission-001 capability-name ./artifact.bin
PYTHONPATH=organs/shadow-engineering python -m shadow.cli evidence --mission mission-001
PYTHONPATH=organs/shadow-engineering python -m shadow.cli verify-evidence 1
```

## Evidence semantics

A recorded artifact receives a SHA-256 digest and one of three states: `pending`, `passed`, or `failed`. `verify-evidence` recomputes the digest and marks modified or missing artifacts failed. A caller must run the relevant acceptance check before recording `passed`; a status label alone is not proof.

Role names and capability dependencies are derived from the supplied SHADOW asset archive. This is an independent implementation, not Palantir software.
