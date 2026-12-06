use serde::Deserialize;
use std::{env, fs, process::ExitCode};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Queue {
    schema_version: u32,
    generated_on: String,
    purpose: String,
    prospects: Vec<Prospect>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Prospect {
    prospect_id: String,
    company: String,
    prospect_record: String,
    company_source_url: String,
    fit_signal: String,
    decision_maker: DecisionMaker,
    contact_route: ContactRoute,
    discovery: Discovery,
    pilot: Pilot,
    outreach: Outreach,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DecisionMaker {
    role_targets: Vec<String>,
    named_contact: Option<NamedContact>,
    leadership_source_url: Option<String>,
    verification_status: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NamedContact {
    name: String,
    title: String,
    source_url: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContactRoute {
    status: String,
    source_url: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    contact_form_url: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Discovery {
    status: String,
    workflow_frequency_per_week: Option<f64>,
    report_preparation_minutes: Option<f64>,
    baseline_sample_count: u32,
    assisted_sample_count: u32,
    discovery_notes: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pilot {
    qualification: String,
    data_scope_confirmed: bool,
    baseline_measurement_agreed: bool,
    human_review_required: bool,
    production_access_authorized: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Outreach {
    authorized: bool,
    authorized_on: Option<String>,
    authorization_source: Option<String>,
}

fn nonempty(value: &str, field: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        Err(format!("{field} cannot be empty"))
    } else {
        Ok(())
    }
}

fn https(value: &str, field: &str) -> Result<(), String> {
    nonempty(value, field)?;
    if !value.starts_with("https://") {
        return Err(format!("{field} must use HTTPS"));
    }
    Ok(())
}

fn validate(queue: &Queue) -> Result<(), String> {
    if queue.schema_version != 1 {
        return Err(format!(
            "unsupported schema_version: {}",
            queue.schema_version
        ));
    }
    nonempty(&queue.generated_on, "generated_on")?;
    nonempty(&queue.purpose, "purpose")?;
    if queue.prospects.is_empty() {
        return Err("queue must contain at least one prospect".into());
    }

    let mut ids = std::collections::BTreeSet::new();
    for prospect in &queue.prospects {
        nonempty(&prospect.prospect_id, "prospect_id")?;
        nonempty(&prospect.company, "company")?;
        nonempty(&prospect.prospect_record, "prospect_record")?;
        nonempty(&prospect.fit_signal, "fit_signal")?;
        https(&prospect.company_source_url, "company_source_url")?;
        if !ids.insert(&prospect.prospect_id) {
            return Err(format!("duplicate prospect_id: {}", prospect.prospect_id));
        }

        if prospect.decision_maker.role_targets.is_empty() {
            return Err(format!(
                "{}: at least one role target is required",
                prospect.prospect_id
            ));
        }
        for role in &prospect.decision_maker.role_targets {
            nonempty(role, "decision-maker role target")?;
        }
        match &prospect.decision_maker.named_contact {
            Some(person) => {
                nonempty(&person.name, "named contact name")?;
                nonempty(&person.title, "named contact title")?;
                https(&person.source_url, "named contact source_url")?;
            }
            None => {}
        }
        if let Some(url) = &prospect.decision_maker.leadership_source_url {
            https(url, "leadership_source_url")?;
        }
        match (
            prospect.decision_maker.verification_status.as_str(),
            prospect.decision_maker.named_contact.is_some(),
        ) {
            ("VERIFIED_PUBLIC_ROLE", true) | ("ROLE_TARGETS_ONLY", false) => {}
            _ => {
                return Err(format!(
                    "{}: decision-maker verification status does not match named-contact evidence",
                    prospect.prospect_id
                ))
            }
        }

        match prospect.contact_route.status.as_str() {
            "VERIFIED_PUBLIC" => {
                if prospect.contact_route.source_url.is_none()
                    || (prospect.contact_route.email.is_none()
                        && prospect.contact_route.phone.is_none()
                        && prospect.contact_route.contact_form_url.is_none())
                {
                    return Err(format!(
                        "{}: verified contact route needs a source and a public channel",
                        prospect.prospect_id
                    ));
                }
            }
            "NOT_VERIFIED" => {
                if prospect.contact_route.email.is_some()
                    || prospect.contact_route.phone.is_some()
                    || prospect.contact_route.contact_form_url.is_some()
                {
                    return Err(format!(
                        "{}: unverified contact route cannot carry contact details",
                        prospect.prospect_id
                    ));
                }
            }
            value => {
                return Err(format!(
                    "{}: invalid contact route status {value}",
                    prospect.prospect_id
                ))
            }
        }
        if let Some(url) = &prospect.contact_route.source_url {
            https(url, "contact source_url")?;
        }
        if let Some(url) = &prospect.contact_route.contact_form_url {
            https(url, "contact_form_url")?;
        }
        if let Some(email) = &prospect.contact_route.email {
            if !email.contains('@') || email.starts_with('@') || email.ends_with('@') {
                return Err(format!("{}: invalid public email", prospect.prospect_id));
            }
        }

        if prospect
            .discovery
            .workflow_frequency_per_week
            .is_some_and(|value| !value.is_finite() || value <= 0.0)
        {
            return Err(format!(
                "{}: workflow frequency must be finite and positive",
                prospect.prospect_id
            ));
        }
        if prospect
            .discovery
            .report_preparation_minutes
            .is_some_and(|value| !value.is_finite() || value <= 0.0)
        {
            return Err(format!(
                "{}: preparation minutes must be finite and positive",
                prospect.prospect_id
            ));
        }
        match prospect.discovery.status.as_str() {
            "NOT_STARTED" | "SCHEDULED" | "IN_PROGRESS" | "COMPLETE" | "NO_FIT" => {}
            value => {
                return Err(format!(
                    "{}: invalid discovery status {value}",
                    prospect.prospect_id
                ))
            }
        }
        if prospect.discovery.status == "COMPLETE"
            && (prospect.discovery.baseline_sample_count == 0
                || prospect
                    .discovery
                    .discovery_notes
                    .as_deref()
                    .is_none_or(|notes| notes.trim().is_empty()))
        {
            return Err(format!(
                "{}: completed discovery requires a baseline sample and notes",
                prospect.prospect_id
            ));
        }

        match prospect.pilot.qualification.as_str() {
            "NOT_ASSESSED" | "NEEDS_DISCOVERY" | "QUALIFIED" | "DISQUALIFIED" => {}
            value => {
                return Err(format!(
                    "{}: invalid pilot qualification {value}",
                    prospect.prospect_id
                ))
            }
        }
        if prospect.pilot.qualification == "QUALIFIED"
            && (prospect.discovery.status != "COMPLETE"
                || prospect.discovery.workflow_frequency_per_week.is_none()
                || prospect.discovery.report_preparation_minutes.is_none()
                || prospect.discovery.baseline_sample_count == 0
                || !prospect.pilot.data_scope_confirmed
                || !prospect.pilot.baseline_measurement_agreed
                || !prospect.pilot.human_review_required)
        {
            return Err(format!(
                "{}: pilot qualification requires completed discovery, measured workflow, baseline sample, confirmed data scope, agreed measurement, and human review",
                prospect.prospect_id
            ));
        }
        if prospect.pilot.production_access_authorized {
            return Err(format!(
                "{}: this pilot queue forbids production access",
                prospect.prospect_id
            ));
        }

        if prospect.outreach.authorized
            != (prospect.outreach.authorized_on.is_some()
                && prospect.outreach.authorization_source.is_some())
        {
            return Err(format!(
                "{}: outreach authorization requires both date and source",
                prospect.prospect_id
            ));
        }
        if let Some(source) = &prospect.outreach.authorization_source {
            https(source, "authorization_source")?;
        }
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let path = args
        .next()
        .ok_or_else(|| "usage: blight-discovery-queue <queue.json>".to_string())?;
    if args.next().is_some() {
        return Err("too many arguments".into());
    }

    let bytes = fs::read(&path).map_err(|error| format!("cannot read {path}: {error}"))?;
    if bytes.len() > 1_048_576 {
        return Err("queue exceeds 1 MiB".into());
    }
    let queue: Queue =
        serde_json::from_slice(&bytes).map_err(|error| format!("invalid queue JSON: {error}"))?;
    validate(&queue)?;

    println!(
        "BLIGHT DISCOVERY QUEUE v{} | {} prospects",
        queue.schema_version,
        queue.prospects.len()
    );
    for prospect in &queue.prospects {
        println!(
            "{} | {} | decision_maker={} | discovery={} | baseline={} | assisted={} | notes={} | contact={} | pilot={} | outreach={}",
            prospect.prospect_id,
            prospect.company,
            prospect.decision_maker.verification_status,
            prospect.discovery.status,
            prospect.discovery.baseline_sample_count,
            prospect.discovery.assisted_sample_count,
            if prospect.discovery.discovery_notes.is_some() { "PRESENT" } else { "EMPTY" },
            prospect.contact_route.status,
            prospect.pilot.qualification,
            if prospect.outreach.authorized { "AUTHORIZED" } else { "NOT_AUTHORIZED" }
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("blight-discovery-queue: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Queue {
        serde_json::from_str(include_str!(
            "../../../prospects/us-msp/discovery-queue.json"
        ))
        .unwrap()
    }

    #[test]
    fn queue_fixture_is_schema_valid() {
        let queue = fixture();
        validate(&queue).unwrap();
        assert_eq!(queue.prospects.len(), 20);
    }

    #[test]
    fn pilot_cannot_be_qualified_without_measured_discovery() {
        let mut queue = fixture();
        queue.prospects[0].pilot.qualification = "QUALIFIED".into();
        assert!(validate(&queue)
            .unwrap_err()
            .contains("pilot qualification requires completed discovery"));
    }

    #[test]
    fn production_access_is_never_authorized_by_this_queue() {
        let mut queue = fixture();
        queue.prospects[0].pilot.production_access_authorized = true;
        assert!(validate(&queue)
            .unwrap_err()
            .contains("forbids production access"));
    }

    #[test]
    fn outreach_authorization_requires_auditable_source_and_date() {
        let mut queue = fixture();
        queue.prospects[0].outreach.authorized = true;
        assert!(validate(&queue)
            .unwrap_err()
            .contains("requires both date and source"));
    }

    #[test]
    fn rejects_duplicate_prospect_ids() {
        let mut queue = fixture();
        queue.prospects[1].prospect_id = queue.prospects[0].prospect_id.clone();
        assert!(validate(&queue)
            .unwrap_err()
            .contains("duplicate prospect_id"));
    }
}
