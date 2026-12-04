"""Bounded-input symbolic operations for the Dread Math organ.

Expressions are parsed from a deliberately small Python-expression grammar.
No eval(), exec(), sympify(), attribute access, indexing, imports, or arbitrary
function calls are used. This is an input-safety boundary, not a substitute
for process-level CPU/memory isolation around expensive symbolic operations.
"""

from __future__ import annotations

import ast
from typing import Any

import sympy as sp


MAX_EXPRESSION_CHARS = 512
MAX_AST_NODES = 128
MAX_AST_DEPTH = 32
MAX_INTEGER_LITERAL = 10**12
MAX_INTEGER_EXPONENT = 64
MAX_SYMBOLIC_OPERATIONS = 256

_FUNCTIONS = {
    "sin": sp.sin,
    "cos": sp.cos,
    "tan": sp.tan,
    "asin": sp.asin,
    "acos": sp.acos,
    "atan": sp.atan,
    "sinh": sp.sinh,
    "cosh": sp.cosh,
    "tanh": sp.tanh,
    "exp": sp.exp,
    "log": sp.log,
    "sqrt": sp.sqrt,
    "Abs": sp.Abs,
}
_CONSTANTS = {"pi": sp.pi, "E": sp.E}


class ExpressionError(ValueError):
    """An expression or request violates the public math-organ contract."""


def _check_tree_limits(tree: ast.AST) -> None:
    nodes = list(ast.walk(tree))
    if len(nodes) > MAX_AST_NODES:
        raise ExpressionError("expression contains too many syntax nodes")

    def depth(node: ast.AST) -> int:
        children = list(ast.iter_child_nodes(node))
        return 1 if not children else 1 + max(depth(child) for child in children)

    if depth(tree) > MAX_AST_DEPTH:
        raise ExpressionError("expression is nested too deeply")


class _ExpressionParser(ast.NodeVisitor):
    def visit_Expression(self, node: ast.Expression) -> sp.Expr:
        return self.visit(node.body)

    def visit_Constant(self, node: ast.Constant) -> sp.Expr:
        if isinstance(node.value, bool):
            raise ExpressionError("boolean literals are not supported")
        if isinstance(node.value, int):
            if abs(node.value) > MAX_INTEGER_LITERAL:
                raise ExpressionError("integer literal exceeds the configured limit")
            return sp.Integer(node.value)
        if isinstance(node.value, float):
            return sp.Rational(str(node.value))
        raise ExpressionError("only integer and decimal numeric literals are supported")

    def visit_Name(self, node: ast.Name) -> sp.Expr:
        if node.id in _CONSTANTS:
            return _CONSTANTS[node.id]
        if not node.id.isidentifier() or node.id.startswith("_") or len(node.id) > 32:
            raise ExpressionError("invalid symbol name")
        return sp.Symbol(node.id)

    def visit_UnaryOp(self, node: ast.UnaryOp) -> sp.Expr:
        value = self.visit(node.operand)
        if isinstance(node.op, ast.UAdd):
            return value
        if isinstance(node.op, ast.USub):
            return -value
        raise ExpressionError("unary operator is not supported")

    def visit_BinOp(self, node: ast.BinOp) -> sp.Expr:
        left = self.visit(node.left)
        right = self.visit(node.right)
        if isinstance(node.op, ast.Add):
            return left + right
        if isinstance(node.op, ast.Sub):
            return left - right
        if isinstance(node.op, ast.Mult):
            return left * right
        if isinstance(node.op, ast.Div):
            return left / right
        if isinstance(node.op, ast.Pow):
            if isinstance(right, sp.Integer) and abs(int(right)) > MAX_INTEGER_EXPONENT:
                raise ExpressionError("integer exponent exceeds the configured limit")
            return left**right
        raise ExpressionError("binary operator is not supported")

    def visit_Call(self, node: ast.Call) -> sp.Expr:
        if not isinstance(node.func, ast.Name) or node.func.id not in _FUNCTIONS:
            raise ExpressionError("function is not on the math-organ allowlist")
        if node.keywords:
            raise ExpressionError("keyword arguments are not supported")
        args = [self.visit(arg) for arg in node.args]
        function = _FUNCTIONS[node.func.id]
        if node.func.id == "log":
            if len(args) not in (1, 2):
                raise ExpressionError("log expects one or two positional arguments")
        elif len(args) != 1:
            raise ExpressionError(f"{node.func.id} expects exactly one argument")
        return function(*args)

    def generic_visit(self, node: ast.AST) -> sp.Expr:
        raise ExpressionError(f"syntax element is not supported: {type(node).__name__}")


def parse_expression(source: str) -> sp.Expr:
    if not isinstance(source, str) or not source.strip():
        raise ExpressionError("expression must be a non-empty string")
    if len(source) > MAX_EXPRESSION_CHARS:
        raise ExpressionError("expression exceeds the character limit")
    try:
        tree = ast.parse(source, mode="eval")
    except (SyntaxError, ValueError) as exc:
        raise ExpressionError("expression has invalid syntax") from exc
    _check_tree_limits(tree)
    expression = _ExpressionParser().visit(tree)
    if sp.count_ops(expression) > MAX_SYMBOLIC_OPERATIONS:
        raise ExpressionError("expression exceeds the symbolic operation limit")
    return expression


def _variable(request: dict[str, Any]) -> sp.Symbol:
    name = request.get("variable")
    if not isinstance(name, str) or not name.isidentifier() or name.startswith("_") or len(name) > 32:
        raise ExpressionError("variable must be a simple identifier")
    return sp.Symbol(name)


def _result(expression: sp.Expr) -> dict[str, Any]:
    if sp.count_ops(expression) > MAX_SYMBOLIC_OPERATIONS:
        raise ExpressionError("result exceeds the symbolic operation limit")
    return {
        "expression": sp.sstr(expression, order="lex"),
        "free_symbols": sorted(str(symbol) for symbol in expression.free_symbols),
    }


def execute(request: dict[str, Any]) -> dict[str, Any]:
    """Execute one deterministic symbolic request and return JSON-safe data."""
    if not isinstance(request, dict):
        raise ExpressionError("request must be a JSON object")

    operation = request.get("operation")
    if operation == "simplify":
        return {"ok": True, "operation": operation, **_result(sp.simplify(parse_expression(request.get("expression"))))}

    if operation == "differentiate":
        expression = parse_expression(request.get("expression"))
        variable = _variable(request)
        return {"ok": True, "operation": operation, **_result(sp.diff(expression, variable))}

    if operation == "integrate":
        expression = parse_expression(request.get("expression"))
        variable = _variable(request)
        return {"ok": True, "operation": operation, **_result(sp.integrate(expression, variable))}

    if operation == "equivalent":
        left = parse_expression(request.get("left"))
        right = parse_expression(request.get("right"))
        difference = sp.simplify(left - right)
        candidate = difference == 0
        return {
            "ok": True,
            "operation": operation,
            "status": "candidate_identity" if candidate else "not_proven",
            "identity_candidate": candidate,
            "equivalent": None,
            "difference": sp.sstr(difference, order="lex"),
            "explanation": (
                "SymPy simplified the difference to zero. This is a candidate identity, not a domain-aware formal proof."
                if candidate
                else "The configured simplifier did not establish an identity; this is not a proof of inequality."
            ),
        }

    raise ExpressionError("unsupported operation")
