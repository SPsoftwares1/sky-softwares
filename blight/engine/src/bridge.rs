use crate::{
    ApplicationStatus, CommercialStage, EvidenceLevel, Opportunity, OpportunityKind,
};
use serde::Serialize;
use std::convert::TryFrom;

/// A normalized USD compensation range admitted across the employment boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PayRange {
    pub min_usd: u32,
    pub max_usd: u32,
    pub currency: String,
}

/// Typed reasons why a ledger entry cannot enter the employment asset factory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BridgeRejection {
    DomainBoundaryViolation {
        record_id: String,
        domain: &'static str,
    },
    InvalidLifecycleState {
        record_id: String,
        status: ApplicationStatus,
    },
    FailedEvidenceGates {
        record_id: String,
        remote_us: bool,
        employer_source: bool,
        compensation: bool,
        experience: bool,
        has_pay_range: bool,
        has_primary_source: bool,
    },
}

/// Immutable employment-only payload. Fields are private and Deserialize is intentionally absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VerifiedEmploymentPacket {
    record_id: String,
    employer: String,
    role_title: String,
    pay_range: PayRange,
    primary_source_url: String,
}

impl VerifiedEmploymentPacket {
    pub fn record_id(&self) -> &str {
        &self.record_id
    }

    pub fn employer(&self) -> &str {
        &self.employer
    }

    pub fn role_title(&self) -> &str {
        &self.role_title
    }

    pub fn pay_range(&self) -> &PayRange {
        &self.pay_range
    }

    pub fn primary_source_url(&self) -> &str {
        &self.primary_source_url
    }
}

impl TryFrom<&Opportunity> for VerifiedEmploymentPacket {
    type Error = BridgeRejection;

    fn try_from(entry: &Opportunity) -> Result<Self, Self::Error> {
        let (record_id, job) = match &entry.kind {
            OpportunityKind::Employment(job) => (&entry.id, job),
            OpportunityKind::Commercial(deal) => {
                let domain = match deal.commercial_stage {
                    CommercialStage::Prospect
                    | CommercialStage::Discovery
                    | CommercialStage::ClosedLost => "COMMERCIAL_PROSPECT",
                    CommercialStage::PilotProposed => "PROPOSED_PILOT",
                    CommercialStage::PilotPaid | CommercialStage::Customer => "PAYING_CUSTOMER",
                    CommercialStage::RevenueRecognized => "RECOGNIZED_REVENUE",
                };
                return Err(BridgeRejection::DomainBoundaryViolation {
                    record_id: entry.id.clone(),
                    domain,
                });
            }
        };

        if job.application_status != ApplicationStatus::ReadyToApply {
            return Err(BridgeRejection::InvalidLifecycleState {
                record_id: record_id.clone(),
                status: job.application_status.clone(),
            });
        }

        let primary_source_url = entry
            .evidence
            .iter()
            .find(|item| {
                item.level == EvidenceLevel::Primary
                    && item.source_url.starts_with("https://")
                    && !item.source_url.trim().is_empty()
            })
            .map(|item| item.source_url.clone());

        let pay_range = job.pay_range.as_deref().and_then(parse_usd_pay_range);
        let has_primary_source = primary_source_url.is_some();
        let has_pay_range = pay_range.is_some();
        let employer_present = !job.employer.trim().is_empty();
        let role_present = !job.role.trim().is_empty();

        if !job.remote_us_eligibility_verified
            || !job.employer_source_verified
            || !job.compensation_verified
            || !job.experience_requirement_verified
            || !has_pay_range
            || !has_primary_source
            || !employer_present
            || !role_present
        {
            return Err(BridgeRejection::FailedEvidenceGates {
                record_id: record_id.clone(),
                remote_us: job.remote_us_eligibility_verified,
                employer_source: job.employer_source_verified,
                compensation: job.compensation_verified,
                experience: job.experience_requirement_verified,
                has_pay_range,
                has_primary_source,
            });
        }

        let pay_range = pay_range.ok_or_else(|| BridgeRejection::FailedEvidenceGates {
            record_id: record_id.clone(),
            remote_us: job.remote_us_eligibility_verified,
            employer_source: job.employer_source_verified,
            compensation: job.compensation_verified,
            experience: job.experience_requirement_verified,
            has_pay_range: false,
            has_primary_source,
        })?;
        let primary_source_url =
            primary_source_url.ok_or_else(|| BridgeRejection::FailedEvidenceGates {
                record_id: record_id.clone(),
                remote_us: job.remote_us_eligibility_verified,
                employer_source: job.employer_source_verified,
                compensation: job.compensation_verified,
                experience: job.experience_requirement_verified,
                has_pay_range: true,
                has_primary_source: false,
            })?;

        Ok(Self {
            record_id: record_id.clone(),
            employer: job.employer.clone(),
            role_title: job.role.clone(),
            pay_range,
            primary_source_url,
        })
    }
}

/// Accepts only ledger entries that pass the employment domain, lifecycle, and evidence gates.
pub fn extract_admissible_packets(
    records: &[Opportunity],
) -> (Vec<VerifiedEmploymentPacket>, Vec<BridgeRejection>) {
    let mut admitted = Vec::new();
    let mut rejected = Vec::new();

    for record in records {
        match VerifiedEmploymentPacket::try_from(record) {
            Ok(packet) => admitted.push(packet),
            Err(reason) => rejected.push(reason),
        }
    }

    (admitted, rejected)
}

fn parse_usd_pay_range(value: &str) -> Option<PayRange> {
    let (minimum, maximum) = value.split_once('-')?;
    let min_usd = parse_usd_amount(minimum)?;
    let max_usd = parse_usd_amount(maximum)?;
    if min_usd == 0 || max_usd < min_usd {
        return None;
    }
    Some(PayRange {
        min_usd,
        max_usd,
        currency: "USD".to_owned(),
    })
}

fn parse_usd_amount(value: &str) -> Option<u32> {
    let normalized = value
        .trim()
        .strip_prefix("USD")
        .unwrap_or(value.trim())
        .trim()
        .strip_prefix('$')
        .unwrap_or(
            value
                .trim()
                .strip_prefix("USD")
                .unwrap_or(value.trim())
                .trim(),
        )
        .replace(',', "");
    if normalized.is_empty() || !normalized.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    normalized.parse().ok()
}
