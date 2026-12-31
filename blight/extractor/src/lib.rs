//! Conservative extraction of schema.org JobPosting JSON-LD.
//!
//! This crate parses supplied JSON-LD only. It performs no network requests,
//! HTML scraping, geolocation inference, salary conversion, or application action.
//! US-remote eligibility is verified only when the posting explicitly declares
//! TELECOMMUTE and an applicantLocationRequirements entry naming the United States.

pub mod http1;
pub mod html;
pub mod network_policy;
pub mod tls;

/// Maximum HTML document size accepted by the employer JobPosting extractor.
pub const MAX_HTML_BYTES: usize = 5 * 1024 * 1024;

use serde_json::Value;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtractError {
    InvalidJsonLd,
    NotJobPosting,
    MissingField(&'static str),
    HtmlTooLarge { actual: usize, maximum: usize },
}

impl fmt::Display for ExtractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJsonLd => write!(f, "invalid JobPosting JSON-LD document"),
            Self::NotJobPosting => write!(f, "JSON-LD document contains no JobPosting"),
            Self::MissingField(field) => write!(f, "JobPosting is missing required field: {field}"),
            Self::HtmlTooLarge { actual, maximum } => write!(
                f,
                "HTML document is {actual} bytes; maximum accepted size is {maximum} bytes"
            ),
        }
    }
}

impl std::error::Error for ExtractError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsRemoteEligibility {
    VerifiedUsRemote,
    Unverified,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Salary {
    pub currency: Option<String>,
    pub minimum: Option<String>,
    pub maximum: Option<String>,
    pub unit: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobPosting {
    pub source_url: String,
    pub title: String,
    pub employer: String,
    pub remote_us_eligibility: UsRemoteEligibility,
    pub employment_type: Option<String>,
    pub experience_requirement: Option<String>,
    pub salary: Option<Salary>,
}

pub fn extract_job_posting(document: &Value, source_url: &str) -> Result<JobPosting, ExtractError> {
    if !is_absolute_https(source_url) {
        return Err(ExtractError::InvalidJsonLd);
    }

    let posting = find_job_posting(document).ok_or(ExtractError::NotJobPosting)?;
    let title = string_field(posting.get("title"))
        .filter(|value| !value.trim().is_empty())
        .ok_or(ExtractError::MissingField("title"))?;
    let employer = posting
        .get("hiringOrganization")
        .and_then(|value| string_field(value.get("name")))
        .filter(|value| !value.trim().is_empty())
        .ok_or(ExtractError::MissingField("hiringOrganization.name"))?;

    let telecommute = posting
        .get("jobLocationType")
        .and_then(Value::as_str)
        .is_some_and(|value| value.eq_ignore_ascii_case("TELECOMMUTE"));
    let accepts_us = contains_us_applicant_location(posting.get("applicantLocationRequirements"));
    let remote_us_eligibility = if telecommute && accepts_us {
        UsRemoteEligibility::VerifiedUsRemote
    } else {
        UsRemoteEligibility::Unverified
    };

    Ok(JobPosting {
        source_url: source_url.to_owned(),
        title,
        employer,
        remote_us_eligibility,
        employment_type: string_field(posting.get("employmentType")),
        experience_requirement: posting.get("experienceRequirements").and_then(value_text),
        salary: posting.get("baseSalary").and_then(parse_salary),
    })
}

fn find_job_posting(value: &Value) -> Option<&Value> {
    match value {
        Value::Array(values) => values.iter().find_map(find_job_posting),
        Value::Object(object) => {
            if is_job_posting_type(object.get("@type")) {
                return Some(value);
            }
            object.get("@graph").and_then(find_job_posting)
        }
        _ => None,
    }
}

fn is_job_posting_type(value: Option<&Value>) -> bool {
    match value {
        Some(Value::String(name)) => is_job_posting_name(name),
        Some(Value::Array(names)) => names
            .iter()
            .any(|name| name.as_str().is_some_and(is_job_posting_name)),
        _ => false,
    }
}

fn is_job_posting_name(name: &str) -> bool {
    name == "JobPosting"
        || name == "https://schema.org/JobPosting"
        || name == "http://schema.org/JobPosting"
        || name == "https://schema.org#JobPosting"
        || name == "http://schema.org#JobPosting"
}

fn string_field(value: Option<&Value>) -> Option<String> {
    value.and_then(value_text)
}

fn value_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Object(object) => object
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_owned),
        _ => None,
    }
}

