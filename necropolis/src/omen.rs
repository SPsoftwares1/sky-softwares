use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Debug, Deserialize)]
pub struct Candidate {
    pub name: String,
    pub compile_passed: bool,
    pub tests_passed: bool,
    pub latency_ms: u64,
    pub cost_microusd: u64,
}

extern "C" {
    fn dk_omen_rank(
        compile_passed: *const u8,
        tests_passed: *const u8,
        latency_ms: *const u64,
        cost_microusd: *const u64,
        count: usize,
        ranked_indices: *mut usize,
    ) -> i32;
}

pub fn rank_file(path: &Path) -> Result<Vec<Candidate>, String> {
    let input = fs::read_to_string(path)
        .map_err(|error| format!("read candidate metrics: {error}"))?;
    let candidates: Vec<Candidate> =
        serde_json::from_str(&input).map_err(|error| format!("parse candidate metrics: {error}"))?;
    rank(candidates)
}

pub fn rank(candidates: Vec<Candidate>) -> Result<Vec<Candidate>, String> {
    if candidates.iter().any(|candidate| candidate.name.trim().is_empty()) {
        return Err("candidate names cannot be empty".into());
    }
    let compile: Vec<u8> = candidates
        .iter()
        .map(|item| u8::from(item.compile_passed))
        .collect();
    let tests: Vec<u8> = candidates
        .iter()
        .map(|item| u8::from(item.tests_passed))
        .collect();
    let latency: Vec<u64> = candidates.iter().map(|item| item.latency_ms).collect();
    let cost: Vec<u64> = candidates.iter().map(|item| item.cost_microusd).collect();
    let mut indices = vec![0usize; candidates.len()];

    let status = unsafe {
        dk_omen_rank(
            compile.as_ptr(),
            tests.as_ptr(),
            latency.as_ptr(),
            cost.as_ptr(),
            candidates.len(),
            indices.as_mut_ptr(),
        )
    };
    if status != 0 {
        return Err(format!("Omen C++ ranking engine failed with status {status}"));
    }
    let mut slots: Vec<Option<Candidate>> = candidates.into_iter().map(Some).collect();
    indices
        .into_iter()
        .map(|index| {
            slots
                .get_mut(index)
                .and_then(Option::take)
                .ok_or_else(|| "Omen engine returned an invalid candidate index".to_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(name: &str, compile: bool, tests: bool, latency: u64, cost: u64) -> Candidate {
        Candidate {
            name: name.into(),
            compile_passed: compile,
            tests_passed: tests,
            latency_ms: latency,
            cost_microusd: cost,
        }
    }

    #[test]
    fn passing_candidates_rank_before_failures_then_latency_and_cost() {
        let ranked = rank(vec![
            candidate("fast-but-fails", true, false, 1, 1),
            candidate("slow-pass", true, true, 40, 20),
            candidate("fast-pass", true, true, 10, 80),
            candidate("compile-fail", false, true, 0, 0),
            candidate("same-latency-cheaper", true, true, 10, 30),
        ]).unwrap();
        let names: Vec<_> = ranked.iter().map(|item| item.name.as_str()).collect();
        assert_eq!(
            names,
            ["same-latency-cheaper", "fast-pass", "slow-pass", "fast-but-fails", "compile-fail"]
        );
    }

    #[test]
    fn rejects_empty_candidate_names() {
        assert!(rank(vec![candidate(" ", true, true, 1, 1)]).is_err());
    }

    #[test]
    fn empty_candidate_set_is_valid() {
        assert!(rank(Vec::new()).unwrap().is_empty());
    }
}
