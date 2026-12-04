//! Black Temple raid subsystems: deterministic compute components, not GPT personas.
//!
//! The subsystem names and roles follow the founding document's Black Temple
//! System Raid Architecture (PDF pages 57–58) and Kil'jaeden escalation design
//! (pages 47–56). Each component has a bounded, testable computational contract.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaidError {
    InvalidEscalationPolicy,
    EscalationOverflow,
    DuplicateShardId,
    MissingDependency,
    DependencyCycle,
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
