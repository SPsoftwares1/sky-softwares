//! Maps structured employer JobPosting extraction into Blight's employment ledger.
//!
//! Extraction is not treated as independent verification: employer-source,
//! compensation, and experience gates remain false until separate evidence checks.

use blight_engine::{
    ApplicationStatus, EmploymentOpportunity, EmploymentType, Evidence, EvidenceLevel,
    NewOpportunity, OpportunityKind,
};
use blight_job_extractor::{
    extract_job_posting, ExtractError, JobPosting, Salary, UsRemoteEligibility,
};
use serde_json::Value;
use std::fmt;

#[derive(Debug)]
pub enum AdapterError {
    Extraction(ExtractError),
}

impl fmt::Display for AdapterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Extraction(error) => write!(formatter, "JobPosting extraction failed: {error}"),
        }
    }
}

impl std::error::Error for AdapterError {}

impl From<ExtractError> for AdapterError {
    fn from(error: ExtractError) -> Self {
        Self::Extraction(error)
    }
}

/// Extracts a supplied JSON-LD document and maps it into a new employment record.
/// The caller supplies the observation date; no system clock or network is used.
pub fn extract_to_opportunity(
    document: &Value,
    source_url: &str,
    observed_on: &str,
) -> Result<NewOpportunity, AdapterError> {
    let posting = extract_job_posting(document, source_url)?;
    Ok(map_job_posting(&posting, observed_on))
}

/// Converts extracted fields without upgrading extraction into employer or pay verification.
pub fn map_job_posting(posting: &JobPosting, observed_on: &str) -> NewOpportunity {
    let remote_verified =
        posting.remote_us_eligibility == UsRemoteEligibility::VerifiedUsRemote;
    let remote_scope = if remote_verified {
        "TELECOMMUTE; applicant location requirements explicitly include the United States"
    } else {
        "US remote eligibility unverified from supplied JobPosting fields"
    };

    NewOpportunity {
        source_url: posting.source_url.clone(),
        verified_on: observed_on.to_owned(),
        evidence: vec![Evidence {
            source_url: posting.source_url.clone(),
            observed_on: observed_on.to_owned(),
            claim: "Schema.org JobPosting fields extracted; employer source, compensation, and experience verification remain independent gates".to_owned(),
            level: EvidenceLevel::Unverified,
        }],
        kind: OpportunityKind::Employment(EmploymentOpportunity {
            employer: posting.employer.clone(),
            role: posting.title.clone(),
            pay_range: posting.salary.as_ref().and_then(format_salary),
            remote_scope: remote_scope.to_owned(),
            experience_requirement: posting.experience_requirement.clone(),
            remote_us_eligibility_verified: remote_verified,
            employer_source_verified: false,
            compensation_verified: false,
            experience_requirement_verified: false,
            employment_type: map_employment_type(posting.employment_type.as_deref()),
            application_status: ApplicationStatus::New,
        }),
    }
}

fn format_salary(salary: &Salary) -> Option<String> {
    let mut fields = Vec::with_capacity(3);
    if let Some(currency) = salary
        .currency
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        fields.push(currency.to_owned());
    }

    let range = match (salary.minimum.as_deref(), salary.maximum.as_deref()) {
        (Some(minimum), Some(maximum)) => Some(format!("{minimum}-{maximum}")),
        (Some(minimum), None) => Some(format!("minimum {minimum}")),
        (None, Some(maximum)) => Some(format!("maximum {maximum}")),
        (None, None) => None,
    };
    if let Some(range) = range {
        fields.push(range);
    }
    if let Some(unit) = salary
        .unit
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        fields.push(unit.to_owned());
    }

    (!fields.is_empty()).then(|| fields.join(" "))
}

