use illidan_math::engine::{execute, IllidanConfig, IllidanError};
use illidan_math::lifting::exhaustive_roots;
use illidan_math::null_byte::NullByteTree;
use std::env;
use std::process::ExitCode;

fn usage() -> &'static str {
    "Illidan — Null-Byte Core, Dual-Glaive + Black Temple execution engine

USAGE:
  illidan null-core [--prime=2 --depth=8 --max-nodes=100000]
  illidan solve [--name=value ...]

POLYNOMIAL:
  --coeff=-5,1             Ascending degree: -5 + 1*x
  --target=0               Right-hand side (default: 0)
  --prime=2                Prime base (default: 2)
  --precision=12           Solve modulo prime^precision (default: 12)

LIFT BUDGETS:
  --max-nodes=10000000     Maximum polynomial evaluations
  --max-candidates=1000000 Maximum live residue shards
  --compare-exhaustive=true Compare exact roots with exhaustive enumeration
  --baseline-max-nodes=10000000 Maximum exhaustive baseline evaluations

BLACK TEMPLE:
  --trial=1                Trial number; trial 4 enters Kil'jaeden Judge
  --mastery-verified=false Explicit external mastery result for Judge
  --inversion-depth=1      Inversion depth supplied to escalation
  --shard-complexity=1     Shard complexity supplied to escalation
  --global-budget=10000    Gurtogg global allocation budget
  --per-shard-cap=1000     Gurtogg per-shard allocation cap
  --branch-budget=10000    Illidari Council compute-cost budget
  --max-search-states=100000 Bounded Pareto frontier size
  --active-subsystems=7    M'uru active subsystem count
  --expect-features=1,2    Optional expected feature identifiers
  --observed-features=2,3  Optional observed feature identifiers
  --sequence=1,4,9,16      Optional Akama finite-difference sequence
  --max-sequence-degree=4  Maximum candidate polynomial degree

  --help                   Show this help

EXAMPLE:
  illidan solve --coeff=-5,1 --target=0 --prime=2 --precision=12
  illidan solve --coeff=-5,1 --prime=2 --precision=12 --compare-exhaustive=true
  illidan solve --trial=4 --mastery-verified=true --sequence=1,4,9,16
"
}

#[derive(Debug)]
struct CliArgs {
    config: IllidanConfig,
    compare_exhaustive: bool,
    baseline_max_nodes: u64,
}

fn parse_value<T: std::str::FromStr>(name: &str, value: &str) -> Result<T, String> {
    value
        .parse::<T>()
        .map_err(|_| format!("invalid value for {name}: {value}"))
}

fn parse_list<T: std::str::FromStr>(name: &str, value: &str) -> Result<Vec<T>, String> {
    if value.is_empty() {
        return Err(format!("{name} must not be empty"));
    }
    value
        .split(',')
        .map(|part| parse_value(name, part.trim()))
        .collect()
}

fn parse_args<I>(arguments: I) -> Result<CliArgs, String>
where
    I: IntoIterator<Item = String>,
{
    let mut config = IllidanConfig::default();
    let mut compare_exhaustive = false;
    let mut baseline_max_nodes = 10_000_000_u64;
    let mut seen = std::collections::BTreeSet::new();

    for argument in arguments {
        let (name, value) = argument
            .split_once('=')
            .ok_or_else(|| format!("expected --name=value, received: {argument}"))?;
        if !seen.insert(name.to_string()) {
            return Err(format!("{name} may only be supplied once"));
        }

        match name {
            "--coeff" => config.coefficients = parse_list(name, value)?,
            "--target" => config.target = parse_value(name, value)?,
            "--prime" => config.prime = parse_value(name, value)?,
            "--precision" => config.precision = parse_value(name, value)?,
            "--max-nodes" => config.lift.max_nodes = parse_value(name, value)?,
            "--max-candidates" => config.lift.max_candidates = parse_value(name, value)?,
            "--compare-exhaustive" => compare_exhaustive = parse_value(name, value)?,
            "--baseline-max-nodes" => baseline_max_nodes = parse_value(name, value)?,
            "--trial" => config.trial = parse_value(name, value)?,
            "--mastery-verified" => config.mastery_verified = parse_value(name, value)?,
            "--inversion-depth" => config.inversion_depth = parse_value(name, value)?,
            "--shard-complexity" => config.shard_complexity = parse_value(name, value)?,
            "--global-budget" => config.global_budget = parse_value(name, value)?,
            "--per-shard-cap" => config.per_shard_cap = parse_value(name, value)?,
            "--branch-budget" => config.branch_budget = parse_value(name, value)?,
            "--max-search-states" => config.max_search_states = parse_value(name, value)?,
            "--active-subsystems" => config.active_subsystems = parse_value(name, value)?,
            "--expect-features" => config.expected_features = parse_list(name, value)?,
            "--observed-features" => config.observed_features = parse_list(name, value)?,
            "--sequence" => config.sequence = Some(parse_list(name, value)?),
            "--max-sequence-degree" => config.max_sequence_degree = parse_value(name, value)?,
            _ => return Err(format!("unknown option: {name}")),
        }
    }

    Ok(CliArgs {
        config,
        compare_exhaustive,
        baseline_max_nodes,
    })
}

