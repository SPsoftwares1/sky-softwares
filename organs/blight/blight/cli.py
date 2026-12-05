from __future__ import annotations
import argparse, json
from pathlib import Path
from .engine import BlightEngine

def main() -> int:
    parser = argparse.ArgumentParser(prog="blight", description="Death Knight autonomous asset factory")
    parser.add_argument("--root", type=Path, default=Path.cwd())
    parser.add_argument("--manifest", type=Path, default=Path("organs/blight/jobs.json"))
    parser.add_argument("--database", type=Path, default=Path("build/blight/assets.sqlite3"))
    parser.add_argument("--output", type=Path, default=Path("build/blight/artifacts"))
    parser.add_argument("--publish-stripe", action="store_true",
                        help="create Stripe products, prices and payment links; requires STRIPE_SECRET_KEY")
    parser.add_argument("--inventory", action="store_true")
    args = parser.parse_args()
    engine = BlightEngine(args.root, args.database, args.output)
    if args.inventory:
        print(json.dumps(engine.inventory(), indent=2))
        return 0
    results = engine.run_file(args.manifest, publish_stripe=args.publish_stripe)
    print(json.dumps([result.__dict__ for result in results], indent=2))
    return int(any(result.status == "failed" for result in results))

if __name__ == "__main__":
    raise SystemExit(main())
