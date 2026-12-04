import unittest

from zeus_bolt import (
    Ability, ChargeStack, MissionNode, State, ZeusBolt, allocate_context,
    cyclopes_review, greek_numeral, route_capability, validate_kosmos,
)


class ZeusBoltTests(unittest.TestCase):
    def test_three_charges_trigger_full_keraunos(self):
        bolt = ZeusBolt("α")
        for i, t in enumerate((0.0, 1.0, 2.0)):
            bolt.observe("evidence", f"e{i}", t)
        self.assertEqual(State.STRIKE_READY, bolt.state)
        result = bolt.ability(Ability.DETONATE_CHARGE, now=2.1, safe=True)
        self.assertTrue(result["authorized"])
        self.assertAlmostEqual(1.45, result["multiplier"])

    def test_expired_charge_blocks_strike(self):
        bolt = ZeusBolt("β")
        for i, t in enumerate((0.0, 1.0, 2.0)):
            bolt.observe("evidence", f"e{i}", t)
        self.assertFalse(bolt.ability(Ability.DETONATE_CHARGE, now=7.01, safe=True)["authorized"])

    def test_dike_gate_blocks_unsafe_strike(self):
        bolt = ZeusBolt("γ")
        for i, t in enumerate((0.0, 1.0, 2.0)):
            bolt.observe("evidence", f"e{i}", t)
        self.assertFalse(bolt.ability(Ability.DETONATE_CHARGE, now=2.1, safe=False)["authorized"])

    def test_duplicate_evidence_does_not_stack(self):
        stack = ChargeStack()
        stack.add("test", 0.0, "same")
        stack.add("test", 1.0, "same")
        self.assertEqual(1, stack.count)

    def test_thunderclap_interrupts_active_work(self):
        bolt = ZeusBolt("δ")
        bolt.active_actions.update({"build", "test"})
        result = bolt.ability(Ability.THUNDERCLAP, now=0.0)
        self.assertEqual(["build", "test"], result["cancelled"])
        self.assertEqual(State.INTERRUPTED, bolt.state)

    def test_chain_lightning_and_storm_are_bounded(self):
        bolt = ZeusBolt("ε")
        chain = bolt.ability(Ability.CHAIN_LIGHTNING, now=0.0, independent_tasks=9, concurrency_limit=3)
        storm = bolt.ability(Ability.LIGHTNING_STORM, now=0.0, independent_tasks=5, concurrency_limit=2)
        self.assertEqual(3, chain["max_concurrency"])
        self.assertEqual(2, storm["max_concurrency"])

    def test_kosmos_rejects_cycles(self):
        with self.assertRaisesRegex(ValueError, "cycle"):
            validate_kosmos([MissionNode("a", ("b",)), MissionNode("b", ("a",))])

    def test_kosmos_returns_dependency_order(self):
        self.assertEqual(["a", "b", "c"], validate_kosmos([
            MissionNode("c", ("b",)), MissionNode("b", ("a",)), MissionNode("a")
        ]))

    def test_astrape_allowlists_capabilities(self):
        self.assertEqual("symbolic.egglog", route_capability("egglog_rewrite"))
        with self.assertRaisesRegex(ValueError, "rejects undeclared"):
            route_capability("shell_exec")

    def test_dike_requires_all_verification_checks(self):
        bolt = ZeusBolt("ϛ")
        self.assertEqual(State.FAILED, bolt.verify({"unit": True, "integration": False}))
        self.assertEqual(State.COMPLETE, bolt.verify({"unit": True, "integration": True}))

    def test_phi_context_split_and_greek_numerals(self):
        alloc = allocate_context(1000)
        self.assertEqual(618, alloc.core_tokens)
        self.assertEqual(382, alloc.auxiliary_tokens)
        self.assertEqual("αʹ", greek_numeral(1))
        self.assertEqual("ιβʹ", greek_numeral(12))
        self.assertEqual("͵αʹ", greek_numeral(1000))

    def test_cyclopes_are_distinct_review_lenses(self):
        roles = cyclopes_review()
        self.assertEqual(3, len(roles))
        self.assertEqual(3, len(set(roles)))


if __name__ == "__main__":
    unittest.main()
