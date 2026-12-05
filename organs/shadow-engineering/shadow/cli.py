"""SHADOW command line interface."""

from __future__ import annotations

import argparse
import json
from pathlib import Path

from .evidence import connect, list_evidence, record, verify_record
from .ontology import validate_graph
from .planner import plan_mission
from .roles import ROLES
from .verify import verify_mission_plan


def main() -> None:
    parser = argparse.ArgumentParser(prog="dk-shadow")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("roles")
    plan = commands.add_parser("plan")
    plan.add_argument("mission_json")
    init = commands.add_parser("init-ledger")
    init.add_argument("database", nargs="?", default="shadow_evidence.db")
    evidence = commands.add_parser("evidence")
    evidence.add_argument("--database", default="shadow_evidence.db")
    evidence.add_argument("--mission")
    add = commands.add_parser("record")
    add.add_argument("mission")
    add.add_argument("capability")
    add.add_argument("artifact")
    add.add_argument("--database", default="shadow_evidence.db")
    add.add_argument("--verification", choices=("pending", "passed", "failed"), default="pending")
    check = commands.add_parser("verify-evidence")
    check.add_argument("evidence_id", type=int)
    check.add_argument("--database", default="shadow_evidence.db")
    commands.add_parser("check-ontology")
    args = parser.parse_args()

    if args.command == "roles":
        print(json.dumps([{"id": role.id, "name": role.name, "capabilities": role.capabilities} for role in ROLES], indent=2))
    elif args.command == "plan":
        mission = json.loads(Path(args.mission_json).read_text(encoding="utf-8"))
        result = plan_mission(mission)
        result["verification"] = verify_mission_plan(result)
        print(json.dumps(result, indent=2))
        if not result["verification"]["passed"]:
            raise SystemExit(1)
    elif args.command == "init-ledger":
        db = connect(args.database)
        db.close()
        print(f"Initialized evidence ledger: {args.database}")
    elif args.command == "evidence":
        db = connect(args.database)
        try:
            print(json.dumps(list_evidence(db, args.mission), indent=2))
        finally:
            db.close()
    elif args.command == "record":
        db = connect(args.database)
        try:
            digest = record(db, args.mission, args.capability, args.artifact, args.verification)
        finally:
            db.close()
        print(json.dumps({"sha256": digest, "verification": args.verification}, indent=2))
    elif args.command == "verify-evidence":
        db = connect(args.database)
        try:
            passed = verify_record(db, args.evidence_id)
        finally:
            db.close()
        print(json.dumps({"evidence_id": args.evidence_id, "passed": passed}, indent=2))
        if not passed:
            raise SystemExit(1)
    elif args.command == "check-ontology":
        print("SHADOW capability graph:", "VALID" if validate_graph() else "INVALID")


if __name__ == "__main__":
    main()
