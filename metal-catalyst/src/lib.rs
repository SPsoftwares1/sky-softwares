use std::fmt;

/// One measured trial comparing a candidate transformation with its baseline.
///
/// Latencies are per-attempt medians in nanoseconds. setup_cost_ns represents
/// one-time preparation cost (the software analogue of activation energy).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalystTrial {
    pub strategy: String,
    pub baseline_latency_ns: u64,
    pub candidate_latency_ns: u64,
    pub setup_cost_ns: u64,
    pub attempts: u64,
    pub accepted_outputs: u64,
    pub correctness_verified: bool,
    pub regression_count: u64,
    pub elapsed_ns: u64,
}

/// Gates applied before a strategy can be selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalystPolicy {
    /// Minimum accepted outputs per million attempts.
    pub minimum_selectivity_ppm: u32,
}

impl Default for CatalystPolicy {
    fn default() -> Self {
        Self { minimum_selectivity_ppm: 990_000 }
    }
}

/// A measured, auditable assessment. No predicted or synthetic performance
/// multipliers are used.
#[derive(Debug, Clone, PartialEq)]
pub struct CatalystAssessment {
    pub strategy: String,
    pub selectivity_ppm: u32,
    pub net_savings_ns: i128,
    pub accepted_outputs_per_second: f64,
    pub attempts: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalystError {
    EmptyStrategy,
    NoAttempts,
    AcceptedExceedsAttempts,
    ZeroElapsedTime,
    CorrectnessNotVerified,
    RegressionsDetected(u64),
    SelectivityBelowPolicy { measured_ppm: u32, minimum_ppm: u32 },
    ArithmeticOverflow,
}

impl fmt::Display for CatalystError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyStrategy => f.write_str("strategy name must not be empty"),
            Self::NoAttempts => f.write_str("trial must contain at least one attempt"),
            Self::AcceptedExceedsAttempts => f.write_str("accepted outputs cannot exceed attempts"),
            Self::ZeroElapsedTime => f.write_str("elapsed time must be greater than zero"),
            Self::CorrectnessNotVerified => f.write_str("candidate correctness has not been verified"),
            Self::RegressionsDetected(count) => write!(f, "{count} regression(s) detected"),
            Self::SelectivityBelowPolicy { measured_ppm, minimum_ppm } => write!(
                f,
                "selectivity {measured_ppm} ppm is below policy minimum {minimum_ppm} ppm"
            ),
            Self::ArithmeticOverflow => f.write_str("measurement arithmetic overflow"),
        }
    }
}

impl std::error::Error for CatalystError {}

/// Evaluate one candidate using observed measurements only.
///
/// Net savings are computed as:
///
/// baseline_latency * accepted_outputs
/// - candidate_latency * attempts
/// - one_time_setup_cost
///
/// This charges the candidate for every attempt, including rejected outputs,
/// and credits the baseline only for accepted outputs. Negative savings mean
/// the candidate has not amortized its setup and execution costs.
pub fn assess(
    trial: &CatalystTrial,
    policy: CatalystPolicy,
) -> Result<CatalystAssessment, CatalystError> {
    if trial.strategy.trim().is_empty() {
        return Err(CatalystError::EmptyStrategy);
    }
    if trial.attempts == 0 {
        return Err(CatalystError::NoAttempts);
    }
    if trial.accepted_outputs > trial.attempts {
        return Err(CatalystError::AcceptedExceedsAttempts);
    }
    if trial.elapsed_ns == 0 {
        return Err(CatalystError::ZeroElapsedTime);
    }
    if !trial.correctness_verified {
        return Err(CatalystError::CorrectnessNotVerified);
    }
    if trial.regression_count != 0 {
        return Err(CatalystError::RegressionsDetected(trial.regression_count));
    }

    let selectivity = (u128::from(trial.accepted_outputs) * 1_000_000)
        / u128::from(trial.attempts);
    let selectivity_ppm =
        u32::try_from(selectivity).map_err(|_| CatalystError::ArithmeticOverflow)?;

    if selectivity_ppm < policy.minimum_selectivity_ppm {
        return Err(CatalystError::SelectivityBelowPolicy {
            measured_ppm: selectivity_ppm,
            minimum_ppm: policy.minimum_selectivity_ppm,
        });
    }

    let baseline_cost = u128::from(trial.baseline_latency_ns)
        .checked_mul(u128::from(trial.accepted_outputs))
        .ok_or(CatalystError::ArithmeticOverflow)?;
    let candidate_cost = u128::from(trial.candidate_latency_ns)
        .checked_mul(u128::from(trial.attempts))
        .ok_or(CatalystError::ArithmeticOverflow)?;

    let baseline_cost =
        i128::try_from(baseline_cost).map_err(|_| CatalystError::ArithmeticOverflow)?;
    let candidate_cost =
        i128::try_from(candidate_cost).map_err(|_| CatalystError::ArithmeticOverflow)?;
    let setup_cost = i128::from(trial.setup_cost_ns);

    let net_savings_ns = baseline_cost
        .checked_sub(candidate_cost)
        .and_then(|value| value.checked_sub(setup_cost))
        .ok_or(CatalystError::ArithmeticOverflow)?;

    let accepted_outputs_per_second =
        (trial.accepted_outputs as f64) * 1_000_000_000.0 / (trial.elapsed_ns as f64);

    Ok(CatalystAssessment {
        strategy: trial.strategy.clone(),
        selectivity_ppm,
        net_savings_ns,
        accepted_outputs_per_second,
        attempts: trial.attempts,
    })
}

