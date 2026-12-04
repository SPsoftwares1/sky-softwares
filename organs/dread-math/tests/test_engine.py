import unittest

from dread_math.engine import ExpressionError, execute, parse_expression


class MathOrganTests(unittest.TestCase):
    def test_simplifies_trigonometric_identity(self):
        result = execute({"operation": "simplify", "expression": "sin(x)**2 + cos(x)**2"})
        self.assertTrue(result["ok"])
        self.assertEqual(result["expression"], "1")
        self.assertEqual(result["free_symbols"], [])

    def test_exact_decimal_is_rational(self):
        expression = parse_expression("0.1 + 0.2")
        self.assertEqual(str(expression), "3/10")

    def test_differentiates(self):
        result = execute({"operation": "differentiate", "expression": "x**3 + 2*x", "variable": "x"})
        self.assertEqual(result["expression"], "3*x**2 + 2")

    def test_integrates(self):
        result = execute({"operation": "integrate", "expression": "x**2", "variable": "x"})
        self.assertEqual(result["expression"], "x**3/3")

    def test_simplifier_candidate_is_not_misreported_as_a_proof(self):
        result = execute({"operation": "equivalent", "left": "x + x", "right": "2*x"})
        self.assertEqual(result["status"], "candidate_identity")
        self.assertIs(result["identity_candidate"], True)
        self.assertIsNone(result["equivalent"])

    def test_non_proof_is_not_reported_as_inequality(self):
        result = execute({"operation": "equivalent", "left": "sin(x)", "right": "x"})
        self.assertEqual(result["status"], "not_proven")
        self.assertIsNone(result["equivalent"])

    def test_rejects_attribute_access_and_import_payloads(self):
        for source in ("x.__class__", "__import__('os').system('id')", "open('file')"):
            with self.subTest(source=source):
                with self.assertRaises(ExpressionError):
                    parse_expression(source)

    def test_rejects_unsupported_syntax(self):
        for source in ("x[0]", "[x for x in y]", "lambda x: x", "x > 2"):
            with self.subTest(source=source):
                with self.assertRaises(ExpressionError):
                    parse_expression(source)

    def test_rejects_large_exponents(self):
        with self.assertRaises(ExpressionError):
            parse_expression("x**1000")


if __name__ == "__main__":
    unittest.main()
