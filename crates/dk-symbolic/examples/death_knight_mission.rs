//! SHADOW mission facts are grounded into Necropolis policy before scheduling.

use dk_symbolic::{KnowledgeBase, Limits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut kb = KnowledgeBase::new();

    // These facts are asserted only after trusted adapters validate the inputs.
    kb.add_fact("mission_schema_valid");
    kb.add_fact("capability_graph_acyclic");
    kb.add_fact("artifacts_have_acceptance_checks");
    kb.add_fact("worker_identity_verified");
    kb.add_fact("capability_allowlist_match");
    kb.add_fact("resource_budget_reserved");
    kb.add_fact("operator_approval_recorded");

    kb.add_rule(
        "validate_mission",
        &["mission_schema_valid", "capability_graph_acyclic"],
        "mission_validated",
    )?;
    kb.add_rule(
        "validate_work_packages",
        &["artifacts_have_acceptance_checks", "mission_validated"],
        "work_packages_validated",
    )?;
    kb.add_rule(
        "authorize_execution",
        &[
            "worker_identity_verified",
            "capability_allowlist_match",
            "resource_budget_reserved",
            "operator_approval_recorded",
        ],
        "execution_authorized",
    )?;
    kb.add_rule(
        "issue_mission_permit",
        &["work_packages_validated", "execution_authorized"],
        "mission_permitted",
    )?;

    let result = kb.infer(Limits::default())?;
    for step in &result.proof {
        println!(
            "round={} rule={} premises={:?} conclusion={}",
            step.round, step.rule, step.premises, step.conclusion
        );
    }
    let permitted = result.facts.iter().any(|fact| fact == "mission_permitted");
    println!("mission_permitted={permitted}");
    Ok(())
}
