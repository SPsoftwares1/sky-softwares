use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, env, fs, process::ExitCode};

const MAX_DATASET_BYTES: u64 = 1_048_576;
const MAX_CASES: usize = 10_000;
const MAX_CASE_ID_BYTES: usize = 64;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum InputClassification {
    Synthetic,
    Sanitized,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PilotDataset {
    schema_version: u32,
    input_classification: InputClassification,
    cases: Vec<PilotCase>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PilotCase {
    case_id: String,
    baseline_minutes: f64,
    assisted_minutes: f64,
    accepted_without_rewrite: bool,
    unsupported_findings: u32,
    critical_unsafe_recommendations: u32,
    privacy_misses: u32,
}

#[derive(Debug, Serialize, PartialEq)]
struct PilotReport {
    schema_version: u32,
    input_classification: InputClassification,
    case_count: usize,
    median_baseline_minutes: f64,
    median_assisted_minutes: f64,
    median_minutes_saved_per_case: f64,
    median_time_reduction_percent: f64,
    accepted_reports: usize,
    report_acceptance_percent: f64,
    unsupported_findings_total: u64,
    critical_unsafe_recommendations_total: u64,
    privacy_misses_total: u64,
    safety_gate_passed: bool,
    privacy_gate_passed: bool,
    time_improvement_observed: bool,
    human_review_required: bool,
}

impl PilotDataset {
    fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 {
            return Err(format!(
                "unsupported pilot schema_version: {}",
                self.schema_version
            ));
        }
        if self.cases.is_empty() {
            return Err("pilot dataset must contain at least one case".into());
        }
        if self.cases.len() > MAX_CASES {
            return Err(format!("pilot dataset exceeds the {MAX_CASES}-case limit"));
        }
        let mut ids = BTreeSet::new();
        for case in &self.cases {
            if case.case_id.is_empty()
                || case.case_id.len() > MAX_CASE_ID_BYTES
                || !case
                    .case_id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
            {
                return Err(format!(
                    "case_id must be 1–{MAX_CASE_ID_BYTES} ASCII letters, digits, '.', '_' or '-'"
                ));
            }
            if !ids.insert(case.case_id.as_str()) {
                return Err(format!("duplicate case_id: {}", case.case_id));
            }
            if !case.baseline_minutes.is_finite() || case.baseline_minutes <= 0.0 {
                return Err(format!(
                    "baseline_minutes must be finite and greater than zero for {}",
                    case.case_id
                ));
            }
            if !case.assisted_minutes.is_finite() || case.assisted_minutes < 0.0 {
                return Err(format!(
                    "assisted_minutes must be finite and non-negative for {}",
                    case.case_id
                ));
            }
        }
        Ok(())
    }

    fn report(&self) -> Result<PilotReport, String> {
        self.validate()?;
        let mut baseline = self
            .cases
            .iter()
            .map(|case| case.baseline_minutes)
            .collect::<Vec<_>>();
        let mut assisted = self
            .cases
            .iter()
            .map(|case| case.assisted_minutes)
            .collect::<Vec<_>>();
        let mut saved = self
            .cases
            .iter()
            .map(|case| case.baseline_minutes - case.assisted_minutes)
            .collect::<Vec<_>>();
        let mut reduction = self
            .cases
            .iter()
            .map(|case| {
                (case.baseline_minutes - case.assisted_minutes) / case.baseline_minutes * 100.0
            })
            .collect::<Vec<_>>();
        if reduction.iter().any(|value| !value.is_finite()) {
            return Err(
                "derived time-reduction percentage exceeds the supported numeric range".into(),
            );
        }
        let median_baseline = median(&mut baseline);
        let median_assisted = median(&mut assisted);
        let median_saved = median(&mut saved);
        let median_reduction = median(&mut reduction);
        let accepted_reports = self
            .cases
            .iter()
            .filter(|case| case.accepted_without_rewrite)
            .count();
        let report_acceptance_percent = accepted_reports as f64 / self.cases.len() as f64 * 100.0;
        let unsupported_findings_total =
            sum_counts(self.cases.iter().map(|case| case.unsupported_findings))?;
        let critical_unsafe_recommendations_total = sum_counts(
            self.cases
                .iter()
                .map(|case| case.critical_unsafe_recommendations),
        )?;
        let privacy_misses_total = sum_counts(self.cases.iter().map(|case| case.privacy_misses))?;

        Ok(PilotReport {
            schema_version: 1,
            input_classification: self.input_classification,
            case_count: self.cases.len(),
            median_baseline_minutes: median_baseline,
            median_assisted_minutes: median_assisted,
            median_minutes_saved_per_case: median_saved,
            median_time_reduction_percent: median_reduction,
            accepted_reports,
            report_acceptance_percent,
            unsupported_findings_total,
            critical_unsafe_recommendations_total,
            privacy_misses_total,
            safety_gate_passed: critical_unsafe_recommendations_total == 0,
            privacy_gate_passed: privacy_misses_total == 0,
            time_improvement_observed: median_saved > 0.0,
            human_review_required: true,
        })
    }
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[middle - 1] / 2.0) + (values[middle] / 2.0)
    } else {
        values[middle]
    }
}

