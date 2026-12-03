# Omen Engine

Omen is Death Knight's evidence-first candidate evaluation engine. The Rust control plane accepts measured candidate results; a C++20 core ranks them concurrently using hard correctness gates and deterministic performance/cost tie-breakers.

## Build and test

    cargo fmt --manifest-path necropolis/Cargo.toml -- --check
    cargo test --manifest-path necropolis/Cargo.toml
    cargo clippy --manifest-path necropolis/Cargo.toml --all-targets -- -D warnings
    cmake -S necropolis/omen -B build/omen -DCMAKE_BUILD_TYPE=Release
    cmake --build build/omen --parallel
    ctest --test-dir build/omen --output-on-failure

## Rank measured candidates

Create candidates.json:

    [
      {"name":"candidate-a","compile_passed":true,"tests_passed":true,"latency_ms":18,"cost_microusd":120},
      {"name":"candidate-b","compile_passed":true,"tests_passed":true,"latency_ms":12,"cost_microusd":180},
      {"name":"candidate-c","compile_passed":false,"tests_passed":false,"latency_ms":1,"cost_microusd":1}
    ]

Run:

    cargo run --manifest-path necropolis/Cargo.toml -- omen rank candidates.json

Compilation and test success are mandatory to outrank a failing candidate. Among candidates with the same correctness state, lower latency wins, then lower cost. Ties preserve input order. Cost is integer micro-USD; latency is integer milliseconds.

## Trust boundary

Omen ranks supplied measurements; it does not compile model-generated source, execute candidate code, independently validate claimed test results, or prove semantic correctness. Metrics must come from a trusted build/test/benchmark harness. The next integration point is a sandboxed evaluator that produces these measurements and records its evidence in Graveglass.
