from __future__ import annotations
import json, tempfile, unittest
from pathlib import Path
from blight.engine import BlightEngine, BlightError, _load_job

class BlightEngineTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        (self.root / "src").mkdir()
        (self.root / "src" / "asset.txt").write_text("asset", encoding="utf-8")
        self.manifest = self.root / "jobs.json"
        self.engine = BlightEngine(self.root, Path("build/db.sqlite3"), Path("build/artifacts"))

    def tearDown(self):
        self.temp.cleanup()

    def write_job(self, job):
        self.manifest.write_text(json.dumps({"jobs": [job]}), encoding="utf-8")

    def test_build_package_and_register_sha256(self):
        self.write_job({"id":"test-asset","name":"Test Asset",
            "commands":[["python","-c","print('verified')"]],"deliverables":["src/asset.txt"]})
        result = self.engine.run_file(Path("jobs.json"))[0]
        self.assertEqual(result.status, "built")
        self.assertTrue((self.root / result.asset_path).is_file())
        self.assertEqual(len(result.sha256 or ""), 64)
        self.assertEqual(self.engine.inventory()[0]["sha256"], result.sha256)

    def test_failure_is_recorded(self):
        self.write_job({"id":"bad-asset","name":"Bad Asset",
            "commands":[["python","-c","raise SystemExit(7)"]],"deliverables":["src/asset.txt"]})
        result = self.engine.run_file(Path("jobs.json"))[0]
        self.assertEqual(result.status, "failed")
        self.assertIn("command failed", result.error or "")

    def test_rejects_unapproved_executable(self):
        with self.assertRaises(BlightError):
            _load_job({"id":"unsafe","name":"Unsafe","commands":[["bash","-c","echo unsafe"]],
                       "deliverables":["src/asset.txt"]})

    def test_rejects_path_traversal(self):
        self.write_job({"id":"escape","name":"Escape","commands":[["python","-c","pass"]],
                        "deliverables":["../outside"]})
        result = self.engine.run_file(Path("jobs.json"))[0]
        self.assertEqual(result.status, "failed")
        self.assertIn("escapes repository root", result.error or "")

    def test_rejects_duplicate_ids(self):
        job = {"id":"same","name":"Same","commands":[["python","-c","pass"]],
               "deliverables":["src/asset.txt"]}
        self.manifest.write_text(json.dumps({"jobs":[job,job]}), encoding="utf-8")
        with self.assertRaises(BlightError):
            self.engine.run_file(Path("jobs.json"))

if __name__ == "__main__":
    unittest.main()
