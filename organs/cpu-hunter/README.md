# CPU Hunter

CPU Hunter is Death Knight's local hardware-observation and benchmark organ. It replaces the uploaded prototype's simulated supercomputer claims with host facts and reproducible measurements.

## Commands

```sh
PYTHONPATH=organs/cpu-hunter python -m cpu_hunter.cli inspect
PYTHONPATH=organs/cpu-hunter python -m cpu_hunter.cli benchmark --length 65536 --iterations 20 --repeats 5
```

Optional telemetry:

```sh
python -m pip install -e 'organs/cpu-hunter[telemetry]'
```

## Contract

- Standard library is sufficient for basic CPU inventory and benchmarking.
- `psutil` is optional and reports only values exposed by the operating system.
- Benchmark results include a deterministic checksum, median timing, and samples.
- CPU Hunter does not claim infinite memory, synthetic exaflops, quantum acceleration, or hardware overclocking.
- It does not alter affinity, voltage, clocks, power limits, or thermal controls.

The current benchmark is a Python reference workload. Compare it with Rust and Zig using the same input and checksum before drawing performance conclusions.
