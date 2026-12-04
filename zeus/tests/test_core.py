import threading
import unittest

from zeus.core import (
    CYCLOPES, ChargeLedger, CyclopsReview, Law, MissionGraph, MissionTask,
    ToolCapability, allocate_context, dike_verdict, lightning_storm,
    milesian_encode, milesian_value, route_capability, thunderclap,
)


class ChargeTests(unittest.TestCase):
    def test_three_charges_and_multiplicative_scalar(self):
        ledger = ChargeLedger()
        for i, cyclops in enumerate(CYCLOPES):
            self.assertEqual(ledger.apply("hydra", cyclops, f"e{i}", float(i)), i + 1)
        self.assertAlmostEqual(ledger.damage_scalar("hydra", 2.5), 1.45)

    def test_independent_expiry_and_fifo(self):
        ledger = ChargeLedger()
        ledger.apply("target", "Brontes", "a", 0.0)
        ledger.apply("target", "Steropes", "b", 1.0)
        self.assertEqual(ledger.count("target", 5.01), 1)
        self.assertEqual(ledger.charges("target", 5.01)[0].cyclops, "Steropes")

    def test_duplicate_evidence_does_not_add_stack(self):
        ledger = ChargeLedger()
        self.assertEqual(ledger.apply("t", "Brontes", "same", 0), 1)
        self.assertEqual(ledger.apply("t", "Brontes", "same", 1), 1)

    def test_detonation_requires_three_stacks_and_dike(self):
        ledger = ChargeLedger()
        for i, cyclops in enumerate(CYCLOPES):
            ledger.apply("t", cyclops, str(i), 0)
        with self.assertRaises(PermissionError):
            ledger.detonate("t", 1, False)
        result = ledger.detonate("t", 1, True)
        self.assertEqual(result.charges_consumed, 3)
        self.assertAlmostEqual(result.damage_scalar, 1.45)
        self.assertEqual(result.stun_seconds, 0.5)
        self.assertEqual(ledger.count("t", 1), 0)


class MissionAndLawTests(unittest.TestCase):
    def test_graph_order(self):
        graph = MissionGraph()
        graph.add(MissionTask("research", "Research"))
        graph.add(MissionTask("build", "Build", ("research",)))
        graph.add(MissionTask("verify", "Verify", ("build",)))
        self.assertEqual(graph.topological_order(), ("research", "build", "verify"))

    def test_unknown_dependency_rejected(self):
        with self.assertRaises(ValueError):
            MissionGraph().add(MissionTask("bad", "Bad", ("missing",)))

    def test_dike_requires_three_clean_cyclops_reviews(self):
        passed = [CyclopsReview(name, True) for name in CYCLOPES]
        self.assertTrue(dike_verdict(passed))
        self.assertFalse(dike_verdict(passed[:2]))
        self.assertFalse(dike_verdict(passed[:2] + [CyclopsReview("Arges", False)]))

    def test_capability_router_fails_closed(self):
        caps = [ToolCapability("read_file", True), ToolCapability("shell", False)]
        self.assertEqual(route_capability(caps, "read_file").name, "read_file")
        with self.assertRaises(PermissionError):
            route_capability(caps, "shell")

    def test_thunderclap_signals_cancellation(self):
        signal = threading.Event()
        self.assertTrue(thunderclap(signal))
        self.assertTrue(signal.is_set())
        self.assertFalse(thunderclap(signal))

    def test_context_golden_ratio(self):
        mission, support = allocate_context(1000)
        self.assertEqual(mission + support, 1000)
        self.assertAlmostEqual(mission / 1000, 1 / 1.61803398875, places=2)

    def test_greek_numerals(self):
        self.assertEqual(milesian_value("ωο"), 870)
        for n in (1, 5, 12, 70, 115, 250, 612, 870, 999):
            self.assertEqual(milesian_value(milesian_encode(n)), n)


class StormTests(unittest.TestCase):
    def test_storm_preserves_order_and_isolates_failures(self):
        def work(n):
            if n == 2:
                raise RuntimeError("test bolt")
            return n * n
        results = lightning_storm([1, 2, 3], work, max_parallel=2)
        self.assertEqual([r.index for r in results], [0, 1, 2])
        self.assertEqual(results[0].value, 1)
        self.assertIn("test bolt", results[1].error)
        self.assertEqual(results[2].value, 9)

    def test_invalid_parallelism(self):
        with self.assertRaises(ValueError):
            lightning_storm([1], lambda n: n, max_parallel=0)


if __name__ == "__main__":
    unittest.main()
