import unittest

from cpu_hunter.benchmark import benchmark_dot, dot_u64_wrapping
from cpu_hunter.hardware import inspect_hardware


class CpuHunterTests(unittest.TestCase):
    def test_wrapping_dot_matches_u64(self):
        self.assertEqual(dot_u64_wrapping([1, 2, (1 << 64) - 1], [4, 5, 2]), 12)

    def test_mismatched_vectors_rejected(self):
        with self.assertRaises(ValueError):
            dot_u64_wrapping([1], [])

    def test_benchmark_is_reproducible(self):
        result = benchmark_dot(length=64, iterations=3, repeats=2)
        self.assertEqual(result["checksum"], dot_u64_wrapping(
            [((i * 17) + 3) & ((1 << 64) - 1) for i in range(64)],
            [((i * 29) + 7) & ((1 << 64) - 1) for i in range(64)],
        ))
        self.assertGreater(result["elements_per_second"], 0)

    def test_hardware_report_has_logical_cpu_count(self):
        report = inspect_hardware()
        self.assertGreaterEqual(report["logical_cpus"], 1)
        self.assertIn("temperature_celsius", report)


if __name__ == "__main__":
    unittest.main()
