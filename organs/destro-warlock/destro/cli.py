"""Command-line interface for Destro Warlock."""
from __future__ import annotations

import argparse
import json
from dataclasses import asdict
from pathlib import Path

from .engine import enumerate_candidates, fleet_blueprint, pareto_frontier, rank_candidates


def main() -> int:
    parser = argparse.ArgumentParser(prog="destro", description="Brute-force MechBot fleet design screening")
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("fleet", help="print the heterogeneous Neptune Robyte fleet blueprint")
    search = sub.add_parser("search", help="enumerate design grids and rank Pareto candidates")
    search.add_argument("--limit", type=int, default=5)
    search.add_argument("--output", type=Path)
    args = parser.parse_args()

    if args.command == "fleet":
        payload = fleet_blueprint()
    else:
        candidates = enumerate_candidates()
        frontier = pareto_frontier(candidates)
        payload = {
            "status": "SCREENING_ONLY_NOT_CAD_OR_FEA",
            "enumerated_feasible_candidates": len(candidates),
            "pareto_candidates": len(frontier),
            "top_candidates": [asdict(item) for item in rank_candidates(frontier, args.limit)],
        }
    rendered = json.dumps(payload, indent=2, sort_keys=True) + "\n"
    if getattr(args, "output", None):
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(rendered, encoding="utf-8")
    else:
        print(rendered, end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
