use dk_symbolic::{KnowledgeBase, Limits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut knowledge = KnowledgeBase::new();

    // These facts must come from trusted, typed runtime state. A language
    // model may propose a task, but it cannot assert authorization itself.
    knowledge.add_fact("task_received");
    knowledge.add_fact("repository_snapshot_verified");
    knowledge.add_fact("worker_identity_verified");
    knowledge.add_fact("requested_capability_registered");
    knowledge.add_fact("execution_budget_reserved");

    knowledge.add_rule(
        "validate_task_inputs",
        &["task_received", "repository_snapshot_verified"],
        "task_validated",
    )?;
    knowledge.add_rule(
        "authorize_worker",
        &[
            "worker_identity_verified",
            "requested_capability_registered",
            "execution_budget_reserved",
        ],
        "worker_authorized",
    )?;
    knowledge.add_rule(
        "grant_execution_permit",
        &["task_validated", "worker_authorized"],
        "execution_permitted",
    )?;

    let result = knowledge.infer(Limits::default())?;
    for step in &result.proof {
        println!(
            "round={} rule={} premises={:?} conclusion={}",
            step.round, step.rule, step.premises, step.conclusion
        );
    }

    let permitted = result.facts.iter().any(|fact| fact == "execution_permitted");
    println!("execution_permitted={permitted}");
    Ok(())
}
