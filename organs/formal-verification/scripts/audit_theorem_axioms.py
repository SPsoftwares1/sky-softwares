#!/usr/bin/env python3
"""Fail closed unless each Dread security theorem uses only reviewed axioms."""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

PROJECT = Path(__file__).resolve().parents[1]
THEOREMS = (
    "DreadFormal.execution_requires_both_gates",
    "DreadFormal.rejected_cannot_execute",
    "DreadFormal.verification_requires_both_gates",
)
ALLOWED = {"propext", "Classical.choice", "Quot.sound"}
AXIOM_LIST = re.compile(r"depends on axioms:\\s*\\[([^\\]]*)\\]")


def audit() -> int:
    result = subprocess.run(
        ["lake", "env", "lean", "DreadFormalAudit.lean"],
        cwd=PROJECT,
        check=False,
        capture_output=True,
        text=True,
    )
    output = result.stdout + result.stderr
    sys.stdout.write(output)
    if result.returncode != 0:
        print(f"Lean theorem audit command failed with exit code {result.returncode}", file=sys.stderr)
        return result.returncode or 1

    matches = AXIOM_LIST.findall(output)
    if len(matches) != len(THEOREMS):
        print(
            f"Expected {len(THEOREMS)} theorem axiom reports, found {len(matches)}",
            file=sys.stderr,
        )
        return 1

    for theorem in THEOREMS:
        if theorem not in output:
            print(f"Missing theorem audit output: {theorem}", file=sys.stderr)
            return 1

    violations: list[tuple[str, set[str]]] = []
    for theorem, raw_axioms in zip(THEOREMS, matches, strict=True):
        axioms = {name.strip().strip("`'") for name in raw_axioms.split(",") if name.strip()}
        unexpected = axioms - ALLOWED
        if unexpected:
            violations.append((theorem, unexpected))

    if violations:
        for theorem, unexpected in violations:
            print(f"{theorem} uses unapproved axioms: {', '.join(sorted(unexpected))}", file=sys.stderr)
        return 1

    print(f"Audited {len(THEOREMS)} theorem proofs; dependencies are limited to {', '.join(sorted(ALLOWED))}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(audit())
