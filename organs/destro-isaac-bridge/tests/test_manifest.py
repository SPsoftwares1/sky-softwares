import tempfile
import unittest
from pathlib import Path

from destro_isaac.manifest import (
    ISAAC_LAB_VERSION, ISAAC_SIM_VERSION, ManifestError, build_manifest,
    validate_manifest, write_manifest,
)


class IsaacManifestTests(unittest.TestCase):
    def test_full_16_robot_fleet_exported(self):
        manifest = build_manifest()
        self.assertEqual(manifest["fleet_count"], 16)
        self.assertEqual(manifest["robot_classes"], 7)
        self.assertEqual(manifest["simulation"]["target_version"], ISAAC_SIM_VERSION)
        self.assertEqual(manifest["simulation"]["isaac_lab_target_version"], ISAAC_LAB_VERSION)
        self.assertEqual(manifest["simulation"]["status"], "BLOCKED_PENDING_ROBOT_ASSETS")
        self.assertFalse(manifest["safety"]["hardware_actuation_enabled"])
        validate_manifest(manifest)

    def test_all_assets_move_manifest_to_import_ready(self):
        classes = {robot["class"] for robot in build_manifest()["robots"]}
        assets = {name: f"/assets/{name.lower()}.usd" for name in classes}
        manifest = build_manifest(assets, ros_distro="humble", world_usd="/world/factory.usd")
        self.assertEqual(manifest["missing_robot_assets"], [])
        self.assertEqual(manifest["simulation"]["status"], "READY_FOR_ASSET_IMPORT")
        self.assertEqual(manifest["simulation"]["ros_distro"], "humble")
        validate_manifest(manifest)

    def test_unique_ids_namespaces_and_prim_paths(self):
        manifest = build_manifest()
        self.assertEqual(len({r["id"] for r in manifest["robots"]}), 16)
        self.assertEqual(len({r["ros_namespace"] for r in manifest["robots"]}), 16)
        self.assertEqual(len({r["prim_path"] for r in manifest["robots"]}), 16)

    def test_unsupported_ros_distribution_rejected(self):
        with self.assertRaises(ManifestError):
            build_manifest(ros_distro="rolling")

    def test_unsupported_asset_format_rejected(self):
        manifest = build_manifest({"NEREID_SCOUT": "/assets/scout.exe"})
        with self.assertRaises(ManifestError):
            validate_manifest(manifest)

    def test_hardware_actuation_cannot_be_enabled(self):
        manifest = build_manifest()
        manifest["safety"]["hardware_actuation_enabled"] = True
        with self.assertRaises(ManifestError):
            validate_manifest(manifest)

    def test_write_manifest_creates_json(self):
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / "out" / "fleet.json"
            result = write_manifest(target)
            self.assertTrue(target.is_file())
            self.assertEqual(result["fleet_count"], 16)


if __name__ == "__main__":
    unittest.main()
