//! Evidence-gated mission authorization for the Death Knight control plane.
//!
//! This module consumes booleans produced by trusted validators. It does not
//! parse model output or treat a planner's claims as authenticated evidence.

use crate::{EngineError, InferenceResult, KnowledgeBase, Limits, ProofStep};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MissionEvidence {
    pub mission_schema_valid: bool,
    pub capability_graph_acyclic: bool,
    pub artifacts_have_acceptance_checks: bool,
    pub worker_identity_verified: bool,
    pub capability_allowlist_match: bool,
    pub resource_budget_reserved: bool,
    pub operator_approval_recorded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionDecision {
    pub permitted: bool,
    pub proof: Vec<ProofStep>,
    pub derived_facts: Vec<String>,
    pub inference_rounds: usize,
}

pub struct MissionPolicy;

impl MissionPolicy {
    pub fn evaluate(
        evidence: MissionEvidence,
        limits: Limits,
    ) -> Result<MissionDecision, EngineError> {
        Self::evaluate_with_mode(evidence, limits, true)
    }

    /// Lower-allocation decision path for callers that do not need a proof.
    pub fn evaluate_fast(
        evidence: MissionEvidence,
        limits: Limits,
    ) -> Result<MissionDecision, EngineError> {
        Self::evaluate_with_mode(evidence, limits, false)
    }

    fn evaluate_with_mode(
        evidence: MissionEvidence,
        limits: Limits,
        include_proof: bool,
    ) -> Result<MissionDecision, EngineError> {
        let mut knowledge = KnowledgeBase::new();
        add_if(&mut knowledge, evidence.mission_schema_valid, "mission_schema_valid");
        add_if(&mut knowledge, evidence.capability_graph_acyclic, "capability_graph_acyclic");
        add_if(
            &mut knowledge,
            evidence.artifacts_have_acceptance_checks,
            "artifacts_have_acceptance_checks",
        );
        add_if(&mut knowledge, evidence.worker_identity_verified, "worker_identity_verified");
        add_if(
            &mut knowledge,
            evidence.capability_allowlist_match,
            "capability_allowlist_match",
        );
        add_if(&mut knowledge, evidence.resource_budget_reserved, "resource_budget_reserved");
        add_if(
            &mut knowledge,
            evidence.operator_approval_recorded,
            "operator_approval_recorded",
        );

        knowledge.add_rule(
            "validate_mission",
            &["mission_schema_valid", "capability_graph_acyclic"],
            "mission_validated",
        )?;
        knowledge.add_rule(
            "validate_work_packages",
            &["artifacts_have_acceptance_checks", "mission_validated"],
            "work_packages_validated",
        )?;
        knowledge.add_rule(
            "authorize_execution",
            &[
                "worker_identity_verified",
                "capability_allowlist_match",
                "resource_budget_reserved",
                "operator_approval_recorded",
            ],
            "execution_authorized",
        )?;
        knowledge.add_rule(
            "issue_mission_permit",
            &["work_packages_validated", "execution_authorized"],
            "mission_permitted",
        )?;

        let result = if include_proof {
            knowledge.infer(limits)?
        } else {
            knowledge.infer_fast(limits)?
        };
        Ok(decision_from(result))
    }
}

fn add_if(knowledge: &mut KnowledgeBase, condition: bool, fact: &str) {
    if condition {
        knowledge.add_fact(fact);
    }
}

fn decision_from(result: InferenceResult) -> MissionDecision {
    let permitted = result.facts.iter().any(|fact| fact == "mission_permitted");
    MissionDecision {
        permitted,
        proof: result.proof,
        derived_facts: result.facts,
        inference_rounds: result.rounds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn complete_evidence() -> MissionEvidence {
        MissionEvidence {
            mission_schema_valid: true,
            capability_graph_acyclic: true,
            artifacts_have_acceptance_checks: true,
            worker_identity_verified: true,
            capability_allowlist_match: true,
            resource_budget_reserved: true,
            operator_approval_recorded: true,
        }
    }

    #[test]
    fn complete_evidence_derives_permit_and_proof() {
        let decision = MissionPolicy::evaluate(complete_evidence(), Limits::default()).unwrap();
        assert!(decision.permitted);
        assert_eq!(decision.proof.len(), 4);
        assert!(decision.derived_facts.iter().any(|fact| fact == "mission_permitted"));
    }

    #[test]
    fn missing_operator_approval_fails_closed() {
        let mut evidence = complete_evidence();
        evidence.operator_approval_recorded = false;
        let decision = MissionPolicy::evaluate(evidence, Limits::default()).unwrap();
        assert!(!decision.permitted);
    }

    #[test]
    fn missing_capability_registration_fails_closed() {
        let mut evidence = complete_evidence();
        evidence.capability_allowlist_match = false;
        let decision = MissionPolicy::evaluate(evidence, Limits::default()).unwrap();
        assert!(!decision.permitted);
    }

    #[test]
    fn fast_policy_matches_proof_enabled_policy() {
        let evidence = complete_evidence();
        let full = MissionPolicy::evaluate(evidence, Limits::default()).unwrap();
        let fast = MissionPolicy::evaluate_fast(evidence, Limits::default()).unwrap();
        assert_eq!(full.permitted, fast.permitted);
        assert_eq!(full.derived_facts, fast.derived_facts);
        assert_eq!(fast.proof.len(), 0);
    }

    #[test]
    fn malformed_or_incomplete_mission_cannot_be_permitted() {
        let evidence = MissionEvidence {
            mission_schema_valid: true,
            worker_identity_verified: true,
            capability_allowlist_match: true,
            resource_budget_reserved: true,
            operator_approval_recorded: true,
            ..MissionEvidence::default()
        };
        let decision = MissionPolicy::evaluate(evidence, Limits::default()).unwrap();
        assert!(!decision.permitted);
    }
}