fn map_employment_type(value: Option<&str>) -> EmploymentType {
    match value
        .unwrap_or_default()
        .trim()
        .to_ascii_uppercase()
        .as_str()
    {
        "FULL_TIME" => EmploymentType::FullTime,
        "PART_TIME" => EmploymentType::PartTime,
        "CONTRACT" | "CONTRACTOR" => EmploymentType::Contract,
        "TEMPORARY" => EmploymentType::Temporary,
        "FREELANCE" => EmploymentType::Freelance,
        _ => EmploymentType::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SOURCE: &str = "https://careers.example.com/jobs/systems-engineer";
    const OBSERVED: &str = "2026-12-19";

    fn posting() -> Value {
        json!({
            "@context": "https://schema.org",
            "@type": "https://schema.org/JobPosting",
            "title": "Senior Systems Engineer",
            "hiringOrganization": { "@type": "Organization", "name": "Example Systems" },
            "jobLocationType": "TELECOMMUTE",
            "applicantLocationRequirements": { "@type": "Country", "name": "United States" },
            "employmentType": "FULL_TIME",
            "experienceRequirements": "Seven years of systems engineering",
            "baseSalary": {
                "@type": "MonetaryAmount",
                "currency": "USD",
                "value": {
                    "@type": "QuantitativeValue",
                    "minValue": 180000,
                    "maxValue": 240000,
                    "unitText": "YEAR"
                }
            }
        })
    }

    fn employment(item: &NewOpportunity) -> &EmploymentOpportunity {
        match &item.kind {
            OpportunityKind::Employment(job) => job,
            OpportunityKind::Commercial(_) => panic!("adapter must only produce employment"),
        }
    }

    #[test]
    fn maps_job_posting_into_new_employment_record() {
        let item = extract_to_opportunity(&posting(), SOURCE, OBSERVED).unwrap();
        let job = employment(&item);
        assert_eq!(job.employer, "Example Systems");
        assert_eq!(job.role, "Senior Systems Engineer");
        assert_eq!(job.employment_type, EmploymentType::FullTime);
        assert_eq!(job.application_status, ApplicationStatus::New);
        assert_eq!(item.verified_on, OBSERVED);
        assert_eq!(item.source_url, SOURCE);
    }

    #[test]
    fn preserves_salary_currency_range_and_unit_without_conversion() {
        let item = extract_to_opportunity(&posting(), SOURCE, OBSERVED).unwrap();
        assert_eq!(
            employment(&item).pay_range.as_deref(),
            Some("USD 180000-240000 YEAR")
        );
    }

    #[test]
    fn extraction_does_not_upgrade_independent_verification_gates() {
        let item = extract_to_opportunity(&posting(), SOURCE, OBSERVED).unwrap();
        let job = employment(&item);
        assert!(job.remote_us_eligibility_verified);
        assert!(!job.employer_source_verified);
        assert!(!job.compensation_verified);
        assert!(!job.experience_requirement_verified);
        assert_eq!(item.evidence[0].level, EvidenceLevel::Unverified);
    }

    #[test]
    fn missing_us_remote_evidence_stays_unverified() {
        let mut document = posting();
        document
            .as_object_mut()
            .unwrap()
            .remove("applicantLocationRequirements");
        let item = extract_to_opportunity(&document, SOURCE, OBSERVED).unwrap();
        assert!(!employment(&item).remote_us_eligibility_verified);
    }

    #[test]
    fn missing_salary_and_experience_are_not_invented() {
        let mut document = posting();
        let object = document.as_object_mut().unwrap();
        object.remove("baseSalary");
        object.remove("experienceRequirements");
        let item = extract_to_opportunity(&document, SOURCE, OBSERVED).unwrap();
        let job = employment(&item);
        assert_eq!(job.pay_range, None);
        assert_eq!(job.experience_requirement, None);
        assert!(!job.compensation_verified);
        assert!(!job.experience_requirement_verified);
    }

    #[test]
    fn rejects_non_job_posting_input() {
        let error = extract_to_opportunity(&json!({"@type": "Organization"}), SOURCE, OBSERVED)
            .unwrap_err();
        assert!(matches!(
            error,
            AdapterError::Extraction(ExtractError::NotJobPosting)
        ));
    }
}
