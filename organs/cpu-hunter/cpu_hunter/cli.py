"""CPU Hunter command line interface."""

from __future__ import annotations

import argparse
import json

from .benchmark import benchmark_dot
from .hardware import inspect_hardware


def main() -> None:
    parser = argparse.ArgumentParser(prog="cpu-hunter")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("inspect", help="read local CPU and memory telemetry")
    bench = commands.add_parser("benchmark", help="run deterministic CPU benchmark")
    bench.add_argument("--length", type=int, default=65_536)
    bench.add_argument("--iterations", type=int, default=20)
    bench.add_argument("--repeats", type=int, default=5)
    args = parser.parse_args()

    if args.command == "inspect":
        result = inspect_hardware()
    else:
        result = benchmark_dot(args.length, args.iterations, args.repeats)
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
