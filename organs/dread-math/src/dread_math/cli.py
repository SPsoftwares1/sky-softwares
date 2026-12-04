"""JSON-lines interface for the Dread Math organ."""

from __future__ import annotations

import json
import sys

from .engine import ExpressionError, execute


def main() -> int:
    for line_number, line in enumerate(sys.stdin, start=1):
        if not line.strip():
            continue
        try:
            request = json.loads(line)
            response = execute(request)
        except (json.JSONDecodeError, ExpressionError) as exc:
            response = {
                "ok": False,
                "error": {
                    "code": "INVALID_REQUEST",
                    "message": str(exc),
                    "line": line_number,
                },
            }
        except Exception:
            # Keep implementation details out of the public protocol.
            response = {
                "ok": False,
                "error": {
                    "code": "ENGINE_FAILURE",
                    "message": "symbolic operation failed",
                    "line": line_number,
                },
            }
        print(json.dumps(response, sort_keys=True, allow_nan=False), flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