/// Select the highest-net-savings candidate. Every supplied trial must pass
/// validation; invalid evidence fails the selection closed.
pub fn select_best(
    trials: &[CatalystTrial],
    policy: CatalystPolicy,
) -> Result<Option<CatalystAssessment>, CatalystError> {
    let mut best: Option<CatalystAssessment> = None;

    for trial in trials {
        let assessment = assess(trial, policy)?;
        if assessment.net_savings_ns <= 0 {
            continue;
        }

        let should_replace = best.as_ref().map_or(true, |current| {
            assessment.net_savings_ns > current.net_savings_ns
                || (assessment.net_savings_ns == current.net_savings_ns
                    && assessment.strategy < current.strategy)
        });

        if should_replace {
            best = Some(assessment);
        }
    }

    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trial(strategy: &str, baseline: u64, candidate: u64) -> CatalystTrial {
        CatalystTrial {
            strategy: strategy.into(),
            baseline_latency_ns: baseline,
            candidate_latency_ns: candidate,
            setup_cost_ns: 100,
            attempts: 100,
            accepted_outputs: 100,
            correctness_verified: true,
            regression_count: 0,
            elapsed_ns: 1_000_000_000,
        }
    }

    #[test]
    fn computes_measured_savings_and_turnover() {
        let result = assess(
            &trial("incremental-parser", 1_000, 500),
            CatalystPolicy::default(),
        )
        .expect("valid measurements");

        assert_eq!(result.net_savings_ns, 49_900);
        assert_eq!(result.selectivity_ppm, 1_000_000);
        assert!((result.accepted_outputs_per_second - 100.0).abs() < f64::EPSILON);
    }

    #[test]
    fn charges_rejected_attempts_and_setup_cost() {
        let mut input = trial("partial-cache", 1_000, 500);
        input.attempts = 100;
        input.accepted_outputs = 99;
        input.setup_cost_ns = 50_000;

        let result = assess(
            &input,
            CatalystPolicy { minimum_selectivity_ppm: 900_000 },
        )
        .expect("selectivity meets policy");

        assert_eq!(result.selectivity_ppm, 990_000);
        assert_eq!(result.net_savings_ns, -1_000);
    }

    #[test]
    fn rejects_unverified_candidate() {
        let mut input = trial("unsafe", 1_000, 1);
        input.correctness_verified = false;

        assert_eq!(
            assess(&input, CatalystPolicy::default()).unwrap_err(),
            CatalystError::CorrectnessNotVerified
        );
    }

    #[test]
    fn rejects_regressions() {
        let mut input = trial("regressing", 1_000, 1);
        input.regression_count = 2;

        assert_eq!(
            assess(&input, CatalystPolicy::default()).unwrap_err(),
            CatalystError::RegressionsDetected(2)
        );
    }

    #[test]
    fn rejects_low_selectivity() {
        let mut input = trial("lossy", 1_000, 1);
        input.accepted_outputs = 90;

        assert!(matches!(
            assess(&input, CatalystPolicy::default()),
            Err(CatalystError::SelectivityBelowPolicy { .. })
        ));
    }

    #[test]
    fn rejects_malformed_counts() {
        let mut input = trial("bad-counts", 1_000, 1);
        input.accepted_outputs = 101;

        assert_eq!(
            assess(&input, CatalystPolicy::default()).unwrap_err(),
            CatalystError::AcceptedExceedsAttempts
        );
    }

    #[test]
    fn selects_highest_positive_net_savings() {
        let trials = vec![
            trial("small-win", 1_000, 900),
            trial("large-win", 2_000, 500),
            trial("loss", 1_000, 1_500),
        ];

        let best = select_best(&trials, CatalystPolicy::default())
            .expect("valid trials")
            .expect("one profitable candidate");

        assert_eq!(best.strategy, "large-win");
        assert_eq!(best.net_savings_ns, 149_900);
    }

    #[test]
    fn ignores_candidates_that_do_not_amortize_setup_cost() {
        let input = trial("not-amortized", 1_000, 999);
        assert!(select_best(&[input], CatalystPolicy::default())
            .expect("valid trial")
            .is_none());
    }

    #[test]
    fn fails_closed_when_any_trial_is_invalid() {
        let good = trial("good", 1_000, 100);
        let mut bad = trial("bad", 1_000, 100);
        bad.correctness_verified = false;

        assert_eq!(
            select_best(&[good, bad], CatalystPolicy::default()).unwrap_err(),
            CatalystError::CorrectnessNotVerified
        );
    }

    #[test]
    fn rejects_zero_elapsed_time() {
        let mut input = trial("zero-time", 1_000, 100);
        input.elapsed_ns = 0;

        assert_eq!(
            assess(&input, CatalystPolicy::default()).unwrap_err(),
            CatalystError::ZeroElapsedTime
        );
    }
}
