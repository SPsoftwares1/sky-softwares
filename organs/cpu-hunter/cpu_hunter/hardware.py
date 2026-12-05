"""Portable, read-only CPU and memory inventory."""

from __future__ import annotations

import os
import platform
from pathlib import Path
from typing import Any


def _cpu_model() -> str | None:
    candidates = (Path("/proc/cpuinfo"), Path("/sys/devices/virtual/dmi/id/product_name"))
    for path in candidates:
        try:
            content = path.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        if path.name == "cpuinfo":
            for line in content.splitlines():
                if line.lower().startswith(("model name", "hardware")) and ":" in line:
                    return line.split(":", 1)[1].strip()
        else:
            value = content.strip()
            if value:
                return value
    return platform.processor() or None


def inspect_hardware() -> dict[str, Any]:
    """Return observed host properties; unavailable values remain null."""
    result: dict[str, Any] = {
        "system": platform.system(),
        "release": platform.release(),
        "machine": platform.machine(),
        "processor": _cpu_model(),
        "logical_cpus": os.cpu_count() or 1,
        "physical_cores": None,
        "memory_total_bytes": None,
        "memory_available_bytes": None,
        "temperature_celsius": None,
        "telemetry_backend": "stdlib",
    }
    try:
        import psutil  # type: ignore[import-not-found]
    except ImportError:
        return result

    result["telemetry_backend"] = "psutil"
    result["physical_cores"] = psutil.cpu_count(logical=False)
    memory = psutil.virtual_memory()
    result["memory_total_bytes"] = int(memory.total)
    result["memory_available_bytes"] = int(memory.available)
    try:
        temperatures = psutil.sensors_temperatures()
        readings = [
            float(sensor.current)
            for entries in temperatures.values()
            for sensor in entries
            if sensor.current is not None
        ]
        if readings:
            result["temperature_celsius"] = max(readings)
    except (AttributeError, OSError):
        pass
    return result
