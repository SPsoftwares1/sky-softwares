use std::error::Error;
use std::hint::black_box;
use std::time::Instant;

use dk_symbolic::{KnowledgeBase, Limits};

fn parse_arg(args: &[String], index: usize, default: usize, name: &str) -> Result<usize, String> {
    match args.get(index) {
        Some(value) => value
            .parse::<usize>()
            .map_err(|error| format!("invalid {name} value {value:?}: {error}")),
        None => Ok(default),
    }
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

    let start = Instant::now();
    let mut derived_facts = 0_usize;
    for _ in 0..iterations {
        let result = knowledge.infer(Limits {
            max_rounds: 4,
            max_facts: rule_count.saturating_add(2),
        })?;
        derived_facts = black_box(result.facts.len());
        black_box(result.proof.len());
    }
    let elapsed = start.elapsed();
    let total_rules = rule_count.saturating_mul(iterations);
    let rules_per_second = total_rules as f64 / elapsed.as_secs_f64();
    let premise_edges_per_second = total_rules.saturating_mul(2) as f64 / elapsed.as_secs_f64();

    println!("backend={}", if cfg!(feature = "zig-ffi") { "zig" } else { "rust" });
    println!("rules_per_inference={rule_count}");
    println!("iterations={iterations}");
    println!("derived_facts={derived_facts}");
    println!("elapsed_ms={:.3}", elapsed.as_secs_f64() * 1_000.0);
    println!("rule_activations_per_second={rules_per_second:.0}");
    println!("premise_edges_per_second={premise_edges_per_second:.0}");
    Ok(())
}
