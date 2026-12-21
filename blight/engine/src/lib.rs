use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fmt,
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, IsTerminal, Write},
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub enum LedgerError {
    Io(std::io::Error),
    Json(serde_json::Error),
    Invalid(String),
    Duplicate(String),
    Missing(String),
    InvalidTransition { from: Stage, to: Stage },
    Locked(PathBuf),
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "I/O error: {error}"),
            Self::Json(error) => write!(f, "JSON error: {error}"),
            Self::Invalid(message) => write!(f, "invalid opportunity: {message}"),
            Self::Duplicate(id) => write!(f, "duplicate opportunity: {id}"),
            Self::Missing(id) => write!(f, "opportunity not found: {id}"),
            Self::InvalidTransition { from, to } => write!(f, "invalid stage transition: {from:?} -> {to:?}"),
            Self::Locked(path) => write!(f, "ledger is locked: {}", path.display()),
        }
    }
}

impl std::error::Error for LedgerError {}

impl From<std::io::Error> for LedgerError {
    fn from(value: std::io::Error) -> Self { Self::Io(value) }
}

impl From<serde_json::Error> for LedgerError {
    fn from(value: serde_json::Error) -> Self { Self::Json(value) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Stage { Acquire, Extract, Transform, Preserve, Expand }

impl Stage {
    pub fn next(self) -> Option<Self> {
        match self {
            Self::Acquire => Some(Self::Extract),
            Self::Extract => Some(Self::Transform),
            Self::Transform => Some(Self::Preserve),
            Self::Preserve => Some(Self::Expand),
            Self::Expand => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvidenceLevel { Primary, Corroborated, Unverified }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub source_url: String,
    pub observed_on: String,
    pub claim: String,
    pub level: EvidenceLevel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApplicationStatus {
    New, VerifyLocation, ReadyToApply, Applied, Screening, Rejected, Closed, ContractComplete,
}

/// One-use, opportunity-bound evidence collected from an interactive terminal.
#[derive(Debug)]
pub struct ApplicationAuthorization {
    opportunity_id: String,
    authorized_on: String,
}

impl ApplicationAuthorization {
    /// Requests an explicit, record-specific confirmation from a human at a terminal.
    ///
    /// Background jobs, pipes, and non-interactive callers cannot manufacture consent
    /// by passing a Boolean. The confirmation phrase is bound to the target opportunity.
    pub fn request_for_opportunity(
        opportunity_id: &str,
        authorized_on: impl Into<String>,
    ) -> Result<Self, LedgerError> {
        require_text("opportunity_id", opportunity_id)?;
        let authorized_on = authorized_on.into();
        validate_date(&authorized_on)?;

        let stdin = io::stdin();
        if !stdin.is_terminal() {
            return Err(LedgerError::Invalid(
                "application authorization requires an interactive terminal".into(),
            ));
        }

        let expected = format!("RECORD_SUBMITTED {opportunity_id}");
        let mut stderr = io::stderr().lock();
        writeln!(
            stderr,
            "Only continue after you have actually submitted this application outside Blight."
        )?;
        writeln!(
            stderr,
            "This command records the completed submission; it does not contact the employer."
        )?;
        write!(stderr, "To record the submitted application for {opportunity_id}, type '{expected}': ")?;
        stderr.flush()?;

        let mut confirmation = String::new();
        stdin.lock().read_line(&mut confirmation)?;
        if confirmation.trim() != expected {
            return Err(LedgerError::Invalid(
                "application authorization phrase did not match".into(),
            ));
        }

        Ok(Self {
            opportunity_id: opportunity_id.to_owned(),
            authorized_on,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EmploymentType { FullTime, PartTime, Contract, Temporary, Freelance, Unknown }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmploymentOpportunity {
    pub employer: String,
    pub role: String,
    pub pay_range: Option<String>,
    pub remote_scope: String,
    pub experience_requirement: Option<String>,
    #[serde(default)]
    pub remote_us_eligibility_verified: bool,
    #[serde(default)]
    pub employer_source_verified: bool,
    #[serde(default)]
    pub compensation_verified: bool,
    #[serde(default)]
    pub experience_requirement_verified: bool,
    pub employment_type: EmploymentType,
    pub application_status: ApplicationStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CommercialStage { Prospect, Discovery, PilotProposed, PilotPaid, Customer, RevenueRecognized, ClosedLost }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommercialOpportunity {
    pub buyer: String,
    pub problem: String,
    pub proposed_solution: String,
    pub commercial_stage: CommercialStage,
    pub pricing_hypothesis: Option<String>,
    pub measured_revenue_cents: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "details", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OpportunityKind {
    Employment(EmploymentOpportunity),
    Commercial(CommercialOpportunity),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewOpportunity {
    pub source_url: String,
    pub verified_on: String,
    pub evidence: Vec<Evidence>,
    pub kind: OpportunityKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Opportunity {
    pub id: String,
    pub stage: Stage,
    pub source_url: String,
    pub verified_on: String,
    pub evidence: Vec<Evidence>,
    pub kind: OpportunityKind,
}

impl NewOpportunity {
    pub fn validate(&self) -> Result<(), LedgerError> {
        validate_url(&self.source_url)?;
        validate_date(&self.verified_on)?;
        if self.evidence.is_empty() {
            return Err(LedgerError::Invalid("at least one evidence item is required".into()));
        }
        for item in &self.evidence {
            validate_url(&item.source_url)?;
            validate_date(&item.observed_on)?;
            if item.claim.trim().is_empty() {
                return Err(LedgerError::Invalid("evidence claim cannot be empty".into()));
            }
        }
        match &self.kind {
            OpportunityKind::Employment(job) => {
                require_text("employer", &job.employer)?;
                require_text("role", &job.role)?;
                require_text("remote_scope", &job.remote_scope)?;
                if job.application_status == ApplicationStatus::Applied {
                    return Err(LedgerError::Invalid(
                        "APPLIED cannot be ingested; use record_application_submission with explicit user authorization".into(),
                    ));
                }
                if job.application_status == ApplicationStatus::ReadyToApply {
                    let primary_source = self.evidence.iter()
                        .any(|item| item.level == EvidenceLevel::Primary);
                    let compensation_present = job.pay_range.as_ref()
                        .is_some_and(|value| !value.trim().is_empty());
                    if !job.remote_us_eligibility_verified
                        || !job.employer_source_verified
                        || !job.compensation_verified
                        || !job.experience_requirement_verified
                        || !compensation_present
                        || !primary_source
                    {
                        return Err(LedgerError::Invalid(
                            "READY_TO_APPLY requires verified US-remote eligibility, employer source, compensation, experience requirements, a pay range, and primary-source evidence".into(),
                        ));
                    }
                }
            }
            OpportunityKind::Commercial(deal) => {
                require_text("buyer", &deal.buyer)?;
                require_text("problem", &deal.problem)?;
                require_text("proposed_solution", &deal.proposed_solution)?;
                let revenue_required = matches!(
                    deal.commercial_stage,
                    CommercialStage::PilotPaid
                        | CommercialStage::Customer
                        | CommercialStage::RevenueRecognized
                );
                if revenue_required && deal.measured_revenue_cents == 0 {
                    return Err(LedgerError::Invalid(
                        "paid pilots, paying customers, and recognized revenue require a positive measured amount".into(),
                    ));
                }
                if !revenue_required && deal.measured_revenue_cents != 0 {
                    return Err(LedgerError::Invalid(
                        "revenue cannot be recorded for prospects, discovery, proposed pilots, or closed-lost opportunities".into(),
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn into_opportunity(self) -> Result<Opportunity, LedgerError> {
        self.validate()?;
        let id = stable_id(&self.source_url);
        Ok(Opportunity {
            id,
            stage: Stage::Acquire,
            source_url: self.source_url,
            verified_on: self.verified_on,
            evidence: self.evidence,
            kind: self.kind,
        })
    }
}

impl Opportunity {
    pub fn advance(&mut self, target: Stage) -> Result<(), LedgerError> {
        if self.stage.next() != Some(target) {
            return Err(LedgerError::InvalidTransition { from: self.stage, to: target });
        }
        self.stage = target;
        Ok(())
    }
}

fn require_text(field: &str, value: &str) -> Result<(), LedgerError> {
    if value.trim().is_empty() {
        Err(LedgerError::Invalid(format!("{field} cannot be empty")))
    } else {
        Ok(())
    }
}

fn validate_url(value: &str) -> Result<(), LedgerError> {
    let invalid = || LedgerError::Invalid("source URLs must be valid absolute HTTPS URLs".into());
    let Some((scheme, rest)) = value.split_once("://") else {
        return Err(invalid());
    };
    if !scheme.eq_ignore_ascii_case("https")
        || rest.is_empty()
        || rest.chars().any(char::is_whitespace)
        || rest.chars().any(char::is_control)
    {
        return Err(invalid());
    }

    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains(['@', '\\']) {
        return Err(invalid());
    }

    if let Some(address) = authority.strip_prefix('[') {
        let (address, suffix) = address.split_once(']').ok_or_else(invalid)?;
        address.parse::<std::net::Ipv6Addr>().map_err(|_| invalid())?;
        if !suffix.is_empty() {
            let port = suffix.strip_prefix(':').ok_or_else(invalid)?;
            validate_port(port).map_err(|_| invalid())?;
        }
        return Ok(());
    }

    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => {
            if port.contains(':') {
                return Err(invalid());
            }
            (host, Some(port))
        }
        None => (authority, None),
    };
    if let Some(port) = port {
        validate_port(port).map_err(|_| invalid())?;
    }
    if host.is_empty() || host.len() > 253 || !host.is_ascii() {
        return Err(invalid());
    }
    for label in host.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err(invalid());
        }
    }
    Ok(())
}

fn validate_port(value: &str) -> Result<(), ()> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(());
    }
    match value.parse::<u16>() {
        Ok(0) | Err(_) => Err(()),
        Ok(_) => Ok(()),
    }
}

fn validate_date(value: &str) -> Result<(), LedgerError> {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-'
        || !bytes.iter().enumerate().all(|(i, b)| matches!(i, 4 | 7) || b.is_ascii_digit())
    {
        return Err(LedgerError::Invalid(format!("date must use YYYY-MM-DD: {value}")));
    }
    let year: u16 = value[0..4].parse().map_err(|_| LedgerError::Invalid("invalid year".into()))?;
    let month: u8 = value[5..7].parse().map_err(|_| LedgerError::Invalid("invalid month".into()))?;
    let day: u8 = value[8..10].parse().map_err(|_| LedgerError::Invalid("invalid day".into()))?;
    let leap_year = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => 0,
    };
    if day == 0 || day > days_in_month {
        return Err(LedgerError::Invalid(format!("invalid calendar date: {value}")));
    }
    Ok(())
}

fn stable_id(url: &str) -> String {
    let canonical = canonical_url(url);
    let digest = Sha256::digest(canonical.as_bytes());
    format!("{digest:x}")
}

fn canonical_url(url: &str) -> String {
    let without_fragment = url.split('#').next().expect("split always has a first item");
    let (scheme, rest) = without_fragment.split_once("://").expect("validated URL");
    let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
    let (authority, suffix) = rest.split_at(authority_end);
    let scheme = scheme.to_ascii_lowercase();
    let mut authority = authority.to_ascii_lowercase();
    if scheme == "https" && authority.ends_with(":443") {
        authority.truncate(authority.len() - 4);
    }

    let (path, query) = suffix.split_once('?').unwrap_or((suffix, ""));
    let path = if path.is_empty() { "/" } else { path };
    let path = if path.len() > 1 { path.trim_end_matches('/') } else { path };

    let mut parameters: Vec<&str> = query
        .split('&')
        .filter(|parameter| !parameter.is_empty())
        .filter(|parameter| {
            let key = parameter.split('=').next().unwrap_or_default().to_ascii_lowercase();
            !key.starts_with("utm_")
                && !matches!(key.as_str(), "gclid" | "dclid" | "fbclid" | "msclkid" | "mc_cid" | "mc_eid")
        })
        .collect();
    parameters.sort_unstable();

    let mut canonical = format!("{scheme}://{authority}{path}");
    if !parameters.is_empty() {
        canonical.push('?');
        canonical.push_str(&parameters.join("&"));
    }
    canonical
}

struct LedgerLock { path: PathBuf }

impl LedgerLock {
    fn acquire(ledger: &Path) -> Result<Self, LedgerError> {
        let mut lock_name = ledger.as_os_str().to_os_string();
        lock_name.push(".lock");
        let path = PathBuf::from(lock_name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => Ok(Self { path }),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Err(LedgerError::Locked(path)),
            Err(error) => Err(LedgerError::Io(error)),
        }
    }
}

impl Drop for LedgerLock {
    fn drop(&mut self) { let _ = fs::remove_file(&self.path); }
}

pub struct Ledger { path: PathBuf }

impl Ledger {
    pub fn new(path: impl Into<PathBuf>) -> Self { Self { path: path.into() } }

    fn ensure_parent(&self) -> Result<(), LedgerError> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<Opportunity>, LedgerError> {
        self.ensure_parent()?;
        let _lock = LedgerLock::acquire(&self.path)?;
        self.read_all()
    }

    fn read_all(&self) -> Result<Vec<Opportunity>, LedgerError> {
        let mut latest = BTreeMap::<String, Opportunity>::new();
        if !self.path.exists() { return Ok(Vec::new()); }
        let file = File::open(&self.path)?;
        for (index, line) in BufReader::new(file).lines().enumerate() {
            let line = line?;
            if line.trim().is_empty() {
                return Err(LedgerError::Invalid(format!("blank ledger line {}", index + 1)));
            }
            let item: Opportunity = serde_json::from_str(&line)?;
            latest.insert(item.id.clone(), item);
        }
        Ok(latest.into_values().collect())
    }

    pub fn insert(&self, item: Opportunity) -> Result<(), LedgerError> {
        self.ensure_parent()?;
        let _lock = LedgerLock::acquire(&self.path)?;
        if self.read_all()?.iter().any(|existing| existing.id == item.id) {
            return Err(LedgerError::Duplicate(item.id));
        }
        self.append_locked(&item)
    }

    pub fn advance(&self, id: &str, target: Stage) -> Result<Opportunity, LedgerError> {
        self.ensure_parent()?;
        let _lock = LedgerLock::acquire(&self.path)?;
        let mut items = self.read_all()?;
        let item = items.iter_mut().find(|item| item.id == id)
            .ok_or_else(|| LedgerError::Missing(id.to_owned()))?;
        item.advance(target)?;
        self.append_locked(item)?;
        Ok(item.clone())
    }

    /// Records an application as submitted only with an explicit user authorization token.
    pub fn record_application_submission(
        &self,
        id: &str,
        authorization: ApplicationAuthorization,
    ) -> Result<Opportunity, LedgerError> {
        validate_date(&authorization.authorized_on)?;
        if authorization.opportunity_id != id {
            return Err(LedgerError::Invalid(
                "application authorization is bound to a different opportunity".into(),
            ));
        }
        self.ensure_parent()?;
        let _lock = LedgerLock::acquire(&self.path)?;
        let mut items = self.read_all()?;
        let item = items.iter_mut().find(|item| item.id == id)
            .ok_or_else(|| LedgerError::Missing(id.to_owned()))?;
        match &mut item.kind {
            OpportunityKind::Employment(job)
                if job.application_status == ApplicationStatus::ReadyToApply =>
            {
                job.application_status = ApplicationStatus::Applied;
            }
            OpportunityKind::Employment(_) => {
                return Err(LedgerError::Invalid(
                    "application submission requires READY_TO_APPLY status".into(),
                ));
            }
            OpportunityKind::Commercial(_) => {
                return Err(LedgerError::Invalid(
                    "commercial opportunities cannot receive employment application status".into(),
                ));
            }
        }
        self.append_locked(item)?;
        Ok(item.clone())
    }

    fn append_locked(&self, item: &Opportunity) -> Result<(), LedgerError> {
        let mut file = OpenOptions::new().create(true).append(true).open(&self.path)?;
        serde_json::to_writer(&mut file, item)?;
        file.write_all(b"\n")?;
        file.sync_data()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, time::{SystemTime, UNIX_EPOCH}};

    fn temp_ledger() -> PathBuf {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        env::temp_dir().join(format!("blight-ledger-{}-{nonce}.jsonl", std::process::id()))
    }

    fn sample() -> NewOpportunity {
        NewOpportunity {
            source_url: "https://jobs.example.com/roles/operations-analyst/".into(),
            verified_on: "2026-12-04".into(),
            evidence: vec![Evidence {
                source_url: "https://jobs.example.com/roles/operations-analyst".into(),
                observed_on: "2026-12-04".into(),
                claim: "Official employer listing identifies remote work".into(),
                level: EvidenceLevel::Primary,
            }],
            kind: OpportunityKind::Employment(EmploymentOpportunity {
                employer: "Example Inc".into(),
                role: "Operations Analyst".into(),
                pay_range: Some("$45,000-$50,000".into()),
                remote_scope: "Remote US; state eligibility must be confirmed".into(),
                experience_requirement: None,
                remote_us_eligibility_verified: false,
                employer_source_verified: false,
                compensation_verified: false,
                experience_requirement_verified: false,
                employment_type: EmploymentType::FullTime,
                application_status: ApplicationStatus::New,
            }),
        }
    }

    #[test]
    fn validates_real_calendar_dates_and_gregorian_leap_years() {
        for valid in ["2024-02-29", "2000-02-29", "2026-12-31", "2026-04-30"] {
            let mut item = sample();
            item.verified_on = valid.into();
            assert!(item.validate().is_ok(), "expected valid date: {valid}");
        }
        for invalid in ["2026-02-29", "1900-02-29", "2026-04-31", "2026-02-30", "2026-00-10", "2026-13-01", "2026-01-00"] {
            let mut item = sample();
            item.verified_on = invalid.into();
            assert!(item.validate().is_err(), "expected invalid date: {invalid}");
        }
    }

    #[test]
    fn creates_stable_id_and_starts_at_acquire() {
        let first = sample().into_opportunity().unwrap();
        let mut second_input = sample();
        second_input.source_url = "HTTPS://JOBS.EXAMPLE.COM/roles/operations-analyst".into();
        let second = second_input.into_opportunity().unwrap();
        assert_eq!(first.id, second.id);
        assert_eq!(first.stage, Stage::Acquire);
    }

    #[test]
    fn canonical_url_deduplicates_tracking_variants_without_losing_functional_query() {
        let first = "HTTPS://Jobs.Example.com:443/roles/systems/?utm_source=newsletter&team=platform&gclid=abc#apply";
        let second = "https://jobs.example.com/roles/systems?team=platform&utm_campaign=december";
        assert_eq!(stable_id(first), stable_id(second));
        assert_ne!(
            stable_id("https://jobs.example.com/roles/systems?team=platform"),
            stable_id("https://jobs.example.com/roles/systems?team=security")
        );
    }

    #[test]
    fn rejects_non_https_and_missing_evidence() {
        let mut item = sample();
        item.source_url = "http://jobs.example.com/role".into();
        assert!(item.validate().is_err());
        let mut item = sample();
        item.evidence.clear();
        assert!(item.validate().is_err());
    }

    #[test]
    fn rejects_ambiguous_or_malformed_https_authorities() {
        for url in [
            "https://user@jobs.example.com/role",
            "https://jobs.example.com:abc/role",
            "https://jobs.example.com:0/role",
            "https://jobs.example.com:65536/role",
            "https://-invalid.example/role",
            "https://jobs..example.com/role",
            "https://jobs.example.com\\\\@attacker.example/role",
            "https:///role",
        ] {
            let mut item = sample();
            item.source_url = url.into();
            assert!(item.validate().is_err(), "expected rejection: {url}");
        }
    }

    #[test]
    fn accepts_valid_dns_ports_and_bracketed_ipv6_authorities() {
        for url in [
            "https://jobs.example.com/role",
            "https://jobs.example.com:8443/role",
            "https://[2001:db8::1]/role",
            "https://[2001:db8::1]:8443/role",
            "https://jobs.example.com/users/name@example/role",
        ] {
            let mut item = sample();
            item.source_url = url.into();
            assert!(item.validate().is_ok(), "expected acceptance: {url}");
        }
    }

    #[test]
    fn stage_machine_rejects_skips_and_allows_ordered_progress() {
        let mut item = sample().into_opportunity().unwrap();
        assert!(item.advance(Stage::Transform).is_err());
        item.advance(Stage::Extract).unwrap();
        item.advance(Stage::Transform).unwrap();
        item.advance(Stage::Preserve).unwrap();
        item.advance(Stage::Expand).unwrap();
        assert_eq!(item.stage, Stage::Expand);
        assert!(item.advance(Stage::Expand).is_err());
    }

    #[test]
    fn append_only_ledger_deduplicates_and_keeps_latest_stage() {
        let path = temp_ledger();
        let ledger = Ledger::new(&path);
        let item = sample().into_opportunity().unwrap();
        ledger.insert(item.clone()).unwrap();
        assert!(matches!(ledger.insert(item.clone()), Err(LedgerError::Duplicate(_))));
        ledger.advance(&item.id, Stage::Extract).unwrap();
        let records = ledger.list().unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].stage, Stage::Extract);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn ready_to_apply_requires_all_employment_evidence_gates() {
        let mut item = sample();
        if let OpportunityKind::Employment(ref mut job) = item.kind {
            job.application_status = ApplicationStatus::ReadyToApply;
        }
        let error = item.validate().unwrap_err().to_string();
        assert!(error.contains("verified US-remote eligibility"));

        if let OpportunityKind::Employment(ref mut job) = item.kind {
            job.remote_us_eligibility_verified = true;
            job.employer_source_verified = true;
            job.compensation_verified = true;
            job.experience_requirement_verified = true;
        }
        assert!(item.validate().is_ok());

        item.evidence[0].level = EvidenceLevel::Unverified;
        assert!(item.validate().is_err());
    }

    #[test]
    fn application_authorization_rejects_non_interactive_callers() {
        let error = ApplicationAuthorization::request_for_opportunity(
            "opportunity-123",
            "2026-12-21",
        )
        .unwrap_err();
        assert!(matches!(error, LedgerError::Invalid(message)
            if message.contains("interactive terminal")));
    }

    #[test]
    fn rejects_applied_status_without_authorization_at_acquisition() {
        let mut candidate = sample();
        if let OpportunityKind::Employment(ref mut job) = candidate.kind {
            job.application_status = ApplicationStatus::Applied;
        }
        assert!(candidate.validate().is_err());
    }

    #[test]
    fn commercial_revenue_is_not_inferred_from_prospects() {
        let mut item = sample();
        item.kind = OpportunityKind::Commercial(CommercialOpportunity {
            buyer: "Small MSP".into(),
            problem: "Incident reports consume technician time".into(),
            proposed_solution: "Local evidence-backed triage reports".into(),
            commercial_stage: CommercialStage::Prospect,
            pricing_hypothesis: Some("Paid fixed-scope pilot".into()),
            measured_revenue_cents: 0,
        });
        assert!(item.validate().is_ok());
        if let OpportunityKind::Commercial(ref mut deal) = item.kind {
            deal.measured_revenue_cents = 50_000;
        }
        assert!(item.validate().is_err());
    }

    #[test]
    fn commercial_paid_stages_require_measured_revenue() {
        let mut item = sample();
        item.kind = OpportunityKind::Commercial(CommercialOpportunity {
            buyer: "Independent MSP".into(),
            problem: "Evidence collection delays incident triage".into(),
            proposed_solution: "Local evidence-backed triage reports".into(),
            commercial_stage: CommercialStage::PilotPaid,
            pricing_hypothesis: Some("Fixed-scope pilot".into()),
            measured_revenue_cents: 0,
        });
        assert!(item.validate().is_err());

        if let OpportunityKind::Commercial(ref mut deal) = item.kind {
            deal.measured_revenue_cents = 25_000;
        }
        assert!(item.validate().is_ok());

        for stage in [CommercialStage::Customer, CommercialStage::RevenueRecognized] {
            if let OpportunityKind::Commercial(ref mut deal) = item.kind {
                deal.commercial_stage = stage;
                deal.measured_revenue_cents = 0;
            }
            assert!(item.validate().is_err());
            if let OpportunityKind::Commercial(ref mut deal) = item.kind {
                deal.measured_revenue_cents = 25_000;
            }
            assert!(item.validate().is_ok());
        }
    }

    #[test]
    fn creates_nested_ledger_parent_before_first_write() {
        let parent = temp_ledger().with_extension("nested");
        let path = parent.join("ledger.jsonl");
        let ledger = Ledger::new(&path);
        assert!(ledger.list().unwrap().is_empty());
        let item = sample().into_opportunity().unwrap();
        ledger.insert(item).unwrap();
        assert_eq!(ledger.list().unwrap().len(), 1);
        let parent = path.parent().unwrap();
        let _ = fs::remove_dir_all(parent);
    }
}
