use std::error::Error;
use std::hint::black_box;
use std::time::Instant;

use dk_symbolic::{EngineError, InferenceResult, KnowledgeBase, Limits};

fn parse_arg(args: &[String], index: usize, default: usize, name: &str) -> Result<usize, String> {
    match args.get(index) {
        Some(value) => value
            .parse::<usize>()
            .map_err(|error| format!("invalid {name} value {value:?}: {error}")),
        None => Ok(default),
    }
}

fn percentile(sorted: &[u128], quantile: f64) -> u128 {
    let index = ((sorted.len() as f64 * quantile).ceil() as usize)
        .saturating_sub(1)
        .min(sorted.len() - 1);
    sorted[index]
}

fn measure<F>(
    label: &str,
    rule_count: usize,
    iterations: usize,
    limits: Limits,
    mut run: F,
) -> Result<(), EngineError>
where
    F: FnMut(Limits) -> Result<InferenceResult, EngineError>,
{
    for _ in 0..2 {
        black_box(run(limits)?);
    }

    let mut samples = Vec::with_capacity(iterations);
    let mut derived_facts = 0_usize;
    for _ in 0..iterations {
        let start = Instant::now();
        let result = run(limits)?;
        let elapsed = start.elapsed().as_nanos();
        derived_facts = black_box(result.facts.len());
        black_box(result.proof.len());
        samples.push(elapsed);
    }
    samples.sort_unstable();

    let median_ns = percentile(&samples, 0.50).max(1);
    let p95_ns = percentile(&samples, 0.95);
    let activations_per_second = rule_count as f64 * 1_000_000_000.0 / median_ns as f64;
    let premise_edges_per_second =
        rule_count.saturating_mul(2) as f64 * 1_000_000_000.0 / median_ns as f64;

    println!("mode={label}");
    println!("derived_facts={derived_facts}");
    println!("p50_ns={median_ns}");
    println!("p95_ns={p95_ns}");
    println!("rule_activations_per_second={activations_per_second:.0}");
    println!("premise_edges_per_second={premise_edges_per_second:.0}");
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    let rule_count = parse_arg(&args, 1, 10_000, "rule count")?;
    let iterations = parse_arg(&args, 2, 10, "iteration count")?;
    if rule_count == 0 || iterations == 0 {
        return Err("rule count and iteration count must be greater than zero".into());
    }

    let mut knowledge = KnowledgeBase::new();
    knowledge.add_fact("task_received");
    knowledge.add_fact("worker_authorized");
    for index in 0..rule_count {
        let rule_name = format!("authorize_task_{index}");
        let conclusion = format!("task_{index}_permitted");
        knowledge.add_rule(
            &rule_name,
            &["task_received", "worker_authorized"],
            &conclusion,
        )?;
    }

    let limits = Limits {
        max_rounds: 4,
        max_facts: rule_count.saturating_add(2),
    };
    println!("backend={}", if cfg!(feature = "zig-ffi") { "zig" } else { "rust" });
    println!("rules_per_inference={rule_count}");
    println!("iterations={iterations}");
    measure("proof", rule_count, iterations, limits, |budget| {
        knowledge.infer(budget)
    })?;
    measure("fast_no_proof", rule_count, iterations, limits, |budget| {
        knowledge.infer_fast(budget)
    })?;
    Ok(())
}
