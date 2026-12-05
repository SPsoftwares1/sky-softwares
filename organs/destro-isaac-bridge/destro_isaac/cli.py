"""CLI for exporting Destro fleet configurations to Isaac Sim manifests."""
from __future__ import annotations

import argparse
import json
from pathlib import Path

from .manifest import ManifestError, write_manifest


def main() -> int:
    parser = argparse.ArgumentParser(prog="destro-isaac")
    parser.add_argument("--output", type=Path, default=Path("build/isaac/mechbot_fleet.json"))
    parser.add_argument("--assets", type=Path, help="JSON object mapping robot class names to USD/URDF paths")
    parser.add_argument("--world-usd", help="Optional facility USD stage path")
    parser.add_argument("--ros-distro", choices=("humble", "jazzy"), default="jazzy")
    args = parser.parse_args()

    asset_map = None
    if args.assets:
        try:
            loaded = json.loads(args.assets.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            parser.error(f"cannot read asset map: {exc}")
        if not isinstance(loaded, dict) or any(
            not isinstance(key, str) or not isinstance(value, str)
            for key, value in loaded.items()
        ):
            parser.error("asset map must be a JSON object of class-name to path strings")
        asset_map = loaded

    try:
        manifest = write_manifest(args.output, asset_map, args.ros_distro, args.world_usd)
    except (ManifestError, OSError) as exc:
        parser.error(str(exc))
    print(json.dumps({
        "output": str(args.output),
        "fleet_count": manifest["fleet_count"],
        "robot_classes": manifest["robot_classes"],
        "status": manifest["simulation"]["status"],
        "missing_robot_assets": manifest["missing_robot_assets"],
    }, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
