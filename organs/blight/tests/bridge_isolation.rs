use blight_asset_factory::{build_deterministic_packet_asset, run_factory_batch};
use blight_engine::{
    ApplicationStatus, CommercialOpportunity, CommercialStage, EmploymentOpportunity,
    EmploymentType, Evidence, EvidenceLevel, NewOpportunity, Opportunity, OpportunityKind,
};
use std::{
    env, fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

fn temp_dir() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    env::temp_dir().join(format!("blight-packet-{}-{nonce}", std::process::id()))
}

fn employment(status: ApplicationStatus, all_gates: bool, primary_source: bool) -> Opportunity {
    let evidence = if primary_source {
        vec![Evidence {
            source_url: "https://employer.example/jobs/42".into(),
            observed_on: "2026-12-05".into(),
            claim: "Official employer listing".into(),
            level: EvidenceLevel::Primary,
        }]
    } else {
        vec![Evidence {
            source_url: "https://aggregator.example/jobs/42".into(),
            observed_on: "2026-12-05".into(),
            claim: "Third-party listing without employer source".into(),
            level: EvidenceLevel::Corroborated,
        }]
    };
    NewOpportunity {
        source_url: "https://employer.example/jobs/42".into(),
        verified_on: "2026-12-05".into(),
        evidence,
        kind: OpportunityKind::Employment(EmploymentOpportunity {
            employer: "Example Systems".into(),
            role: "Junior Systems Support Engineer".into(),
            pay_range: Some("$45,000-$65,000".into()),
            remote_scope: "Remote US".into(),
            experience_requirement: Some("0-2 years".into()),
            remote_us_eligibility_verified: all_gates,
            employer_source_verified: all_gates,
            compensation_verified: all_gates,
            experience_requirement_verified: all_gates,
            employment_type: EmploymentType::FullTime,
            application_status: status,
        }),
    }
    .into_opportunity()
    .expect("valid ledger record")
}

fn commercial(stage: CommercialStage) -> Opportunity {
    NewOpportunity {
        source_url: "https://buyer.example/opportunity".into(),
        verified_on: "2026-12-05".into(),
        evidence: vec![Evidence {
            source_url: "https://buyer.example/opportunity".into(),
            observed_on: "2026-12-05".into(),
            claim: "Commercial record".into(),
            level: EvidenceLevel::Primary,
        }],
        kind: OpportunityKind::Commercial(CommercialOpportunity {
            buyer: "Example Buyer".into(),
            problem: "Manual incident reporting".into(),
            proposed_solution: "Evidence-backed support automation".into(),
            commercial_stage: stage,
            pricing_hypothesis: Some("Fixed-scope pilot".into()),
            measured_revenue_cents: 0,
        }),
    }
    .into_opportunity()
    .expect("valid commercial ledger record")
}

#[test]
fn commercial_domains_never_reach_the_asset_builder() {
    let records = [
        commercial(CommercialStage::Prospect),
        commercial(CommercialStage::PilotProposed),
        commercial(CommercialStage::PilotPaid),
        commercial(CommercialStage::Customer),
        commercial(CommercialStage::RevenueRecognized),
    ];
    let output = temp_dir();
    let (manifests, rejected) = run_factory_batch(&records, &output).expect("batch build");
    assert!(manifests.is_empty());
    assert_eq!(rejected.len(), records.len());
    assert!(rejected.iter().all(|reason| matches!(
        reason,
        blight_engine::bridge::BridgeRejection::DomainBoundaryViolation { .. }
    )));
    assert!(!output.exists());
}

