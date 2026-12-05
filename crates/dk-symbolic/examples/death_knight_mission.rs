//! Demonstrate the integrated SHADOW-to-Necropolis mission policy.

use dk_symbolic::mission::{MissionEvidence, MissionPolicy};
use dk_symbolic::Limits;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // In production, trusted SHADOW, identity, capability and budget
    // adapters populate this structure after validating their source data.
    let evidence = MissionEvidence {
        mission_schema_valid: true,
        capability_graph_acyclic: true,
        artifacts_have_acceptance_checks: true,
        worker_identity_verified: true,
        capability_allowlist_match: true,
        resource_budget_reserved: true,
        operator_approval_recorded: true,
    };

    let decision = MissionPolicy::evaluate(evidence, Limits::default())?;
    for step in &decision.proof {
        println!(
            "round={} rule={} premises={:?} conclusion={}",
            step.round, step.rule, step.premises, step.conclusion
        );
    }
    println!("mission_permitted={}", decision.permitted);
    Ok(())
}
