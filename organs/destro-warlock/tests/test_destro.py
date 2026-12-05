import unittest

from destro.engine import (
    ARCHETYPES, enumerate_candidates, fleet_blueprint, pareto_frontier,
    rank_candidates,
)


class DestroFleetTests(unittest.TestCase):
    def test_fleet_is_heterogeneous_and_not_rover_only(self):
        blueprint = fleet_blueprint()
        names = {item["name"] for item in blueprint["classes"]}
        self.assertEqual(blueprint["fleet_total_target"], 16)
        self.assertGreaterEqual(len(names), 6)
        self.assertIn("LEVIATHAN_WORKCELL", names)
        self.assertIn("SENTRY_INSPECTOR", names)
        self.assertIn("OCEANUS_TITAN", names)

    def test_brute_force_enumerates_all_archetypes(self):
        candidates = enumerate_candidates()
        self.assertTrue(candidates)
        self.assertEqual({c.archetype for c in candidates}, {a.name for a in ARCHETYPES})

    def test_motor_torque_constraint_rejects_infeasible_candidates(self):
        mobile = next(a for a in ARCHETYPES if a.name == "NEREID_SCOUT")
        from dataclasses import replace
        impossible = replace(mobile, motor_torque_nm=(0.001,))
        self.assertEqual(enumerate_candidates((impossible,)), [])

    def test_pareto_and_ranking_are_deterministic(self):
        candidates = enumerate_candidates()
        first = rank_candidates(candidates, 7)
        second = rank_candidates(candidates, 7)
        self.assertEqual(first, second)
        self.assertLessEqual(len(first), 7)
        self.assertTrue(set(first).issubset(set(pareto_frontier(candidates))))

    def test_invalid_limit_rejected(self):
        with self.assertRaises(ValueError):
            rank_candidates(enumerate_candidates(), 0)


if __name__ == "__main__":
    unittest.main()