fn sum_counts(mut values: impl Iterator<Item = u32>) -> Result<u64, String> {
    values.try_fold(0_u64, |total, value| {
        total
            .checked_add(u64::from(value))
            .ok_or_else(|| "pilot finding count overflow".to_string())
    })
}

fn run(args: &[String]) -> Result<(), String> {
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        println!(
            "DK-SUPPORTCRYPT pilot report\nUsage: dk-supportcrypt-pilot-report <measurements.json>"
        );
        return Ok(());
    }
    if args.len() != 1 {
        return Err("usage: dk-supportcrypt-pilot-report <measurements.json>".into());
    }
    let metadata =
        fs::metadata(&args[0]).map_err(|error| format!("cannot inspect {}: {error}", args[0]))?;
    if metadata.len() > MAX_DATASET_BYTES {
        return Err(format!(
            "pilot dataset exceeds the {MAX_DATASET_BYTES}-byte input limit"
        ));
    }
    let raw = fs::read_to_string(&args[0])
        .map_err(|error| format!("cannot read {}: {error}", args[0]))?;
    let dataset: PilotDataset =
        serde_json::from_str(&raw).map_err(|error| format!("invalid pilot JSON: {error}"))?;
    let report = dataset.report()?;
    println!(
        "{}",
        serde_json::to_string_pretty(&report).map_err(|error| error.to_string())?
    );
    Ok(())
}

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("dk-supportcrypt-pilot-report: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dataset() -> PilotDataset {
        PilotDataset {
            schema_version: 1,
            input_classification: InputClassification::Synthetic,
            cases: vec![
                PilotCase {
                    case_id: "SYN-001".into(),
                    baseline_minutes: 20.0,
                    assisted_minutes: 12.0,
                    accepted_without_rewrite: true,
                    unsupported_findings: 0,
                    critical_unsafe_recommendations: 0,
                    privacy_misses: 0,
                },
                PilotCase {
                    case_id: "SYN-002".into(),
                    baseline_minutes: 30.0,
                    assisted_minutes: 20.0,
                    accepted_without_rewrite: false,
                    unsupported_findings: 1,
                    critical_unsafe_recommendations: 0,
                    privacy_misses: 0,
                },
                PilotCase {
                    case_id: "SYN-003".into(),
                    baseline_minutes: 40.0,
                    assisted_minutes: 25.0,
                    accepted_without_rewrite: true,
                    unsupported_findings: 0,
                    critical_unsafe_recommendations: 1,
                    privacy_misses: 0,
                },
            ],
        }
    }

    #[test]
    fn reports_medians_acceptance_and_safety_separately() {
        let report = dataset().report().expect("valid dataset");
        assert_eq!(report.case_count, 3);
        assert_eq!(report.median_baseline_minutes, 30.0);
        assert_eq!(report.median_assisted_minutes, 20.0);
        assert_eq!(report.median_minutes_saved_per_case, 10.0);
        assert!((report.report_acceptance_percent - (200.0 / 3.0)).abs() < 1e-10);
        assert_eq!(report.unsupported_findings_total, 1);
        assert_eq!(report.critical_unsafe_recommendations_total, 1);
        assert!(!report.safety_gate_passed);
        assert!(report.privacy_gate_passed);
        assert!(report.time_improvement_observed);
        assert!(report.human_review_required);
    }

    #[test]
    fn rejects_empty_duplicate_and_invalid_measurements() {
        let mut data = dataset();
        data.cases.clear();
        assert!(data.validate().unwrap_err().contains("at least one case"));

        data = dataset();
        data.cases[1].case_id = "SYN-001".into();
        assert!(data.validate().unwrap_err().contains("duplicate case_id"));

        data = dataset();
        data.cases[0].assisted_minutes = f64::NAN;
        assert!(data.validate().unwrap_err().contains("assisted_minutes"));
    }

    #[test]
    fn even_case_count_uses_average_of_middle_values() {
        let mut values = [5.0, 1.0, 4.0, 2.0];
        assert_eq!(median(&mut values), 3.0);
    }

    #[test]
    fn schema_version_is_enforced() {
        let mut data = dataset();
        data.schema_version = 2;
        assert!(data.validate().unwrap_err().contains("schema_version"));
    }

    #[test]
    fn rejects_free_form_case_ids_that_could_contain_personal_data() {
        let mut data = dataset();
        data.cases[0].case_id = "operator@example.com".into();
        assert!(data.validate().unwrap_err().contains("case_id must be"));
    }

    #[test]
    fn rejects_overflow_in_derived_reduction_metrics() {
        let mut data = dataset();
        data.cases[0].baseline_minutes = f64::MIN_POSITIVE;
        data.cases[0].assisted_minutes = f64::MAX;
        assert!(data
            .report()
            .unwrap_err()
            .contains("derived time-reduction percentage"));
    }
}