#[test]
fn legacy_json_missing_evidence_flags_is_rejected() {
    let mut legacy = serde_json::to_value(employment(ApplicationStatus::ReadyToApply, true, true))
        .expect("serialize employment");
    let details = legacy
        .get_mut("kind")
        .and_then(|kind| kind.get_mut("details"))
        .expect("employment details");
    details
        .as_object_mut()
        .expect("details object")
        .remove("remote_us_eligibility_verified");
    details
        .as_object_mut()
        .expect("details object")
        .remove("employer_source_verified");
    details
        .as_object_mut()
        .expect("details object")
        .remove("compensation_verified");
    details
        .as_object_mut()
        .expect("details object")
        .remove("experience_requirement_verified");

    let parsed: Opportunity = serde_json::from_value(legacy).expect("legacy record defaults flags");
    let output = temp_dir();
    let (manifests, rejected) = run_factory_batch(&[parsed], &output).expect("batch build");
    assert!(manifests.is_empty());
    assert_eq!(rejected.len(), 1);
    assert!(!output.exists());
}

#[test]
fn ready_record_without_primary_source_is_rejected() {
    let mut legacy = serde_json::to_value(employment(ApplicationStatus::ReadyToApply, true, true))
        .expect("serialize valid employment");
    legacy["evidence"][0]["level"] = serde_json::Value::String("CORROBORATED".into());
    let record: Opportunity =
        serde_json::from_value(legacy).expect("legacy record without primary evidence");
    let output = temp_dir();
    let (manifests, rejected) = run_factory_batch(&[record], &output).expect("batch build");
    assert!(manifests.is_empty());
    assert_eq!(rejected.len(), 1);
    assert!(!output.exists());
}

#[test]
fn rejects_unparseable_compensation_even_when_verification_flag_is_true() {
    let mut raw = serde_json::to_value(employment(
        ApplicationStatus::ReadyToApply,
        true,
        true,
    ))
    .expect("serialize valid employment");
    raw["kind"]["details"]["pay_range"] =
        serde_json::Value::String("EUR 45,000-65,000".into());
    let record: Opportunity =
        serde_json::from_value(raw).expect("deserialize malformed compensation record");
    let output = temp_dir();
    let (manifests, rejected) =
        run_factory_batch(&[record], &output).expect("batch build");
    assert!(manifests.is_empty());
    assert!(matches!(
        rejected.as_slice(),
        [blight_engine::bridge::BridgeRejection::FailedEvidenceGates {
            compensation: true,
            has_pay_range: false,
            ..
        }]
    ));
    assert!(!output.exists());
}

#[test]
fn non_ready_employment_is_rejected() {
    let record = employment(ApplicationStatus::New, true, true);
    let output = temp_dir();
    let (manifests, rejected) = run_factory_batch(&[record], &output).expect("batch build");
    assert!(manifests.is_empty());
    assert_eq!(rejected.len(), 1);
    assert!(!output.exists());
}

#[test]
fn verified_employment_builds_deterministic_local_packet_without_submission() {
    let record = employment(ApplicationStatus::ReadyToApply, true, true);
    let output = temp_dir();
    let (manifests, rejected) =
        run_factory_batch(std::slice::from_ref(&record), &output).expect("batch build");
    assert!(rejected.is_empty());
    assert_eq!(manifests.len(), 1);
    assert!(!manifests[0].external_submission_performed);
    let first = fs::read(&manifests[0].output_bundle_path).expect("packet exists");
    let packet: serde_json::Value = serde_json::from_slice(&first).expect("valid packet JSON");
    assert_eq!(packet["employer"], "Example Systems");
    assert_eq!(packet["pay_range"]["min_usd"], 45_000);
    assert_eq!(packet["pay_range"]["max_usd"], 65_000);
    assert!(packet.get("measured_revenue_cents").is_none());

    let (again, rejected_again) =
        run_factory_batch(&[record], &output).expect("repeat batch build");
    assert!(rejected_again.is_empty());
    let second =
        fs::read(&again[0].output_bundle_path).expect("packet overwritten deterministically");
    assert_eq!(first, second);
    let _ = fs::remove_dir_all(output);
}

#[test]
fn packet_builder_requires_verified_newtype_not_raw_opportunity() {
    let _builder: fn(
        &blight_engine::bridge::VerifiedEmploymentPacket,
        &std::path::Path,
    ) -> Result<_, _> = build_deterministic_packet_asset;
}
