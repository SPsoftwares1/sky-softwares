//! End-to-end Illidan execution: finite p-adic lifting followed by the Black Temple raid.
use crate::lifting::{solve_congruence, LiftConfig, LiftError, LiftReport};
use std::collections::BTreeSet;

use crate::raid::{
    run_black_temple_trial, BlackTempleReport, BlackTempleTrial, BranchOption,
    DependencyShard, EscalationPolicy, OverchargePolicy, RaidError, SignalShard, MuruPolicy,
};

#[derive(Debug, Clone, PartialEq)]
pub struct IllidanConfig {
    pub coefficients: Vec<i128>,
    pub target: i128,
    pub prime: u64,
    pub precision: u32,
    pub lift: LiftConfig,
    pub trial: u32,
    pub inversion_depth: u32,
    pub shard_complexity: u32,
    pub global_budget: u64,
    pub per_shard_cap: u64,
    pub branch_budget: u64,
    pub max_search_states: usize,
    pub active_subsystems: u32,
    pub mastery_verified: bool,
    pub expected_features: Vec<u64>,
    pub observed_features: Vec<u64>,
    pub sequence: Option<Vec<i128>>,
    pub max_sequence_degree: u32,
    pub escalation: EscalationPolicy,
    pub overcharge: OverchargePolicy,
    pub muru: MuruPolicy,
}

impl Default for IllidanConfig {
    fn default() -> Self {
        Self {
            coefficients: vec![-5, 1],
            target: 0,
            prime: 2,
            precision: 12,
            lift: LiftConfig::default(),
            trial: 1,
            inversion_depth: 1,
            shard_complexity: 1,
            global_budget: 10_000,
            per_shard_cap: 1_000,
            branch_budget: 10_000,
            max_search_states: 100_000,
            active_subsystems: 7,
            mastery_verified: false,
            expected_features: Vec::new(),
            observed_features: Vec::new(),
            sequence: None,
            max_sequence_degree: 4,
            escalation: EscalationPolicy::default(),
            overcharge: OverchargePolicy::default(),
            muru: MuruPolicy::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IllidanReport {
    pub lifting: LiftReport,
    pub raid: BlackTempleReport<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IllidanError {
    Lift(LiftError),
    Raid(RaidError),
}

/// Executes the Dual-Glaive solver, then sends its verified residue shards
/// through the Black Temple subsystem chain. Root scores are deterministic
/// scheduling weights, not probabilities or correctness confidence.
pub fn execute(config: IllidanConfig) -> Result<IllidanReport, IllidanError> {
    let lifting = solve_congruence(
        &config.coefficients,
        config.target,
        config.prime,
        config.precision,
        config.lift,
    )
    .map_err(IllidanError::Lift)?;

    let shards: Vec<SignalShard<u64>> = lifting
        .shards
        .iter()
        .map(|shard| SignalShard {
            id: shard.residue,
            score: u64::from(shard.precision)
                .saturating_add(shard.accepted_digit)
                .saturating_add(1),
            payload: shard.residue,
            lineage: vec![shard.parent_residue],
        })
        .collect();

    let root_ids: BTreeSet<u64> = lifting.roots.iter().copied().collect();
    let dependencies = lifting
        .shards
        .iter()
        .map(|shard| {
            let parent_is_verified_root = shard.parent_residue != shard.residue
                && root_ids.contains(&shard.parent_residue);
            DependencyShard {
                id: shard.residue,
                dependencies: if parent_is_verified_root {
                    vec![shard.parent_residue]
                } else {
                    Vec::new()
                },
            }
        })
        .collect();

    let branch_options: Vec<BranchOption> = lifting
        .shards
        .iter()
        .map(|shard| BranchOption {
            id: shard.residue,
            score: u64::from(shard.precision)
                .saturating_add(shard.accepted_digit)
                .saturating_add(1),
            cost: shard.accepted_digit.saturating_add(1),
        })
        .collect();

    let trial = BlackTempleTrial {
        trial: config.trial,
        inversion_depth: config.inversion_depth,
        shard_complexity: config.shard_complexity,
        global_budget: config.global_budget,
        per_shard_cap: config.per_shard_cap,
        overcharge_policy: config.overcharge,
        shards,
        dependencies,
        expected_features: config.expected_features,
        observed_features: config.observed_features,
        branch_options,
        branch_budget: config.branch_budget,
        max_search_states: config.max_search_states,
        active_subsystems: config.active_subsystems,
        mastery_verified: config.mastery_verified,
        sequence: config.sequence,
        max_sequence_degree: config.max_sequence_degree,
    };

    let raid = run_black_temple_trial(
        trial,
        config.escalation,
        config.muru,
        |residue| {
            // Independent reconstruction check against the original polynomial.
            let modulus = lifting.modulus as u128;
            let mut value = 0_u128;
            for coefficient in config.coefficients.iter().rev() {
                let normalized = coefficient.rem_euclid(modulus as i128) as u128;
                value = (value * (*residue as u128) + normalized) % modulus;
            }
            value == config.target.rem_euclid(modulus as i128) as u128
        },
    )
    .map_err(IllidanError::Raid)?;

    Ok(IllidanReport { lifting, raid })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_cycle_lifts_then_runs_black_temple_subsystems() {
        let config = IllidanConfig {
            coefficients: vec![-5, 1],
            target: 0,
            prime: 2,
            precision: 12,
            lift: LiftConfig {
                max_nodes: 1_000,
                max_candidates: 32,
            },
            trial: 3,
            inversion_depth: 2,
            shard_complexity: 1,
            global_budget: 100,
            per_shard_cap: 100,
            branch_budget: 10,
            max_search_states: 64,
            active_subsystems: 7,
            mastery_verified: false,
            expected_features: vec![5],
            observed_features: vec![5, 6],
            sequence: Some(vec![1, 4, 9, 16]),
            max_sequence_degree: 2,
            ..IllidanConfig::default()
        };

        let report = execute(config).unwrap();
        assert_eq!(report.lifting.roots, vec![5]);
        assert_eq!(report.lifting.nodes_visited, 24);
        assert_eq!(report.raid.shard_validation.accepted.len(), 1);
        assert_eq!(report.raid.dependency_order, vec![5]);
        assert_eq!(report.raid.anti_features.unexpected, vec![6]);
        assert_eq!(report.raid.sequence_prediction.unwrap().next_value, 25);
    }

    #[test]
    fn singular_root_families_preserve_verified_parent_dependencies() {
        let config = IllidanConfig {
            coefficients: vec![0, 0, 1],
            target: 0,
            prime: 2,
            precision: 6,
            lift: LiftConfig {
                max_nodes: 10_000,
                max_candidates: 128,
            },
            trial: 3,
            global_budget: 1_000,
            per_shard_cap: 100,
            branch_budget: 100,
            ..IllidanConfig::default()
        };

        let report = execute(config).unwrap();
        assert_eq!(report.lifting.roots, vec![0, 8, 16, 24, 32, 40, 48, 56]);
        assert_eq!(report.raid.dependency_order, report.lifting.roots);
    }

    #[test]
    fn judge_trial_fails_closed_without_mastery_evidence() {
        let config = IllidanConfig {
            trial: 4,
            mastery_verified: false,
            ..IllidanConfig::default()
        };
        assert_eq!(
            execute(config),
            Err(IllidanError::Raid(RaidError::MasteryGateFailed))
        );
    }

    #[test]
    fn judge_trial_runs_when_external_mastery_flag_is_explicit() {
        let config = IllidanConfig {
            trial: 4,
            mastery_verified: true,
            ..IllidanConfig::default()
        };
        assert!(execute(config).is_ok());
    }
}
