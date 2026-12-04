use illidan_math::lifting::{solve_congruence, LiftConfig};
use std::env;
use std::process::ExitCode;

#[derive(Debug, PartialEq, Eq)]
struct Args {
    coefficients: Vec<i128>,
    target: i128,
    prime: u64,
    precision: u32,
    max_nodes: u64,
    max_candidates: usize,
}

fn usage() -> &'static str {
    "Illidan — Dual-Glaive finite p-adic congruence solver

USAGE:
  illidan solve --coeff C0,C1,... --target N --prime P --precision K [limits]

COEFFICIENTS:
  Ascending degree order: C0 + C1*x + C2*x^2 + ...

OPTIONS:
  --coeff         Required comma-separated signed i128 coefficients
  --target        Required signed i128 target (default: 0)
  --prime         Required prime base p (u64)
  --precision     Required p-adic precision k (u32)
  --max-nodes     Maximum polynomial evaluations (default: 10000000)
  --max-candidates Maximum surviving residue classes per level (default: 1000000)
  --help          Show this help

EXAMPLE:
  illidan solve --coeff=-5,1 --target=0 --prime=2 --precision=12
"
}

fn parse_value<T: std::str::FromStr>(name: &str, value: &str) -> Result<T, String> {
    value
        .parse::<T>()
        .map_err(|_| format!("invalid value for {name}: {value}"))
}

fn parse_args<I>(arguments: I) -> Result<Args, String>
where
    I: IntoIterator<Item = String>,
{
    let mut coefficients = None;
    let mut target = 0_i128;
    let mut prime = None;
    let mut precision = None;
    let mut max_nodes = 10_000_000_u64;
    let mut max_candidates = 1_000_000_usize;

    for argument in arguments {
        let (name, value) = argument
            .split_once('=')
            .ok_or_else(|| format!("expected --name=value, received: {argument}"))?;

        match name {
            "--coeff" => {
                if coefficients.is_some() {
                    return Err("--coeff may only be supplied once".into());
                }
                let parsed = value
                    .split(',')
                    .map(|part| parse_value::<i128>("--coeff", part.trim()))
                    .collect::<Result<Vec<_>, _>>()?;
                if parsed.is_empty() {
                    return Err("--coeff must contain at least one coefficient".into());
                }
                coefficients = Some(parsed);
            }
            "--target" => target = parse_value("--target", value)?,
            "--prime" => prime = Some(parse_value("--prime", value)?),
            "--precision" => precision = Some(parse_value("--precision", value)?),
            "--max-nodes" => max_nodes = parse_value("--max-nodes", value)?,
            "--max-candidates" => max_candidates = parse_value("--max-candidates", value)?,
            _ => return Err(format!("unknown option: {name}")),
        }
    }

    Ok(Args {
        coefficients: coefficients.ok_or_else(|| "missing --coeff".to_string())?,
        target,
        prime: prime.ok_or_else(|| "missing --prime".to_string())?,
        precision: precision.ok_or_else(|| "missing --precision".to_string())?,
        max_nodes,
        max_candidates,
    })
}

fn run(args: Args) -> Result<(), String> {
    let report = solve_congruence(
        &args.coefficients,
        args.target,
        args.prime,
        args.precision,
        LiftConfig {
            max_nodes: args.max_nodes,
            max_candidates: args.max_candidates,
        },
    )
    .map_err(|error| format!("Dual-Glaive execution failed: {error:?}"))?;

    println!("ILLIDAN / DUAL-GLAIVE");
    println!("equation: f(x) = {} (mod {}^{})", args.target, args.prime, args.precision);
    println!("coefficients (ascending degree): {:?}", args.coefficients);
    println!("modulus: {}", report.modulus);
    println!("roots: {:?}", report.roots);
    println!("root_count: {}", report.roots.len());
    println!("nodes_visited: {}", report.nodes_visited);
    println!();
    println!("LEVELS");
    println!("precision,parent_shards,tested_digits,rejected_digits,surviving_shards,max_children");
    for level in &report.levels {
        println!(
            "{},{},{},{},{},{}",
            level.precision,
            level.parent_shards,
            level.tested_digits,
            level.rejected_digits,
            level.surviving_shards,
            level.maximum_children_per_parent
        );
    }
    println!();
    println!("CYCLE");
    for transition in &report.transitions {
        println!(
            "level={} {:?} -> {:?}",
            transition.level, transition.from, transition.to
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut arguments = env::args().skip(1);
    let Some(command) = arguments.next() else {
        eprintln!("{}", usage());
        return ExitCode::from(2);
    };

    if command == "--help" || command == "help" {
        print!("{}", usage());
        return ExitCode::SUCCESS;
    }
    if command != "solve" {
        eprintln!("unknown command: {command}\n\n{}", usage());
        return ExitCode::from(2);
    }

    let raw: Vec<String> = arguments.collect();
    if raw.iter().any(|argument| argument == "--help") {
        print!("{}", usage());
        return ExitCode::SUCCESS;
    }

    match parse_args(raw).and_then(run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_string()).collect()
    }

    #[test]
    fn parses_signed_coefficients_and_explicit_limits() {
        let parsed = parse_args(values(&[
            "--coeff=-5,1",
            "--target=-2",
            "--prime=3",
            "--precision=4",
            "--max-nodes=500",
            "--max-candidates=40",
        ]))
        .unwrap();

        assert_eq!(
            parsed,
            Args {
                coefficients: vec![-5, 1],
                target: -2,
                prime: 3,
                precision: 4,
                max_nodes: 500,
                max_candidates: 40,
            }
        );
    }

    #[test]
    fn rejects_missing_required_arguments() {
        assert_eq!(
            parse_args(values(&["--coeff=1,2", "--prime=2"])),
            Err("missing --precision".into())
        );
    }

    #[test]
    fn rejects_unknown_and_duplicate_options() {
        assert_eq!(
            parse_args(values(&[
                "--coeff=1",
                "--coeff=2",
                "--prime=2",
                "--precision=3"
            ])),
            Err("--coeff may only be supplied once".into())
        );
        assert_eq!(
            parse_args(values(&[
                "--coeff=1",
                "--prime=2",
                "--precision=3",
                "--mystery=1"
            ])),
            Err("unknown option: --mystery".into())
        );
    }
}
