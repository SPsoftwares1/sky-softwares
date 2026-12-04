#!/usr/bin/env python3
"""Heuristic security audit for the DK paid MCP execution path.

This is a guardrail, not a Rust parser or proof of security. It emits stable
finding IDs and source line numbers so an agent can turn findings into tests.
"""
from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True)
class Finding:
    rule: str
    severity: str
    line: int
    message: str


def _line_of(source: str, offset: int) -> int:
    return source.count("\n", 0, offset) + 1


def _section(source: str, start: str, end: str) -> str:
    left = source.find(start)
    if left < 0:
        return ""
    right = source.find(end, left + len(start))
    return source[left:] if right < 0 else source[left:right]


def audit(source: str) -> list[Finding]:
    findings: list[Finding] = []

    def add(rule: str, severity: str, needle: str, message: str) -> None:
        pos = source.find(needle)
        findings.append(Finding(rule, severity, _line_of(source, max(pos, 0)), message))

    mint = _section(source, "fn mint_api_key", "fn consume_credit")
    if re.search(r'new_from_slice\(b"[^"]+"\)', mint):
        add("ZEUS-MCP-001", "critical", "new_from_slice", "API-key derivation uses a hardcoded byte-string secret.")

    verify = _section(source, "fn verify_stripe_sig", "fn hex_encode")
    if 'strip_prefix("t=")' in verify and not re.search(r"(abs_diff|tolerance|duration_since)", verify):
        add("ZEUS-MCP-002", "high", 'strip_prefix("t=")', "Stripe timestamp is parsed but no freshness tolerance is enforced.")

    dispatch = _section(source, 'if rpc_method == "tools/call"', 'let _ = req.respond(json_response(404')
    charge = dispatch.find("consume_credit(")
    execute_positions = [p for p in (dispatch.find("run_symbolic_verify("), dispatch.find("run_egglog(")) if p >= 0]
    if charge >= 0 and execute_positions and charge < min(execute_positions):
        add("ZEUS-MCP-003", "critical", "consume_credit(", "Credit is consumed before tool execution has succeeded.")

    if re.search(r"else\s*\{\s*let program = args\[\"program\"\]", dispatch):
        add("ZEUS-MCP-004", "high", 'let program = args["program"]', "Unknown tool names fall through to the egglog execution path.")

    egglog = _section(source, "fn run_egglog", "fn run_symbolic_verify")
    symbolic = _section(source, "fn run_symbolic_verify", "pub fn serve")
    if ".output()" in egglog or "wait_with_output()" in symbolic:
        needle = ".output()" if ".output()" in egglog else "wait_with_output()"
        add("ZEUS-MCP-005", "high", needle, "A child process is awaited without a visible execution deadline.")

    if re.search(r'println!\([^\n]*api_key', mint, re.IGNORECASE):
        add("ZEUS-MCP-006", "critical", "api_key", "A minted API key is written to process logs.")

    return findings


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", nargs="?", default="crypt/src/mcp_server.rs", help="Rust MCP server source")
    args = parser.parse_args()
    path = Path(args.source)
    try:
        source = path.read_text(encoding="utf-8")
    except OSError as exc:
        print(f"ERROR: cannot read {path}: {exc}", file=sys.stderr)
        return 2

    findings = audit(source)
    if not findings:
        print(f"PASS: no configured Zeus MCP findings in {path}")
        return 0
    for item in findings:
        print(f"{item.severity.upper()} {item.rule} {path}:{item.line} {item.message}")
    print(f"\n{len(findings)} finding(s). Heuristic scan only; confirm each with code review and regression tests.")
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
