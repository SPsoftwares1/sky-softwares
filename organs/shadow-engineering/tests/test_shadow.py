import tempfile
import unittest
from pathlib import Path

from shadow.evidence import connect, list_evidence, record, verify_record
from shadow.ontology import DEPENDENCIES, dependency_path, validate_graph
from shadow.planner import plan_mission
from shadow.roles import ROLES
from shadow.verify import verify_mission_plan


class ShadowTests(unittest.TestCase):
    def test_graph_is_valid_and_acyclic(self):
        self.assertTrue(validate_graph())

    def test_all_role_capabilities_exist_in_ontology(self):
        for role in ROLES:
            for capability in role.capabilities:
                self.assertIn(capability, DEPENDENCIES)

    def test_dependency_order(self):
        path = dependency_path("integration")
        self.assertLess(path.index("requirements"), path.index("integration"))

    def test_mission_plan_is_dependency_ordered(self):
        mission = {"name": "mission-001", "outcome": "tested artifact", "role_tracks": ["fdse", "fdai", "security"]}
        plan = plan_mission(mission)
        self.assertTrue(verify_mission_plan(plan)["passed"])
        self.assertEqual(
            [package["sequence"] for package in plan["work_packages"]],
            list(range(1, len(plan["work_packages"]) + 1)),
        )

    def test_unknown_role_is_rejected(self):
        with self.assertRaises(ValueError):
            plan_mission({"name": "x", "outcome": "y", "role_tracks": ["wizard"]})

    def test_empty_role_selection_is_rejected(self):
        with self.assertRaises(ValueError):
            plan_mission({"name": "x", "outcome": "y", "role_tracks": []})

    def test_evidence_hash_and_tamper_detection(self):
        with tempfile.TemporaryDirectory() as directory:
            artifact = Path(directory) / "proof.txt"
            artifact.write_text("verified", encoding="utf-8")
            db = connect(":memory:")
            try:
                digest = record(db, "m1", "test_capability", artifact)
                self.assertEqual(len(digest), 64)
                self.assertEqual(len(list_evidence(db, "m1")), 1)
                artifact.write_text("tampered", encoding="utf-8")
                self.assertFalse(verify_record(db, 1))
                self.assertEqual(list_evidence(db, "m1")[0][5], "failed")
            finally:
                db.close()


if __name__ == "__main__":
    unittest.main()
