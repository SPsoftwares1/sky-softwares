"""Deterministic CPU microbenchmarks; results are measurements, not estimates."""

from __future__ import annotations

import platform
import statistics
import time
from typing import Any


MASK64 = (1 << 64) - 1


def dot_u64_wrapping(left: list[int], right: list[int]) -> int:
    if len(left) != len(right):
        raise ValueError("input vectors must have equal lengths")
    total = 0
    for lhs, rhs in zip(left, right, strict=True):
        if not 0 <= lhs <= MASK64 or not 0 <= rhs <= MASK64:
            raise ValueError("values must fit in u64")
        total = (total + lhs * rhs) & MASK64
    return total


def benchmark_dot(length: int = 65_536, iterations: int = 20, repeats: int = 5) -> dict[str, Any]:
    if length <= 0 or iterations <= 0 or repeats <= 0:
        raise ValueError("length, iterations, and repeats must be positive")
    left = [((index * 17) + 3) & MASK64 for index in range(length)]
    right = [((index * 29) + 7) & MASK64 for index in range(length)]
    expected = dot_u64_wrapping(left, right)
    samples: list[float] = []
    for _ in range(repeats):
        start = time.perf_counter_ns()
        checksum = 0
        for _ in range(iterations):
            checksum ^= dot_u64_wrapping(left, right)
        elapsed = time.perf_counter_ns() - start
        if checksum != (expected if iterations % 2 else 0):
            raise RuntimeError("benchmark checksum mismatch")
        samples.append(elapsed / iterations)
    median_ns = statistics.median(samples)
    return {
        "benchmark": "python_u64_wrapping_dot",
        "python": platform.python_version(),
        "platform": platform.platform(),
        "length": length,
        "iterations_per_repeat": iterations,
        "repeats": repeats,
        "checksum": expected,
        "median_ns_per_iteration": median_ns,
        "elements_per_second": (length * 1_000_000_000 / median_ns),
        "sample_ns_per_iteration": samples,
    }
