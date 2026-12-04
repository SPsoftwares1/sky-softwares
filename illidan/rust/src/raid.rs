//! Black Temple raid subsystems: deterministic compute components, not GPT personas.
//!
//! The subsystem names and roles follow the founding document's Black Temple
//! System Raid Architecture (PDF pages 57–58) and Kil'jaeden escalation design
//! (pages 47–56). Each component has a bounded, testable computational contract.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaidError {
    InvalidEscalationPolicy,
    EscalationOverflow,
    DuplicateShardId,
    MissingDependency,
    DependencyCycle,
    ArithmeticOverflow,
    InvalidPattern,
    InsufficientPatternEvidence,
    SearchStateLimitExceeded,
    MasteryGateFailed,
    InvalidFelScore,
    InvalidOverchargePolicy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscalationStage {
    ObserverAndTempter,
    HunterAndStrategist,
    CorruptorAndEscalator,
    Judge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Directive {
    RejectObviousPath,
    AnticipateDeception,
    ReconstructFromVerifiedShards,
    TrackDependenciesAcrossLoops,
    RespectResourceLimits,
    IncreaseInversionDepth,
    ProveMasteryBeforeCompletion,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EscalationPolicy {
    pub base_difficulty: f64,
    pub gamma: f64,
    pub lambda: f64,
    pub mu: f64,
}

impl Default for EscalationPolicy {
    fn default() -> Self {
        Self {
            base_difficulty: 1.0,
            gamma: 0.25,
            lambda: 0.5,
            mu: 0.2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThreatProfile {
    pub trial: u32,
    pub inversion_depth: u32,
    pub shard_complexity: u32,
    pub difficulty: f64,
    pub stage: EscalationStage,
}

impl EscalationPolicy {
    /// Implements the PDF's Fel escalation function:
    /// F(t,d,l) = base * (1 + gamma*t) * (1 + lambda*d) * (1 + mu*l).
    pub fn profile(
        self,
        trial: u32,
        inversion_depth: u32,
        shard_complexity: u32,
    ) -> Result<ThreatProfile, RaidError> {
        if !self.base_difficulty.is_finite()
            || !self.gamma.is_finite()
            || !self.lambda.is_finite()
            || !self.mu.is_finite()
            || self.base_difficulty < 0.0
            || self.gamma < 0.0
            || self.lambda < 0.0
            || self.mu < 0.0
        {
            return Err(RaidError::InvalidEscalationPolicy);
        }

        let difficulty = self.base_difficulty
            * (1.0 + self.gamma * trial as f64)
            * (1.0 + self.lambda * inversion_depth as f64)
            * (1.0 + self.mu * shard_complexity as f64);

        if !difficulty.is_finite() {
            return Err(RaidError::EscalationOverflow);
        }

        let stage = match trial {
            0 | 1 => EscalationStage::ObserverAndTempter,
            2 => EscalationStage::HunterAndStrategist,
            3 => EscalationStage::CorruptorAndEscalator,
            _ => EscalationStage::Judge,
        };

        Ok(ThreatProfile {
            trial,
            inversion_depth,
            shard_complexity,
            difficulty,
            stage,
        })
    }
}

/// Kil'jaeden's directives are typed constraints for the next Illidan cycle.
pub fn directives(stage: EscalationStage) -> &'static [Directive] {
    use Directive::*;
    match stage {
        EscalationStage::ObserverAndTempter => &[RejectObviousPath, AnticipateDeception],
        EscalationStage::HunterAndStrategist => &[
            TrackDependenciesAcrossLoops,
            ReconstructFromVerifiedShards,
        ],
        EscalationStage::CorruptorAndEscalator => &[
            AnticipateDeception,
            IncreaseInversionDepth,
            RespectResourceLimits,
        ],
        EscalationStage::Judge => &[
            ReconstructFromVerifiedShards,
            RespectResourceLimits,
            ProveMasteryBeforeCompletion,
        ],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetAllocation {
    pub shard_id: u64,
    pub score: u64,
    pub allocated: u64,
}

/// Gurtogg Burnheart: deterministic weighted allocation under per-shard and
/// global caps. Zero-score shards receive no budget.
pub fn gurtogg_allocate(
    scores: &[(u64, u64)],
    global_budget: u64,
    per_shard_cap: u64,
) -> Result<Vec<BudgetAllocation>, RaidError> {
    let mut seen = BTreeSet::new();
    for (id, _) in scores {
        if !seen.insert(*id) {
            return Err(RaidError::DuplicateShardId);
        }
    }

    let mut allocations = vec![0_u64; scores.len()];
    let mut remaining = global_budget as u128;
    let cap = per_shard_cap as u128;

    loop {
        if remaining == 0 {
            break;
        }

        let active: Vec<usize> = scores
            .iter()
            .enumerate()
            .filter_map(|(index, (_, score))| {
                if *score > 0 && (allocations[index] as u128) < cap {
                    Some(index)
                } else {
                    None
                }
            })
            .collect();

        if active.is_empty() {
            break;
        }

        let total_weight: u128 = active
            .iter()
            .map(|index| scores[*index].1 as u128)
            .sum();

        let capped: Vec<(usize, u128)> = active
            .iter()
            .filter_map(|index| {
                let weight = scores[*index].1 as u128;
                let share = remaining * weight / total_weight;
                let capacity = cap - allocations[*index] as u128;
                if share >= capacity {
                    Some((*index, capacity))
                } else {
                    None
                }
            })
            .collect();

        if !capped.is_empty() {
            let spent: u128 = capped.iter().map(|(_, amount)| *amount).sum();
            for (index, amount) in capped {
                allocations[index] += amount as u64;
            }
            remaining -= spent;
            continue;
        }

        let round_budget = remaining;
        let mut assigned = 0_u128;
        let mut remainders = Vec::with_capacity(active.len());

        for index in &active {
            let product = round_budget * scores[*index].1 as u128;
            let share = product / total_weight;
            let remainder = product % total_weight;
            allocations[*index] += share as u64;
            assigned += share;
            remainders.push((*index, remainder));
        }

        remaining -= assigned;
        remainders.sort_by(|left, right| {
            right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0))
        });

        for (index, _) in remainders {
            if remaining == 0 {
                break;
            }
            if allocations[index] < per_shard_cap {
                allocations[index] += 1;
                remaining -= 1;
            }
        }

        break;
    }

    Ok(scores
        .iter()
        .enumerate()
        .map(|(index, (shard_id, score))| BudgetAllocation {
            shard_id: *shard_id,
            score: *score,
            allocated: allocations[index],
        })
        .collect())
}


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverchargePolicy {
    pub alpha: f64,
    pub beta: f64,
    pub gamma: f64,
    pub delta: f64,
    pub t_cap: u32,
    pub b_max: u64,
}

impl Default for OverchargePolicy {
    fn default() -> Self {
        Self {
            alpha: 1.0,
            beta: 2.0,
            gamma: 1.25,
            delta: 0.35,
            t_cap: 3,
            b_max: 12,
        }
    }
}

/// Implements the PDF's omega(s,t) = clip(alpha * ln(1+beta*score)^gamma
/// * eta(t), 1, Bmax), eta(t)=1+delta*min(t-1,Tcap).
pub fn overcharge_weight(
    fel_score: f64,
    loop_level: u32,
    policy: OverchargePolicy,
) -> Result<u64, RaidError> {
    if !fel_score.is_finite() || fel_score < 0.0 {
        return Err(RaidError::InvalidFelScore);
    }
    if !policy.alpha.is_finite()
        || !policy.beta.is_finite()
        || !policy.gamma.is_finite()
        || !policy.delta.is_finite()
        || policy.alpha < 0.0
        || policy.beta < 0.0
        || policy.gamma <= 0.0
        || policy.delta < 0.0
        || policy.b_max == 0
    {
        return Err(RaidError::InvalidOverchargePolicy);
    }

    let eta = 1.0 + policy.delta * loop_level.saturating_sub(1).min(policy.t_cap) as f64;
    let raw = policy.alpha
        * (policy.beta * fel_score).ln_1p().powf(policy.gamma)
        * eta;
    if !raw.is_finite() {
        return Err(RaidError::InvalidFelScore);
    }
    let clipped = raw.clamp(1.0, policy.b_max as f64).ceil();
    Ok((clipped as u64).min(policy.b_max))
}

/// Gurtogg's allocator fed by the PDF's Fel overcharge formula.
pub fn gurtogg_overcharge_allocate(
    shard_scores: &[(u64, f64)],
    loop_level: u32,
    global_budget: u64,
    per_shard_cap: u64,
    policy: OverchargePolicy,
) -> Result<Vec<BudgetAllocation>, RaidError> {
    let mut weighted = Vec::with_capacity(shard_scores.len());
    for (id, score) in shard_scores {
        weighted.push((*id, overcharge_weight(*score, loop_level, policy)?));
    }
    gurtogg_allocate(&weighted, global_budget, per_shard_cap)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignalShard<T> {
    pub id: u64,
    pub score: u64,
    pub payload: T,
    pub lineage: Vec<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectionReason {
    VerifierRejected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedShard<T> {
    pub shard: SignalShard<T>,
    pub reason: RejectionReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeronReport<T> {
    pub accepted: Vec<SignalShard<T>>,
    pub rejected: Vec<RejectedShard<T>>,
}

/// Teron Gorefiend: validate each candidate against an authoritative predicate.
/// Scores never override verification; plausible false positives are rejected.
pub fn teron_validate<T: Clone>(
    shards: &[SignalShard<T>],
    verifier: impl Fn(&T) -> bool,
) -> TeronReport<T> {
    let mut report = TeronReport {
        accepted: Vec::new(),
        rejected: Vec::new(),
    };

    for shard in shards {
        if verifier(&shard.payload) {
            report.accepted.push(shard.clone());
        } else {
            report.rejected.push(RejectedShard {
                shard: shard.clone(),
                reason: RejectionReason::VerifierRejected,
            });
        }
    }
    report
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyShard {
    pub id: u64,
    pub dependencies: Vec<u64>,
}

/// Reliquary of Souls: resolve a shard dependency graph in deterministic
/// topological order. Missing references and cycles are explicit failures.
pub fn reliquary_order(shards: &[DependencyShard]) -> Result<Vec<u64>, RaidError> {
    let mut by_id = BTreeMap::new();
    for shard in shards {
        if by_id.insert(shard.id, shard).is_some() {
            return Err(RaidError::DuplicateShardId);
        }
    }

    let mut indegree: BTreeMap<u64, usize> =
        shards.iter().map(|shard| (shard.id, 0)).collect();
    let mut dependents: BTreeMap<u64, Vec<u64>> = BTreeMap::new();

    for shard in shards {
        for dependency in &shard.dependencies {
            if !by_id.contains_key(dependency) {
                return Err(RaidError::MissingDependency);
            }
            *indegree.get_mut(&shard.id).expect("registered shard") += 1;
            dependents.entry(*dependency).or_default().push(shard.id);
        }
    }

    let mut ready: BTreeSet<u64> = indegree
        .iter()
        .filter_map(|(id, degree)| if *degree == 0 { Some(*id) } else { None })
        .collect();
    let mut order = Vec::with_capacity(shards.len());

    while let Some(id) = ready.pop_first() {
        order.push(id);
        if let Some(children) = dependents.get(&id) {
            for child in children {
                let degree = indegree.get_mut(child).expect("registered dependent");
                *degree -= 1;
                if *degree == 0 {
                    ready.insert(*child);
                }
            }
        }
    }

    if order.len() != shards.len() {
        return Err(RaidError::DependencyCycle);
    }
    Ok(order)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AntiFeatureSet {
    pub missing: Vec<u64>,
    pub unexpected: Vec<u64>,
}

/// Mother Shahraz: compute contextual anti-features as the symmetric difference
/// between expected and observed feature identifiers, retaining direction.
pub fn mother_shahraz_antifeatures(
    expected: &[u64],
    observed: &[u64],
) -> AntiFeatureSet {
    let expected_set: BTreeSet<u64> = expected.iter().copied().collect();
    let observed_set: BTreeSet<u64> = observed.iter().copied().collect();

    AntiFeatureSet {
        missing: expected_set.difference(&observed_set).copied().collect(),
        unexpected: observed_set.difference(&expected_set).copied().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kiljaeden_escalation_increases_with_trial_depth_and_complexity() {
        let policy = EscalationPolicy::default();
        let base = policy.profile(1, 1, 1).unwrap();
        let advanced = policy.profile(4, 3, 5).unwrap();
        assert!(advanced.difficulty > base.difficulty);
        assert_eq!(advanced.stage, EscalationStage::Judge);
        assert!(directives(advanced.stage).contains(&Directive::ProveMasteryBeforeCompletion));
    }

    #[test]
    fn escalation_rejects_invalid_and_non_finite_parameters() {
        let invalid = EscalationPolicy {
            gamma: f64::NAN,
            ..EscalationPolicy::default()
        };
        assert_eq!(
            invalid.profile(1, 1, 1),
            Err(RaidError::InvalidEscalationPolicy)
        );
    }

    #[test]
    fn gurtogg_allocates_weighted_budget_without_exceeding_caps() {
        let allocations = gurtogg_allocate(&[(10, 10), (20, 10), (30, 10)], 10, 10).unwrap();
        assert_eq!(
            allocations.iter().map(|entry| entry.allocated).collect::<Vec<_>>(),
            vec![4, 3, 3]
        );
        assert_eq!(
            allocations.iter().map(|entry| entry.allocated).sum::<u64>(),
            10
        );
    }

    #[test]
    fn gurtogg_respects_caps_and_zero_scores() {
        let allocations = gurtogg_allocate(&[(1, 100), (2, 1), (3, 0)], 20, 4).unwrap();
        assert_eq!(
            allocations.iter().map(|entry| entry.allocated).collect::<Vec<_>>(),
            vec![4, 4, 0]
        );
    }

    #[test]
    fn gurtogg_rejects_duplicate_shard_ids() {
        assert_eq!(
            gurtogg_allocate(&[(7, 1), (7, 2)], 10, 5),
            Err(RaidError::DuplicateShardId)
        );
    }

    #[test]
    fn teron_rejects_high_scoring_false_positive_shards() {
        let shards = vec![
            SignalShard { id: 1, score: 1, payload: 4_i32, lineage: vec![] },
            SignalShard { id: 2, score: 999, payload: 5_i32, lineage: vec![1] },
        ];
        let report = teron_validate(&shards, |value| value % 2 == 0);
        assert_eq!(report.accepted.iter().map(|s| s.id).collect::<Vec<_>>(), vec![1]);
        assert_eq!(report.rejected.iter().map(|s| s.shard.id).collect::<Vec<_>>(), vec![2]);
    }

    #[test]
    fn reliquary_orders_dependencies_and_rejects_cycles() {
        let graph = vec![
            DependencyShard { id: 3, dependencies: vec![1, 2] },
            DependencyShard { id: 2, dependencies: vec![1] },
            DependencyShard { id: 1, dependencies: vec![] },
        ];
        assert_eq!(reliquary_order(&graph), Ok(vec![1, 2, 3]));

        let cycle = vec![
            DependencyShard { id: 1, dependencies: vec![2] },
            DependencyShard { id: 2, dependencies: vec![1] },
        ];
        assert_eq!(reliquary_order(&cycle), Err(RaidError::DependencyCycle));
    }

    #[test]
    fn reliquary_rejects_missing_dependencies() {
        let graph = vec![DependencyShard { id: 1, dependencies: vec![99] }];
        assert_eq!(reliquary_order(&graph), Err(RaidError::MissingDependency));
    }

    #[test]
    fn mother_shahraz_extracts_missing_and_unexpected_features() {
        let anti = mother_shahraz_antifeatures(&[1, 2, 3, 3], &[2, 4, 4]);
        assert_eq!(anti.missing, vec![1, 3]);
        assert_eq!(anti.unexpected, vec![4]);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternPrediction {
    pub next_value: i128,
    pub degree: u32,
    pub difference_table: Vec<Vec<i128>>,
}

/// Akama Core: infer a next sequence value only when a finite-difference row
/// has at least two equal observations. This returns a candidate, not proof
/// that the generating process is polynomial.
pub fn akama_predict(
    sequence: &[i128],
    max_degree: u32,
) -> Result<PatternPrediction, RaidError> {
    if sequence.len() < 2 {
        return Err(RaidError::InsufficientPatternEvidence);
    }

    let mut table = vec![sequence.to_vec()];
    while table.last().expect("initial row exists").len() > 1 {
        let previous = table.last().expect("previous row exists");
        let mut next = Vec::with_capacity(previous.len() - 1);
        for pair in previous.windows(2) {
            next.push(
                pair[1]
                    .checked_sub(pair[0])
                    .ok_or(RaidError::ArithmeticOverflow)?,
            );
        }
        table.push(next);
    }

    let last_degree = max_degree.min((sequence.len() - 2) as u32);
    for degree in 0..=last_degree {
        let row = &table[degree as usize];
        if row.len() < 2 || !row.iter().all(|value| *value == row[0]) {
            continue;
        }

        let mut next_value = 0_i128;
        for difference_row in table.iter().take(degree as usize + 1) {
            next_value = next_value
                .checked_add(*difference_row.last().expect("difference row is nonempty"))
                .ok_or(RaidError::ArithmeticOverflow)?;
        }

        return Ok(PatternPrediction {
            next_value,
            degree,
            difference_table: table.into_iter().take(degree as usize + 1).collect(),
        });
    }

    Err(RaidError::InsufficientPatternEvidence)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BranchOption {
    pub id: u64,
    pub score: u64,
    pub cost: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchSelection {
    pub selected_ids: Vec<u64>,
    pub total_score: u64,
    pub total_cost: u64,
}

fn better_selection(candidate: &BranchSelection, current: &BranchSelection) -> bool {
    candidate.total_score > current.total_score
        || (candidate.total_score == current.total_score
            && (candidate.total_cost < current.total_cost
                || (candidate.total_cost == current.total_cost
                    && candidate.selected_ids < current.selected_ids)))
}

fn dominates(left: &BranchSelection, right: &BranchSelection) -> bool {
    left.total_cost <= right.total_cost
        && left.total_score >= right.total_score
        && (left.total_cost < right.total_cost || left.total_score > right.total_score)
}

/// Illidari Council Array: bounded 0/1 multi-path optimization. Each branch
/// has a score and compute cost. The optimizer returns the best feasible set.
pub fn illidari_council_optimize(
    options: &[BranchOption],
    budget: u64,
    max_states: usize,
) -> Result<BranchSelection, RaidError> {
    if max_states == 0 {
        return Err(RaidError::SearchStateLimitExceeded);
    }
    let mut ids = BTreeSet::new();
    for option in options {
        if !ids.insert(option.id) {
            return Err(RaidError::DuplicateShardId);
        }
    }

    let empty = BranchSelection {
        selected_ids: Vec::new(),
        total_score: 0,
        total_cost: 0,
    };
    let mut states = vec![empty.clone()];

    for option in options {
        let previous = states.clone();
        let mut candidates = states;
        for state in previous {
            let Some(total_cost) = state.total_cost.checked_add(option.cost) else {
                return Err(RaidError::ArithmeticOverflow);
            };
            if total_cost > budget {
                continue;
            }
            let total_score = state
                .total_score
                .checked_add(option.score)
                .ok_or(RaidError::ArithmeticOverflow)?;
            let mut selected_ids = state.selected_ids;
            selected_ids.push(option.id);
            candidates.push(BranchSelection {
                selected_ids,
                total_score,
                total_cost,
            });
        }

        candidates.sort_by(|left, right| {
            left.total_cost
                .cmp(&right.total_cost)
                .then_with(|| right.total_score.cmp(&left.total_score))
                .then_with(|| left.selected_ids.cmp(&right.selected_ids))
        });

        let mut best_by_cost: BTreeMap<u64, BranchSelection> = BTreeMap::new();
        for candidate in candidates {
            match best_by_cost.get(&candidate.total_cost) {
                Some(current) if !better_selection(&candidate, current) => {}
                _ => {
                    best_by_cost.insert(candidate.total_cost, candidate);
                }
            }
        }

        let mut frontier: Vec<BranchSelection> = Vec::new();
        for candidate in best_by_cost.into_values() {
            if frontier.iter().any(|current| dominates(current, &candidate)) {
                continue;
            }
            frontier.retain(|current| !dominates(&candidate, current));
            frontier.push(candidate);
            if frontier.len() > max_states {
                return Err(RaidError::SearchStateLimitExceeded);
            }
        }
        states = frontier;
    }

    states
        .into_iter()
        .reduce(|best, candidate| {
            if better_selection(&candidate, &best) {
                candidate
            } else {
                best
            }
        })
        .ok_or(RaidError::SearchStateLimitExceeded)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MuruPolicy {
    pub difficulty_per_subsystem: f64,
    pub overcharge_per_subsystem: u64,
    pub max_overcharge: u64,
    pub inversion_depth_per_subsystem: u32,
    pub max_inversion_depth_bonus: u32,
}

impl Default for MuruPolicy {
    fn default() -> Self {
        Self {
            difficulty_per_subsystem: 0.15,
            overcharge_per_subsystem: 8,
            max_overcharge: 256,
            inversion_depth_per_subsystem: 1,
            max_inversion_depth_bonus: 8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MuruAmplification {
    pub difficulty_multiplier: f64,
    pub overcharge_budget: u64,
    pub inversion_depth_bonus: u32,
}

/// M'uru Core: amplify difficulty, compute demand, and inversion depth as more
/// raid subsystems become active. All outputs are capped by explicit policy.
pub fn muru_amplify(
    active_subsystems: u32,
    policy: MuruPolicy,
) -> Result<MuruAmplification, RaidError> {
    if !policy.difficulty_per_subsystem.is_finite()
        || policy.difficulty_per_subsystem < 0.0
    {
        return Err(RaidError::InvalidEscalationPolicy);
    }

    let difficulty_multiplier =
        1.0 + policy.difficulty_per_subsystem * active_subsystems as f64;
    if !difficulty_multiplier.is_finite() {
        return Err(RaidError::EscalationOverflow);
    }

    let requested_overcharge = (active_subsystems as u64)
        .checked_mul(policy.overcharge_per_subsystem)
        .ok_or(RaidError::ArithmeticOverflow)?;
    let requested_depth = active_subsystems
        .checked_mul(policy.inversion_depth_per_subsystem)
        .ok_or(RaidError::ArithmeticOverflow)?;

    Ok(MuruAmplification {
        difficulty_multiplier,
        overcharge_budget: requested_overcharge.min(policy.max_overcharge),
        inversion_depth_bonus: requested_depth.min(policy.max_inversion_depth_bonus),
    })
}


#[cfg(test)]
mod advanced_tests {
    use super::*;

    #[test]
    fn akama_reconstructs_a_quadratic_sequence_from_differences() {
        let prediction = akama_predict(&[1, 4, 9, 16], 2).unwrap();
        assert_eq!(prediction.next_value, 25);
        assert_eq!(prediction.degree, 2);
    }

    #[test]
    fn akama_requires_repeated_difference_evidence() {
        assert_eq!(
            akama_predict(&[1, 4, 9], 0),
            Err(RaidError::InsufficientPatternEvidence)
        );
    }

    #[test]
    fn council_selects_the_highest_value_feasible_branch_set() {
        let result = illidari_council_optimize(
            &[
                BranchOption { id: 1, score: 8, cost: 5 },
                BranchOption { id: 2, score: 7, cost: 4 },
                BranchOption { id: 3, score: 6, cost: 3 },
            ],
            8,
            64,
        )
        .unwrap();
        assert_eq!(result.total_score, 14);
        assert_eq!(result.total_cost, 8);
        assert_eq!(result.selected_ids, vec![1, 3]);
    }

    #[test]
    fn council_rejects_duplicate_ids_and_bounds_search() {
        assert_eq!(
            illidari_council_optimize(
                &[BranchOption { id: 1, score: 1, cost: 1 },
                  BranchOption { id: 1, score: 2, cost: 1 }],
                2,
                64,
            ),
            Err(RaidError::DuplicateShardId)
        );
        assert_eq!(
            illidari_council_optimize(
                &[BranchOption { id: 1, score: 1, cost: 1 },
                  BranchOption { id: 2, score: 1, cost: 1 }],
                2,
                1,
            ),
            Err(RaidError::SearchStateLimitExceeded)
        );
    }

    #[test]
    fn muru_amplifies_and_caps_all_three_resources() {
        let result = muru_amplify(10, MuruPolicy::default()).unwrap();
        assert_eq!(result.difficulty_multiplier, 2.5);
        assert_eq!(result.overcharge_budget, 80);
        assert_eq!(result.inversion_depth_bonus, 8);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlackTempleTrial<T> {
    pub trial: u32,
    pub inversion_depth: u32,
    pub shard_complexity: u32,
    pub global_budget: u64,
    pub per_shard_cap: u64,
    pub overcharge_policy: OverchargePolicy,
    pub shards: Vec<SignalShard<T>>,
    pub dependencies: Vec<DependencyShard>,
    pub expected_features: Vec<u64>,
    pub observed_features: Vec<u64>,
    pub branch_options: Vec<BranchOption>,
    pub branch_budget: u64,
    pub max_search_states: usize,
    pub active_subsystems: u32,
    /// Caller-supplied result of the external Black Temple mastery check.
    pub mastery_verified: bool,
    pub sequence: Option<Vec<i128>>,
    pub max_sequence_degree: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlackTempleReport<T> {
    pub threat: ThreatProfile,
    pub directives: Vec<Directive>,
    pub resource_allocations: Vec<BudgetAllocation>,
    pub shard_validation: TeronReport<T>,
    pub dependency_order: Vec<u64>,
    pub anti_features: AntiFeatureSet,
    pub branch_selection: BranchSelection,
    pub sequence_prediction: Option<PatternPrediction>,
    pub muru: MuruAmplification,
}

/// Runs the deterministic Black Temple subsystem chain under one Kil'jaeden
/// threat profile. Any subsystem error aborts the trial; no partial report is
/// presented as a successful raid completion.
pub fn run_black_temple_trial<T: Clone>(
    trial: BlackTempleTrial<T>,
    escalation_policy: EscalationPolicy,
    muru_policy: MuruPolicy,
    verifier: impl Fn(&T) -> bool,
) -> Result<BlackTempleReport<T>, RaidError> {
    // M'uru is the power source for the raid: apply its capped resource,
    // inversion-depth, and difficulty amplification before downstream systems.
    let muru = muru_amplify(trial.active_subsystems, muru_policy)?;
    let effective_inversion_depth = trial
        .inversion_depth
        .checked_add(muru.inversion_depth_bonus)
        .ok_or(RaidError::ArithmeticOverflow)?;
    let effective_global_budget = trial
        .global_budget
        .checked_add(muru.overcharge_budget)
        .ok_or(RaidError::ArithmeticOverflow)?;

    let mut threat = escalation_policy.profile(
        trial.trial,
        effective_inversion_depth,
        trial.shard_complexity,
    )?;
    threat.difficulty *= muru.difficulty_multiplier;
    if !threat.difficulty.is_finite() {
        return Err(RaidError::EscalationOverflow);
    }

    let trial_directives = directives(threat.stage).to_vec();
    if threat.stage == EscalationStage::Judge && !trial.mastery_verified {
        return Err(RaidError::MasteryGateFailed);
    }

    let scores: Vec<(u64, f64)> = trial
        .shards
        .iter()
        .map(|shard| (shard.id, shard.score as f64))
        .collect();
    let resource_allocations = gurtogg_overcharge_allocate(
        &scores,
        trial.trial,
        effective_global_budget,
        trial.per_shard_cap,
        trial.overcharge_policy,
    )?;
    let shard_validation = teron_validate(&trial.shards, verifier);
    let dependency_order = reliquary_order(&trial.dependencies)?;
    let anti_features =
        mother_shahraz_antifeatures(&trial.expected_features, &trial.observed_features);
    let branch_selection = illidari_council_optimize(
        &trial.branch_options,
        trial.branch_budget,
        trial.max_search_states,
    )?;
    let sequence_prediction = match trial.sequence {
        Some(sequence) => Some(akama_predict(&sequence, trial.max_sequence_degree)?),
        None => None,
    };
    Ok(BlackTempleReport {
        threat,
        directives: trial_directives,
        resource_allocations,
        shard_validation,
        dependency_order,
        anti_features,
        branch_selection,
        sequence_prediction,
        muru,
    })
}


#[cfg(test)]
mod trial_tests {
    use super::*;

    #[test]
    fn black_temple_trial_executes_kiljaeden_orders_and_raid_systems() {
        let trial = BlackTempleTrial {
            trial: 4,
            inversion_depth: 3,
            shard_complexity: 5,
            global_budget: 10,
            per_shard_cap: 8,
            overcharge_policy: OverchargePolicy::default(),
            shards: vec![
                SignalShard { id: 1, score: 5, payload: 8_i32, lineage: vec![] },
                SignalShard { id: 2, score: 99, payload: 7_i32, lineage: vec![1] },
            ],
            dependencies: vec![
                DependencyShard { id: 2, dependencies: vec![1] },
                DependencyShard { id: 1, dependencies: vec![] },
            ],
            expected_features: vec![1, 2],
            observed_features: vec![2, 3],
            branch_options: vec![
                BranchOption { id: 10, score: 7, cost: 4 },
                BranchOption { id: 11, score: 5, cost: 3 },
            ],
            branch_budget: 7,
            max_search_states: 32,
            active_subsystems: 7,
            mastery_verified: true,
            sequence: Some(vec![1, 4, 9, 16]),
            max_sequence_degree: 2,
        };

        let report = run_black_temple_trial(
            trial,
            EscalationPolicy::default(),
            MuruPolicy::default(),
            |value| value % 2 == 0,
        )
        .unwrap();

        assert_eq!(report.threat.stage, EscalationStage::Judge);
        assert_eq!(report.threat.inversion_depth, 10);
        assert!((report.threat.difficulty - 49.2).abs() < 1.0e-10);
        assert_eq!(
            report.resource_allocations.iter().map(|entry| entry.allocated).sum::<u64>(),
            16
        );
        assert!(report.directives.contains(&Directive::ProveMasteryBeforeCompletion));
        assert_eq!(report.shard_validation.accepted.len(), 1);
        assert_eq!(report.shard_validation.rejected.len(), 1);
        assert_eq!(report.dependency_order, vec![1, 2]);
        assert_eq!(report.anti_features.missing, vec![1]);
        assert_eq!(report.anti_features.unexpected, vec![3]);
        assert_eq!(report.branch_selection.total_score, 12);
        assert_eq!(report.sequence_prediction.unwrap().next_value, 25);
        assert_eq!(report.muru.inversion_depth_bonus, 7);
    }


    #[test]
    fn muru_rejects_inversion_depth_and_budget_overflow() {
        let make_trial = || BlackTempleTrial {
            trial: 1,
            inversion_depth: 0,
            shard_complexity: 0,
            global_budget: 0,
            per_shard_cap: 0,
            overcharge_policy: OverchargePolicy::default(),
            shards: Vec::<SignalShard<u8>>::new(),
            dependencies: Vec::new(),
            expected_features: Vec::new(),
            observed_features: Vec::new(),
            branch_options: Vec::new(),
            branch_budget: 0,
            max_search_states: 1,
            active_subsystems: 1,
            mastery_verified: false,
            sequence: None,
            max_sequence_degree: 0,
        };

        let mut depth_overflow = make_trial();
        depth_overflow.inversion_depth = u32::MAX;
        assert_eq!(
            run_black_temple_trial(
                depth_overflow,
                EscalationPolicy::default(),
                MuruPolicy::default(),
                |_| true,
            ),
            Err(RaidError::ArithmeticOverflow)
        );

        let mut budget_overflow = make_trial();
        budget_overflow.global_budget = u64::MAX;
        assert_eq!(
            run_black_temple_trial(
                budget_overflow,
                EscalationPolicy::default(),
                MuruPolicy::default(),
                |_| true,
            ),
            Err(RaidError::ArithmeticOverflow)
        );
    }

    #[test]
    fn kiljaeden_judge_stage_requires_mastery_verification() {
        let trial: BlackTempleTrial<i32> = BlackTempleTrial {
            trial: 4,
            inversion_depth: 1,
            shard_complexity: 1,
            global_budget: 0,
            per_shard_cap: 0,
            overcharge_policy: OverchargePolicy::default(),
            shards: vec![],
            dependencies: vec![],
            expected_features: vec![],
            observed_features: vec![],
            branch_options: vec![],
            branch_budget: 0,
            max_search_states: 1,
            active_subsystems: 0,
            mastery_verified: false,
            sequence: None,
            max_sequence_degree: 0,
        };
        assert_eq!(
            run_black_temple_trial(
                trial,
                EscalationPolicy::default(),
                MuruPolicy::default(),
                |_| true,
            ),
            Err(RaidError::MasteryGateFailed)
        );
    }


    #[test]
    fn fel_overcharge_matches_the_documented_clipped_schedule() {
        let policy = OverchargePolicy::default();
        assert_eq!(overcharge_weight(0.0, 1, policy), Ok(1));
        assert_eq!(overcharge_weight(1.0, 1, policy), Ok(2));
        assert!(overcharge_weight(1.0, 4, policy).unwrap()
            >= overcharge_weight(1.0, 1, policy).unwrap());
        assert_eq!(overcharge_weight(1.0e12, 4, policy), Ok(12));
    }

    #[test]
    fn fel_overcharge_rejects_non_finite_scores_and_invalid_policy() {
        assert_eq!(
            overcharge_weight(f64::NAN, 1, OverchargePolicy::default()),
            Err(RaidError::InvalidFelScore)
        );
        assert_eq!(
            overcharge_weight(
                1.0,
                1,
                OverchargePolicy { b_max: 0, ..OverchargePolicy::default() }
            ),
            Err(RaidError::InvalidOverchargePolicy)
        );
    }

}
