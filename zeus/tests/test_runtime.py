import threading
import unittest

from zeus.core import CYCLOPES, CyclopsReview
from zeus.runtime import (
    CapabilityRegistry, MissionCall, RegisteredCapability, TaskState, ZeusRuntime,
)


class ZeusRuntimeTests(unittest.TestCase):
    def setUp(self):
        self.registry = CapabilityRegistry([
            RegisteredCapability("echo", lambda payload: payload["value"]),
            RegisteredCapability("deploy", lambda payload: "deployed", requires_dike=True),
            RegisteredCapability("denied", lambda payload: None, permitted=False),
        ])
        self.runtime = ZeusRuntime(self.registry)

    def test_dependency_order_and_result_capture(self):
        report = self.runtime.run([
            MissionCall("second", "echo", {"value": 2}, ("first",)),
            MissionCall("first", "echo", {"value": 1}),
        ])
        self.assertTrue(report.succeeded)
        self.assertEqual([x.task_id for x in report.outcomes], ["first", "second"])
        self.assertEqual([x.value for x in report.outcomes], [1, 2])

    def test_failed_task_blocks_dependents(self):
        registry = CapabilityRegistry([
            RegisteredCapability("explode", lambda payload: 1 / 0),
            RegisteredCapability("echo", lambda payload: "should not run"),
        ])
        report = ZeusRuntime(registry).run([
            MissionCall("a", "explode", {}),
            MissionCall("b", "echo", {}, ("a",)),
        ])
        self.assertEqual(report.outcomes[0].state, TaskState.FAILED)
        self.assertEqual(report.outcomes[1].state, TaskState.BLOCKED)

    def test_dike_gates_sensitive_capability(self):
        denied = self.runtime.run([MissionCall("deploy", "deploy", {})])
        self.assertEqual(denied.outcomes[0].state, TaskState.FAILED)
        reviews = [CyclopsReview(name, True) for name in CYCLOPES]
        allowed = self.runtime.run(
            [MissionCall("deploy", "deploy", {})], reviews=reviews
        )
        self.assertEqual(allowed.outcomes[0].state, TaskState.SUCCEEDED)

    def test_unregistered_and_denied_capabilities_fail_closed(self):
        for name in ("missing", "denied"):
            report = self.runtime.run([MissionCall("x", name, {})])
            self.assertEqual(report.outcomes[0].state, TaskState.FAILED)

    def test_cancelled_mission_does_not_execute(self):
        cancel = threading.Event()
        cancel.set()
        report = self.runtime.run([MissionCall("x", "echo", {"value": 1})], cancel=cancel)
        self.assertEqual(report.outcomes[0].state, TaskState.CANCELLED)

    def test_duplicate_ids_cycles_and_step_limit_rejected(self):
        with self.assertRaises(ValueError):
            self.runtime.run([MissionCall("x", "echo", {}), MissionCall("x", "echo", {})])
        with self.assertRaises(ValueError):
            self.runtime.run([
                MissionCall("a", "echo", {}, ("b",)),
                MissionCall("b", "echo", {}, ("a",)),
            ])
        with self.assertRaises(ValueError):
            ZeusRuntime(self.registry, max_steps=1).run([
                MissionCall("a", "echo", {}),
                MissionCall("b", "echo", {}),
            ])

    def test_duplicate_capability_registration_rejected(self):
        with self.assertRaises(ValueError):
            self.registry.register(RegisteredCapability("echo", lambda payload: None))


if __name__ == "__main__":
    unittest.main()
