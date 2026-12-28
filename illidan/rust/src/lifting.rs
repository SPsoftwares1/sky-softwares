//! Illidan's finite-precision Dual-Glaive congruence solver.
//!
//! Left Glaive expands a residue shard by one base-p digit and removes branches
//! whose anti-feature (the modular residual from the target) is nonzero.
//! Right Glaive independently reconstructs and verifies every retained branch.
//! This is finite Hensel-style lifting; singular roots are handled by exhaustive
//! digit expansion rather than by assuming a nonzero derivative.

use crate::is_prime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiftError {
    InvalidBase,
    NonPrimeBase,
    EmptyPolynomial,
    PrecisionOverflow,
    NodeBudgetExceeded,
    CandidateBudgetExceeded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiftConfig {
    /// Maximum number of polynomial evaluations across both glaives.
    pub max_nodes: u64,
    /// Maximum number of surviving residue classes at any precision.
    pub max_candidates: usize,
}

impl Default for LiftConfig {
    fn default() -> Self {
        Self {
            max_nodes: 10_000_000,
            max_candidates: 1_000_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleState {
    Idle,
    InversionPrep,
    Devour,
    OverchargeSchedule,
    Reconstruct,
    AscendEvaluate,
    Metamorphose,
    Lockdown,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transition {
    pub level: u32,
    pub from: CycleState,
    pub to: CycleState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shard {
    /// Representative in [0, modulus).
    pub residue: u64,
    pub modulus: u64,
    pub precision: u32,
    /// Parent representative modulo the previous precision.
    pub parent_residue: u64,
    /// Newly reconstructed base-p digit.
    pub accepted_digit: u64,
    /// Capped p-adic valuation of f(residue)-target.
    pub defect_order: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelStats {
    pub precision: u32,
    pub parent_shards: u64,
    pub tested_digits: u64,
    pub rejected_digits: u64,
    pub surviving_shards: u64,
    pub maximum_children_per_parent: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiftReport {
    pub modulus: u64,
    pub precision: u32,
    pub roots: Vec<u64>,
    pub shards: Vec<Shard>,
    pub levels: Vec<LevelStats>,
    pub transitions: Vec<Transition>,
    /// Candidate residue nodes explored by the Left Glaive.
    pub nodes_visited: u64,
    /// Polynomial evaluations performed by both glaives.
    pub polynomial_evaluations: u64,
}

fn polynomial_mod(coefficients: &[i128], x: u64, modulus: u64) -> u64 {
    let m = modulus as u128;
    let x = x as u128;
    let mut value = 0_u128;
    for coefficient in coefficients.iter().rev() {
        let coefficient = coefficient.rem_euclid(modulus as i128) as u128;
        value = (value * x + coefficient) % m;
    }
    value as u64
}

/// Right Glaive reconstruction using an independent power-sum evaluator.
///
/// Unlike Left Glaive's Horner evaluation, this computes each coefficient
/// against an incrementally generated power of x. Keeping the algorithms
/// structurally distinct makes the reconstruction check capable of detecting
/// defects in the candidate-generation evaluator.
pub(crate) fn right_glaive_reconstruct(
    coefficients: &[i128],
    x: u64,
    modulus: u64,
) -> u64 {
    let modulus = modulus as u128;
    let x = x as u128 % modulus;
    let mut power = 1_u128;
    let mut value = 0_u128;

    for &coefficient in coefficients {
        let coefficient = coefficient.rem_euclid(modulus as i128) as u128;
        value = (value + coefficient * power) % modulus;
        power = (power * x) % modulus;
    }

    value as u64
}

fn defect_order(residual: u64, p: u64, precision: u32) -> u32 {
    if residual == 0 {
        return precision;
    }
    let mut value = residual;
    let mut order = 0;
    while order < precision && value % p == 0 {
        value /= p;
        order += 1;
    }
    order
}

fn increment_nodes_visited(nodes_visited: &mut u64) -> Result<(), LiftError> {
    *nodes_visited = nodes_visited
        .checked_add(1)
        .ok_or(LiftError::NodeBudgetExceeded)?;
    Ok(())
}

fn transition(
    transitions: &mut Vec<Transition>,
    level: u32,
    from: CycleState,
    to: CycleState,
) {
    transitions.push(Transition { level, from, to });
}

/// Solves f(x) = target modulo p^precision using residue-class lifting.
///
/// The algorithm starts with roots modulo p, then expands each surviving
/// residue class into its p possible next digits. Left Glaive rejects digits
/// whose modular residual is nonzero; Right Glaive independently verifies
/// every retained class. It does not assume simple roots, so repeated and
/// singular roots remain correct.
///
/// A resource limit returns an error rather than a partial result that could
/// be mistaken for a complete solution set.
pub fn solve_congruence(
    coefficients: &[i128],
    target: i128,
    p: u64,
    precision: u32,
    config: LiftConfig,
) -> Result<LiftReport, LiftError> {
    if coefficients.is_empty() {
        return Err(LiftError::EmptyPolynomial);
    }
    if p < 2 {
        return Err(LiftError::InvalidBase);
    }
    if !is_prime(p) {
        return Err(LiftError::NonPrimeBase);
    }

    let mut modulus = 1_u64;
    let mut frontier = vec![0_u64];
    let mut final_shards = Vec::new();
    let mut levels = Vec::new();
    let mut transitions = Vec::new();
    let mut nodes_visited = 0_u64;
    let mut polynomial_evaluations = 0_u64;

    transition(&mut transitions, 0, CycleState::Idle, CycleState::InversionPrep);

    if precision == 0 {
        if frontier.len() > config.max_candidates {
            return Err(LiftError::CandidateBudgetExceeded);
        }
        transition(&mut transitions, 0, CycleState::InversionPrep, CycleState::Complete);
        return Ok(LiftReport {
            modulus: 1,
            precision: 0,
            roots: frontier,
            shards: vec![Shard {
                residue: 0,
                modulus: 1,
                precision: 0,
                parent_residue: 0,
                accepted_digit: 0,
                defect_order: 0,
            }],
            levels,
            transitions,
            nodes_visited,
            polynomial_evaluations: 0,
        });
    }

    for level in 1..=precision {
        transition(&mut transitions, level, CycleState::InversionPrep, CycleState::Devour);
        transition(&mut transitions, level, CycleState::Devour, CycleState::OverchargeSchedule);

        let nodes_at_level_start = nodes_visited;
        let next_modulus = modulus
            .checked_mul(p)
            .ok_or(LiftError::PrecisionOverflow)?;
        let target_residue = target.rem_euclid(next_modulus as i128) as u64;
        let mut next_frontier = Vec::new();
        let mut next_shards = Vec::new();
        let mut rejected_digits = 0_u64;
        let mut maximum_children = 0_u64;

        transition(
            &mut transitions,
            level,
            CycleState::OverchargeSchedule,
            CycleState::Reconstruct,
        );

        for &parent in &frontier {
            let mut children_for_parent = 0_u64;
            for digit in 0..p {
                let candidate = parent
                    .checked_add(digit.checked_mul(modulus).ok_or(LiftError::PrecisionOverflow)?)
                    .ok_or(LiftError::PrecisionOverflow)?;
                increment_nodes_visited(&mut nodes_visited)?;

                // Left Glaive: the anti-feature is the exact modular residual.
                if polynomial_evaluations >= config.max_nodes {
                    return Err(LiftError::NodeBudgetExceeded);
                }
                polynomial_evaluations += 1;
                let observed = polynomial_mod(coefficients, candidate, next_modulus);
                let residual = ((observed as u128 + next_modulus as u128
                    - target_residue as u128)
                    % next_modulus as u128) as u64;
                if residual != 0 {
                    rejected_digits += 1;
                    continue;
                }

                // Right Glaive: reconstruct the value and independently verify.
                if polynomial_evaluations >= config.max_nodes {
                    return Err(LiftError::NodeBudgetExceeded);
                }
                polynomial_evaluations += 1;
                let reconstructed =
                    right_glaive_reconstruct(coefficients, candidate, next_modulus);
                if reconstructed != target_residue {
                    rejected_digits += 1;
                    continue;
                }

                children_for_parent += 1;
                if next_frontier.len() >= config.max_candidates {
                    return Err(LiftError::CandidateBudgetExceeded);
                }
                next_frontier.push(candidate);
                next_shards.push(Shard {
                    residue: candidate,
                    modulus: next_modulus,
                    precision: level,
                    parent_residue: parent,
                    accepted_digit: digit,
                    defect_order: defect_order(residual, p, level),
                });
            }
            maximum_children = maximum_children.max(children_for_parent);
        }

        let tested_digits = nodes_visited - nodes_at_level_start;
        levels.push(LevelStats {
            precision: level,
            parent_shards: frontier.len() as u64,
            tested_digits,
            rejected_digits,
            surviving_shards: next_frontier.len() as u64,
            maximum_children_per_parent: maximum_children,
        });
        transition(
            &mut transitions,
            level,
            CycleState::Reconstruct,
            CycleState::AscendEvaluate,
        );

        next_frontier.sort_unstable();
        next_shards.sort_unstable_by_key(|shard| shard.residue);
        frontier = next_frontier;
        modulus = next_modulus;
        final_shards = next_shards;

        if level < precision {
            transition(
                &mut transitions,
                level,
                CycleState::AscendEvaluate,
                CycleState::Metamorphose,
            );
            transition(
                &mut transitions,
                level + 1,
                CycleState::Metamorphose,
                CycleState::InversionPrep,
            );
        } else {
            transition(
                &mut transitions,
                level,
                CycleState::AscendEvaluate,
                CycleState::Complete,
            );
        }
    }

    Ok(LiftReport {
        modulus,
        precision,
        roots: frontier,
        shards: final_shards,
        levels,
        transitions,
        nodes_visited,
        polynomial_evaluations,
    })
}

/// Exhaustive reference implementation used to verify the lifting algorithm.
///
/// It is intentionally bounded and should be used as a correctness baseline,
/// not as the production search path.
pub fn exhaustive_roots(
    coefficients: &[i128],
    target: i128,
    p: u64,
    precision: u32,
    max_nodes: u64,
) -> Result<Vec<u64>, LiftError> {
    if coefficients.is_empty() {
        return Err(LiftError::EmptyPolynomial);
    }
    if p < 2 {
        return Err(LiftError::InvalidBase);
    }
    if !is_prime(p) {
        return Err(LiftError::NonPrimeBase);
    }

    let mut modulus = 1_u64;
    for _ in 0..precision {
        modulus = modulus.checked_mul(p).ok_or(LiftError::PrecisionOverflow)?;
    }
    if modulus > max_nodes {
        return Err(LiftError::NodeBudgetExceeded);
    }
    let target_residue = target.rem_euclid(modulus as i128) as u64;
    let mut roots = Vec::new();
    for x in 0..modulus {
        if polynomial_mod(coefficients, x, modulus) == target_residue {
            roots.push(x);
        }
    }
    Ok(roots)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_visit_counter_overflow_fails_closed_without_wrapping() {
        let mut nodes_visited = u64::MAX;
        assert_eq!(
            increment_nodes_visited(&mut nodes_visited),
            Err(LiftError::NodeBudgetExceeded)
        );
        assert_eq!(nodes_visited, u64::MAX);
    }

    #[test]
    fn right_glaive_power_sum_matches_left_glaive_horner_across_signed_polynomials() {
        let polynomials: &[&[i128]] = &[
            &[0],
            &[1, -1],
            &[-5, 1],
            &[3, -7, 2],
            &[i128::MIN, i128::MAX, -11, 5],
        ];

        for modulus in [2_u64, 3, 8, 27, 125, 256, 6_561] {
            for coefficients in polynomials {
                for x in 0..modulus.min(64) {
                    assert_eq!(
                        right_glaive_reconstruct(coefficients, x, modulus),
                        polynomial_mod(coefficients, x, modulus),
                        "modulus={modulus}, x={x}, coefficients={coefficients:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn lifts_a_linear_root_without_scanning_the_full_domain() {
        let config = LiftConfig {
            max_nodes: 1_000,
            max_candidates: 32,
        };
        let report = solve_congruence(&[-5, 1], 0, 2, 12, config).unwrap();
        assert_eq!(report.modulus, 4_096);
        assert_eq!(report.roots, vec![5]);
        assert_eq!(report.nodes_visited, 24);
        assert_eq!(report.polynomial_evaluations, 36);
        assert_eq!(
            exhaustive_roots(&[-5, 1], 0, 2, 12, 4_096).unwrap(),
            report.roots
        );
    }

    #[test]
    fn zero_candidate_budget_rejects_the_precision_zero_root() {
        let result = solve_congruence(
            &[1],
            0,
            2,
            0,
            LiftConfig {
                max_nodes: 0,
                max_candidates: 0,
            },
        );
        assert_eq!(result, Err(LiftError::CandidateBudgetExceeded));
    }

    #[test]
    fn zero_candidate_budget_allows_an_empty_positive_precision_solution_set() {
        let result = solve_congruence(
            &[1],
            0,
            2,
            1,
            LiftConfig {
                max_nodes: 2,
                max_candidates: 0,
            },
        );
        assert_eq!(result.unwrap().roots, Vec::<u64>::new());
    }

    #[test]
    fn lifting_matches_exhaustive_reference_across_small_polynomial_families() {
        let polynomials: &[&[i128]] = &[
            &[0, 1],
            &[-1, 1],
            &[1, 0, 1],
            &[0, 0, 1],
            &[2, -3, 1],
        ];
        let targets = [-2_i128, 0, 1, 5];

        for prime in [2_u64, 3, 5] {
            for precision in 0..=4 {
                for coefficients in polynomials {
                    for target in targets {
                        let config = LiftConfig {
                            max_nodes: 100_000,
                            max_candidates: 100_000,
                        };
                        let lifted = solve_congruence(
                            coefficients,
                            target,
                            prime,
                            precision,
                            config,
                        )
                        .unwrap();
                        let exhaustive = exhaustive_roots(
                            coefficients,
                            target,
                            prime,
                            precision,
                            100_000,
                        )
                        .unwrap();
                        assert_eq!(
                            lifted.roots,
                            exhaustive,
                            "prime={prime}, precision={precision}, coefficients={coefficients:?}, target={target}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn singular_roots_are_not_lost_by_derivative_assumptions() {
        let report = solve_congruence(
            &[0, 0, 1],
            0,
            2,
            6,
            LiftConfig {
                max_nodes: 10_000,
                max_candidates: 128,
            },
        )
        .unwrap();
        assert_eq!(report.roots, vec![0, 8, 16, 24, 32, 40, 48, 56]);
    }

    #[test]
    fn negative_coefficients_and_targets_are_normalized() {
        let report = solve_congruence(
            &[-1, 1],
            -1,
            3,
            4,
            LiftConfig {
                max_nodes: 1_000,
                max_candidates: 32,
            },
        )
        .unwrap();
        assert_eq!(report.roots, vec![0]);
        assert_eq!(report.modulus, 81);
    }

    #[test]
    fn kiljaeden_budget_pressure_fails_closed() {
        let result = solve_congruence(
            &[0, 0, 1],
            0,
            2,
            8,
            LiftConfig {
                max_nodes: 4,
                max_candidates: 64,
            },
        );
        assert_eq!(result, Err(LiftError::NodeBudgetExceeded));
    }

    #[test]
    fn adversarial_false_candidates_fail_right_glaive_verification() {
        let coefficients = &[-5_i128, 1];
        let modulus = 256_u64;
        let target = 0_i128;
        let false_candidate = 6_u64;
        let target_residue = target.rem_euclid(modulus as i128) as u64;
        assert_ne!(
            polynomial_mod(coefficients, false_candidate, modulus),
            target_residue
        );

        let report = solve_congruence(
            coefficients,
            target,
            2,
            8,
            LiftConfig {
                max_nodes: 1_000,
                max_candidates: 32,
            },
        )
        .unwrap();
        assert!(!report.roots.contains(&false_candidate));
    }

    #[test]
    fn resource_limits_never_return_a_misleading_partial_solution() {
        let result = solve_congruence(
            &[0, 0, 1],
            0,
            2,
            8,
            LiftConfig {
                max_nodes: 2,
                max_candidates: 1,
            },
        );
        assert_eq!(result, Err(LiftError::NodeBudgetExceeded));
    }

    #[test]
    fn precision_zero_has_one_residue_class() {
        let report = solve_congruence(&[1], 999, 2, 0, LiftConfig::default()).unwrap();
        assert_eq!(report.modulus, 1);
        assert_eq!(report.roots, vec![0]);
        assert_eq!(report.nodes_visited, 0);
    }
    #[test]
    fn right_glaive_reconstruction_is_charged_to_the_shared_evaluation_budget() {
        let result = solve_congruence(
            &[0],
            0,
            2,
            1,
            LiftConfig {
                max_nodes: 3,
                max_candidates: 8,
            },
        );
        assert_eq!(result, Err(LiftError::NodeBudgetExceeded));
    }

    #[test]
    fn candidate_budget_rejects_the_first_root_beyond_the_limit() {
        let result = solve_congruence(
            &[0],
            0,
            2,
            1,
            LiftConfig {
                max_nodes: 8,
                max_candidates: 1,
            },
        );
        assert_eq!(result, Err(LiftError::CandidateBudgetExceeded));
    }

}