fn run(args: CliArgs) -> Result<(), String> {
    let config = args.config;
    let report = execute(config.clone()).map_err(|error| match error {
        IllidanError::Lift(error) => format!("Dual-Glaive lifting failed: {error:?}"),
        IllidanError::Raid(error) => format!("Black Temple trial failed: {error:?}"),
    })?;

    println!("ILLIDAN / BLACK TEMPLE");
    println!(
        "equation: f(x) = {} (mod {}^{})",
        config.target, config.prime, config.precision
    );
    println!("coefficients (ascending degree): {:?}", config.coefficients);
    println!("modulus: {}", report.lifting.modulus);
    println!("roots: {:?}", report.lifting.roots);
    println!("root_count: {}", report.lifting.roots.len());
    println!("lift_nodes_visited: {}", report.lifting.nodes_visited);
    println!("lift_polynomial_evaluations: {}", report.lifting.polynomial_evaluations);

    if args.compare_exhaustive {
        let baseline = exhaustive_roots(
            &config.coefficients,
            config.target,
            config.prime,
            config.precision,
            args.baseline_max_nodes,
        )
        .map_err(|error| format!("exhaustive baseline failed: {error:?}"))?;
        let roots_match = baseline == report.lifting.roots;
        println!();
        println!("EXHAUSTIVE BASELINE");
        println!("candidate_space: {}", report.lifting.modulus);
        println!("baseline_polynomial_evaluations: {}", report.lifting.modulus);
        println!("dual_glaive_polynomial_evaluations: {}", report.lifting.polynomial_evaluations);
        let evaluation_ratio = report.lifting.modulus as f64
            / report.lifting.polynomial_evaluations.max(1) as f64;
        println!("baseline_to_dual_glaive_evaluation_count_ratio: {evaluation_ratio:.3}x");
        println!("roots_match: {roots_match}");
        if !roots_match {
            return Err("Dual-Glaive roots differ from exhaustive reference".into());
        }
    }

    println!();
    println!("DUAL-GLAIVE LEVELS");
    println!("precision,parent_shards,tested_digits,rejected_digits,surviving_shards,max_children");
    for level in &report.lifting.levels {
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
    println!("KIL'JAEDEN");
    println!("trial: {}", report.raid.threat.trial);
    println!("stage: {:?}", report.raid.threat.stage);
    println!("difficulty: {:.6}", report.raid.threat.difficulty);
    println!("directives: {:?}", report.raid.directives);

    println!();
    println!("GURTOGG / OVERCHARGE ALLOCATION");
    for allocation in &report.raid.resource_allocations {
        println!(
            "shard={} score={} allocated={}",
            allocation.shard_id, allocation.score, allocation.allocated
        );
    }

    println!();
    println!("TERON / INDEPENDENT VERIFICATION");
    println!("accepted: {:?}", report.raid.shard_validation.accepted.iter().map(|shard| shard.id).collect::<Vec<_>>());
    println!("rejected: {:?}", report.raid.shard_validation.rejected.iter().map(|shard| shard.shard.id).collect::<Vec<_>>());

    println!();
    println!("RELIQUARY / DEPENDENCY ORDER");
    println!("{:?}", report.raid.dependency_order);

    println!();
    println!("MOTHER SHAHRAZ / ANTI-FEATURES");
    println!("missing: {:?}", report.raid.anti_features.missing);
    println!("unexpected: {:?}", report.raid.anti_features.unexpected);

    println!();
    println!("ILLIDARI COUNCIL / BRANCH SELECTION");
    println!("selected: {:?}", report.raid.branch_selection.selected_ids);
    println!("score: {}", report.raid.branch_selection.total_score);
    println!("cost: {}", report.raid.branch_selection.total_cost);

    println!();
    println!("AKAMA / PATTERN RECONSTRUCTION");
    match report.raid.sequence_prediction {
        Some(prediction) => {
            println!("candidate_next_value: {}", prediction.next_value);
            println!("candidate_degree: {}", prediction.degree);
            println!("status: candidate only; generating rule is not proven");
        }
        None => println!("status: not requested"),
    }

    println!();
    println!("M'URU / METAMORPHIC AMPLIFICATION");
    println!("difficulty_multiplier: {:.6}", report.raid.muru.difficulty_multiplier);
    println!("overcharge_budget: {}", report.raid.muru.overcharge_budget);
    println!("inversion_depth_bonus: {}", report.raid.muru.inversion_depth_bonus);

    println!();
    println!("CYCLE TRACE");
    for transition in &report.lifting.transitions {
        println!(
            "level={} {:?} -> {:?}",
            transition.level, transition.from, transition.to
        );
    }
    println!("result: BLACK_TEMPLE_TRIAL_COMPLETE");
    Ok(())
}


fn run_null_core<I>(arguments: I) -> Result<(), String>
where
    I: IntoIterator<Item = String>,
{
    let mut prime = 2_u64;
    let mut depth = 8_u32;
    let mut max_nodes = 100_000_u64;
    let mut seen = std::collections::BTreeSet::new();

    for argument in arguments {
        let (name, value) = argument
            .split_once('=')
            .ok_or_else(|| format!("expected --name=value, received: {argument}"))?;
        if !seen.insert(name.to_string()) {
            return Err(format!("{name} may only be supplied once"));
        }
        match name {
            "--prime" => prime = parse_value(name, value)?,
            "--depth" => depth = parse_value(name, value)?,
            "--max-nodes" => max_nodes = parse_value(name, value)?,
            _ => return Err(format!("unknown null-core option: {name}")),
        }
    }

    let tree = NullByteTree::expand(prime, depth, max_nodes)
        .map_err(|error| format!("Null-Byte Core rejected expansion: {error:?}"))?;
    let shards = tree.left_glaive();
    let reconstructed = tree.right_glaive(&shards)
        .map_err(|error| format!("Right Glaive reconstruction failed: {error:?}"))?;

    println!("THE BETRAYER / NULL-BYTE CORE");
    println!("origin: 0x{:02x}", tree.root);
    println!("prime: {}", tree.prime);
    println!("depth: {}", tree.depth);
    println!("node_count: {}", tree.nodes.len());
    println!("leaf_count: {}", reconstructed.len());
    println!("leaf_modulus: {}", tree.nodes.last().map(|node| node.modulus).unwrap_or(1));
    println!("left_glaive_shards: {}", shards.len());
    println!("right_glaive_verified: true");
    println!("residue_shell: {:?}", reconstructed);
    println!("result: NULL_BYTE_CORE_RECONSTRUCTED");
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
    if command == "null-core" {
        let raw: Vec<String> = arguments.collect();
        if raw.iter().any(|argument| argument == "--help") {
            print!("Null-Byte Core options: --prime=2 --depth=8 --max-nodes=100000\\n");
            return ExitCode::SUCCESS;
        }
        return match run_null_core(raw) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if command != "solve" {
        eprintln!("unknown command: {command}\\n\\n{}", usage());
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
    fn parses_solver_and_black_temple_configuration() {
        let parsed = parse_args(values(&[
            "--coeff=-5,1",
            "--target=-2",
            "--prime=3",
            "--precision=4",
            "--trial=4",
            "--mastery-verified=true",
            "--expect-features=1,2",
            "--observed-features=2,3",
            "--sequence=1,4,9,16",
            "--compare-exhaustive=true",
            "--baseline-max-nodes=5000",
        ]))
        .unwrap();

        assert_eq!(parsed.config.coefficients, vec![-5, 1]);
        assert_eq!(parsed.config.target, -2);
        assert_eq!(parsed.config.prime, 3);
        assert_eq!(parsed.config.precision, 4);
        assert_eq!(parsed.config.trial, 4);
        assert!(parsed.config.mastery_verified);
        assert_eq!(parsed.config.expected_features, vec![1, 2]);
        assert_eq!(parsed.config.observed_features, vec![2, 3]);
        assert_eq!(parsed.config.sequence, Some(vec![1, 4, 9, 16]));
        assert!(parsed.compare_exhaustive);
        assert_eq!(parsed.baseline_max_nodes, 5_000);
    }

    #[test]
    fn rejects_unknown_duplicate_and_malformed_options() {
        assert_eq!(
            parse_args(values(&["--coeff=1", "--coeff=2"])).unwrap_err(),
            "--coeff may only be supplied once"
        );
        assert_eq!(
            parse_args(values(&["--mystery=1"])).unwrap_err(),
            "unknown option: --mystery"
        );
        assert!(parse_args(values(&["--coeff=1,broken"])).is_err());
    }

    #[test]
    fn default_cli_configuration_is_the_documented_linear_trial() {
        let parsed = parse_args(Vec::<String>::new()).unwrap();
        assert_eq!(parsed.config.coefficients, vec![-5, 1]);
        assert_eq!(parsed.config.prime, 2);
        assert_eq!(parsed.config.precision, 12);
        assert_eq!(parsed.config.trial, 1);
        assert!(!parsed.compare_exhaustive);
    }
}