fn contains_us_applicant_location(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Array(values)) => values.iter().any(is_us_location),
        Some(value) => is_us_location(value),
        None => false,
    }
}

fn is_us_location(value: &Value) -> bool {
    let name = match value {
        Value::String(name) => Some(name.as_str()),
        Value::Object(object) => object.get("name").and_then(Value::as_str),
        _ => None,
    };
    name.is_some_and(|name| {
        matches!(
            name.trim().to_ascii_lowercase().as_str(),
            "us" | "usa" | "united states" | "united states of america"
        )
    })
}

fn parse_salary(value: &Value) -> Option<Salary> {
    let amount = value.get("value")?;
    Some(Salary {
        currency: value
            .get("currency")
            .or_else(|| amount.get("currency"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        minimum: amount.get("minValue").and_then(value_text),
        maximum: amount.get("maxValue").and_then(value_text),
        unit: amount
            .get("unitText")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

fn is_absolute_https(value: &str) -> bool {
    let Some((scheme, rest)) = value.split_once("://") else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("https")
        || rest.is_empty()
        || rest.chars().any(char::is_whitespace)
        || rest.chars().any(char::is_control)
    {
        return false;
    }

    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') || authority.contains(char::from(92)) {
        return false;
    }

    if let Some(address) = authority.strip_prefix('[') {
        let Some((address, suffix)) = address.split_once(']') else {
            return false;
        };
        if address.parse::<std::net::Ipv6Addr>().is_err() {
            return false;
        }
        return suffix.is_empty() || suffix.strip_prefix(':').is_some_and(valid_port);
    }

    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => {
            if port.contains(':') {
                return false;
            }
            (host, Some(port))
        }
        None => (authority, None),
    };
    if port.is_some_and(|value| !valid_port(value))
        || host.is_empty()
        || host.len() > 253
        || !host.is_ascii()
    {
        return false;
    }

    host.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    })
}

fn valid_port(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value.parse::<u16>().is_ok_and(|port| port != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn source() -> &'static str {
        "https://careers.example.com/jobs/systems-engineer"
    }

    fn posting() -> Value {
        json!({
            "@context": "https://schema.org",
            "@type": "JobPosting",
            "title": "Senior Systems Engineer",
            "hiringOrganization": { "@type": "Organization", "name": "Example Systems" },
            "jobLocationType": "TELECOMMUTE",
            "applicantLocationRequirements": {
                "@type": "Country",
                "name": "United States"
            },
            "employmentType": "FULL_TIME",
            "experienceRequirements": "7 years of systems engineering experience",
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

    #[test]
    fn extracts_primary_job_fields_and_explicit_us_remote_eligibility() {
        let extracted = extract_job_posting(&posting(), source()).unwrap();
        assert_eq!(extracted.title, "Senior Systems Engineer");
        assert_eq!(extracted.employer, "Example Systems");
        assert_eq!(
            extracted.remote_us_eligibility,
            UsRemoteEligibility::VerifiedUsRemote
        );
        assert_eq!(extracted.employment_type.as_deref(), Some("FULL_TIME"));
        assert_eq!(
            extracted.experience_requirement.as_deref(),
            Some("7 years of systems engineering experience")
        );
        assert_eq!(
            extracted.salary,
            Some(Salary {
                currency: Some("USD".into()),
                minimum: Some("180000".into()),
                maximum: Some("240000".into()),
                unit: Some("YEAR".into())
            })
        );
    }

    #[test]
    fn searches_json_ld_graph_and_type_arrays() {
        let document = json!({
            "@graph": [
                { "@type": "Organization", "name": "Example Systems" },
                {
                    "@type": ["Thing", "JobPosting"],
                    "title": "Platform Engineer",
                    "hiringOrganization": { "name": "Example Systems" }
                }
            ]
        });
        let extracted = extract_job_posting(&document, source()).unwrap();
        assert_eq!(extracted.title, "Platform Engineer");
        assert_eq!(
            extracted.remote_us_eligibility,
            UsRemoteEligibility::Unverified
        );
    }

    #[test]
    fn recognizes_schema_org_job_posting_iris() {
        for type_name in [
            "https://schema.org/JobPosting",
            "http://schema.org/JobPosting",
            "https://schema.org#JobPosting",
            "http://schema.org#JobPosting",
        ] {
            let mut document = posting();
            document["@type"] = Value::String(type_name.to_owned());
            let extracted = extract_job_posting(&document, source()).unwrap();
            assert_eq!(extracted.title, "Senior Systems Engineer");
        }
    }

    #[test]
    fn recognizes_schema_org_job_posting_iris_in_type_arrays() {
        let mut document = posting();
        document["@type"] =
            serde_json::json!(["https://schema.org/Thing", "https://schema.org/JobPosting"]);
        assert!(extract_job_posting(&document, source()).is_ok());
    }

    #[test]
    fn does_not_accept_unrelated_type_iris_with_job_posting_suffix() {
        let mut document = posting();
        document["@type"] = Value::String("https://attacker.example/JobPosting".into());
        assert_eq!(
            extract_job_posting(&document, source()),
            Err(ExtractError::NotJobPosting)
        );
    }

    #[test]
    fn does_not_infer_us_remote_from_telecommute_alone() {
        let mut document = posting();
        document
            .as_object_mut()
            .unwrap()
            .remove("applicantLocationRequirements");
        let extracted = extract_job_posting(&document, source()).unwrap();
        assert_eq!(
            extracted.remote_us_eligibility,
            UsRemoteEligibility::Unverified
        );
    }

    #[test]
    fn does_not_infer_us_remote_from_us_location_without_telecommute() {
        let mut document = posting();
        document.as_object_mut().unwrap().remove("jobLocationType");
        let extracted = extract_job_posting(&document, source()).unwrap();
        assert_eq!(
            extracted.remote_us_eligibility,
            UsRemoteEligibility::Unverified
        );
    }

    #[test]
    fn rejects_non_job_posting_and_missing_required_identity() {
        assert_eq!(
            extract_job_posting(&json!({ "@type": "Organization" }), source()),
            Err(ExtractError::NotJobPosting)
        );
        let mut document = posting();
        document
            .as_object_mut()
            .unwrap()
            .remove("hiringOrganization");
        assert_eq!(
            extract_job_posting(&document, source()),
            Err(ExtractError::MissingField("hiringOrganization.name"))
        );
    }

    #[test]
    fn rejects_non_https_or_ambiguous_source_urls() {
        for url in [
            "http://careers.example.com/job",
            "https://user@careers.example.com/job",
            "https://careers.example.com/job with spaces",
            "https:///job",
        ] {
            assert_eq!(
                extract_job_posting(&posting(), url),
                Err(ExtractError::InvalidJsonLd),
                "expected rejection: {url}"
            );
        }
    }

    #[test]
    fn rejects_malformed_https_authorities() {
        for url in [
            "https://user@careers.example.com/job",
            "https://careers.example.com:abc/job",
            "https://careers.example.com:0/job",
            "https://careers.example.com:65536/job",
            "https://-invalid.example/job",
            "https://careers..example.com/job",
            "https://[not-ipv6]/job",
            "https://[2001:db8::1/job",
            "https://careers.example.com:8443:9/job",
        ] {
            assert_eq!(
                extract_job_posting(&posting(), url),
                Err(ExtractError::InvalidJsonLd),
                "expected rejection: {url}"
            );
        }
    }

    #[test]
    fn rejects_backslash_in_source_authority() {
        let url = format!(
            "https://careers.example.com{}@attacker.example/job",
            char::from(92)
        );
        assert_eq!(
            extract_job_posting(&posting(), &url),
            Err(ExtractError::InvalidJsonLd)
        );
    }

    #[test]
    fn accepts_valid_dns_ports_and_bracketed_ipv6_authorities() {
        for url in [
            "https://careers.example.com/job",
            "https://careers.example.com:8443/job",
            "https://[2001:db8::1]/job",
            "https://[2001:db8::1]:8443/job",
        ] {
            assert!(
                extract_job_posting(&posting(), url).is_ok(),
                "expected acceptance: {url}"
            );
        }
    }

    #[test]
    fn missing_salary_and_experience_remain_unknown() {
        let mut document = posting();
        let object = document.as_object_mut().unwrap();
        object.remove("baseSalary");
        object.remove("experienceRequirements");
        let extracted = extract_job_posting(&document, source()).unwrap();
        assert_eq!(extracted.salary, None);
        assert_eq!(extracted.experience_requirement, None);
    }
}
