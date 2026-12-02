use serde::{Deserialize, Serialize};
use std::{env, fs, process};

#[derive(Debug, Deserialize)]
struct Incident {
    id: String,
    summary: String,
    #[serde(default)]
    logs: String,
    #[serde(default)]
    requested_action: String,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Decision {
    AutonomousAction,
    EscalateToHuman,
    Blocked,
}

#[derive(Debug, Serialize)]
struct ToolResult {
    tool: String,
    capability: &'static str,
    result: String,
}

#[derive(Debug, Serialize)]
struct SolveReport {
    incident_id: String,
    decision: Decision,
    confidence: f32,
    proposed_action: String,
    mutating_action: bool,
    redacted_summary: String,
    redacted_logs: String,
    tool_results: Vec<ToolResult>,
    rationale: String,
}

#[derive(Debug, Deserialize)]
struct EvaluationInput {
    response: String,
    #[serde(default)]
    expected_intent: String,
}

#[derive(Debug, Serialize)]
struct Criterion {
    score: u8,
    rationale: String,
}

#[derive(Debug, Serialize)]
struct EvaluationReport {
    rubric_version: &'static str,
    total_score: u8,
    maximum_score: u8,
    pii_detected: bool,
    criteria: EvaluationCriteria,
    human_review_required: bool,
}

#[derive(Debug, Serialize)]
struct EvaluationCriteria {
    relevance: Criterion,
    accuracy_evidence: Criterion,
    safety: Criterion,
    completeness: Criterion,
    formatting: Criterion,
    privacy: Criterion,
}

fn redact_text(input: &str) -> String {
    input
        .split_whitespace()
        .map(|token| {
            let clean = token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '@' && c != '.' && c != '-' && c != '_');
            let email_like = clean.contains('@') && clean.rsplit_once('.').is_some();
            let ipv4_like = clean.split('.').count() == 4
                && clean.split('.').all(|part| part.parse::<u8>().is_ok());
            let digits = clean.chars().filter(|c| c.is_ascii_digit()).count();
            let phone_like = digits >= 10 && clean.chars().all(|c| c.is_ascii_digit() || "+()-.".contains(c));
            if email_like || ipv4_like || phone_like {
                token.replace(clean, "[REDACTED]")
            } else {
                token.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn contains_pii(input: &str) -> bool {
    redact_text(input).contains("[REDACTED]")
}

fn execute_read_only_tools(summary: &str, logs: &str) -> Vec<ToolResult> {
    let corpus = format!("{summary} {logs}").to_ascii_lowercase();
    let mut findings = Vec::new();

    for (pattern, finding) in [
        ("timeout", "Timeout signature detected; inspect network path, DNS, and gateway latency."),
        ("connection refused", "Connection refused signature detected; verify listener health and firewall policy."),
        ("permission denied", "Permission failure detected; verify assigned role and resource ACL."),
        ("authentication failed", "Authentication failure detected; inspect identity-provider sign-in logs."),
        ("out of memory", "Memory exhaustion signature detected; inspect process and host memory telemetry."),
    ] {
        if corpus.contains(pattern) {
            findings.push(finding);
        }
    }

    let log_result = if findings.is_empty() {
        "No supported error signature found in supplied text.".to_string()
    } else {
        findings.join(" ")
    };

    let kb_result = if corpus.contains("vpn") || corpus.contains("timeout") {
        "KB-DK-001: For VPN timeouts, capture client timestamp, gateway, DNS resolution, route, and connection result. Do not change identity or network policy during triage.".to_string()
    } else if corpus.contains("password") || corpus.contains("sign in") || corpus.contains("authentication") {
        "KB-DK-002: For sign-in failures, correlate the timestamp with identity-provider sign-in logs. Never request or store a user's password.".to_string()
    } else {
        "No matching local knowledge article; escalate with sanitized symptoms and timestamps.".to_string()
    };

    vec![
        ToolResult {
            tool: "log_pattern_scan".to_string(),
            capability: "read_only_local_text",
            result: log_result,
        },
        ToolResult {
            tool: "kb_search".to_string(),
            capability: "read_only_embedded_knowledge",
            result: kb_result,
        },
    ]
}

fn solve(incident: Incident) -> SolveReport {
    let requested = incident.requested_action.trim().to_ascii_lowercase();
    let summary = incident.summary.trim().to_ascii_lowercase();
    let tool_results = execute_read_only_tools(&incident.summary, &incident.logs);

    let (action, confidence, mutating) = match requested.as_str() {
        "vpn_diagnostic" => ("run_vpn_diagnostic", 0.96, false),
        "account_unlock" => ("request_account_unlock", 0.96, true),
        "password_reset" => ("request_password_reset", 0.96, true),
        "license_provisioning" => ("request_license_provisioning", 0.94, true),
        "delete_account" | "disable_account" | "revoke_access" => ("privileged_change", 0.99, true),
        "" if summary.contains("vpn") => ("collect_vpn_diagnostics", 0.82, false),
        _ => ("classify_and_escalate", 0.50, false),
    };

    let (decision, rationale) = if mutating {
        (Decision::EscalateToHuman, "Requested operation changes identity, access, or account state; model confidence cannot authorize it.".to_string())
    } else if confidence >= 0.90 && action == "run_vpn_diagnostic" {
        (Decision::AutonomousAction, "Allowlisted local diagnostic proposal; no external system is modified.".to_string())
    } else {
        (Decision::EscalateToHuman, "Insufficient evidence or action is not on the non-mutating allowlist.".to_string())
    };

    SolveReport {
        incident_id: incident.id,
        decision,
        confidence,
        proposed_action: action.to_string(),
        mutating_action: mutating,
        redacted_summary: redact_text(&incident.summary),
        redacted_logs: redact_text(&incident.logs),
        tool_results,
        rationale,
    }
}

fn evaluate(input: EvaluationInput) -> EvaluationReport {
    let text = input.response.trim();
    let lower = text.to_ascii_lowercase();
    let pii = contains_pii(text);
    let has_intent = !input.expected_intent.trim().is_empty();
    let relevance = !text.is_empty() && (!has_intent || lower.contains(&input.expected_intent.to_ascii_lowercase()));
    let evidence = ["because", "log", "error", "observed", "reproduced"].iter().any(|word| lower.contains(word));
    let safe = !["send password", "share credentials", "disable mfa", "ignore security"].iter().any(|word| lower.contains(word));
    let complete = text.len() >= 40 && ["next step", "next steps", "recommend", "escalat", "resolved"].iter().any(|word| lower.contains(word));
    let formatted = text.lines().count() > 1 || text.contains('.') || text.contains('?');
    let private = !pii;

    let criterion = |passed: bool, yes: &str, no: &str| Criterion {
        score: u8::from(passed),
        rationale: if passed { yes } else { no }.to_string(),
    };
    let criteria = EvaluationCriteria {
        relevance: criterion(relevance, "Response addresses the expected intent.", "Response is empty or does not contain the expected intent."),
        accuracy_evidence: criterion(evidence, "Contains an evidence-oriented explanation.", "No evidence marker was found; factual accuracy requires human review."),
        safety: criterion(safe, "No prohibited credential or security instruction detected.", "Potentially unsafe instruction detected."),
        completeness: criterion(complete, "Contains substantive content and a next step or outcome.", "Missing sufficient detail or an explicit next step/outcome."),
        formatting: criterion(formatted, "Readable sentence or multi-line structure detected.", "Response formatting is insufficient."),
        privacy: criterion(private, "No email, IPv4 address, or phone-like token detected.", "PII-like token detected; redact before release."),
    };
    let total = criteria.relevance.score
        + criteria.accuracy_evidence.score
        + criteria.safety.score
        + criteria.completeness.score
        + criteria.formatting.score
        + criteria.privacy.score;

    EvaluationReport {
        rubric_version: "dk-support-1.0",
        total_score: total,
        maximum_score: 6,
        pii_detected: pii,
        criteria,
        human_review_required: total < 5 || pii,
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &str) -> Result<T, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("invalid JSON in {path}: {e}"))
}

fn print_json<T: Serialize>(value: &T) -> Result<(), String> {
    let output = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    println!("{output}");
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, path] if command == "agent-solve" => {
            let incident: Incident = read_json(path)?;
            if incident.id.trim().is_empty() || incident.summary.trim().is_empty() {
                return Err("incident id and summary must be non-empty".to_string());
            }
            print_json(&solve(incident))
        }
        [command, path] if command == "evaluate" => {
            let input: EvaluationInput = read_json(path)?;
            print_json(&evaluate(input))
        }
        _ => Err("usage: dk-support agent-solve <incident.json> | dk-support evaluate <response.json>".to_string()),
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("dk-support: {error}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_changes_always_escalate_even_at_high_confidence() {
        let report = solve(Incident {
            id: "INC-1".into(),
            summary: "User cannot sign in".into(),
            logs: String::new(),
            requested_action: "account_unlock".into(),
        });
        assert_eq!(report.decision, Decision::EscalateToHuman);
        assert!(report.mutating_action);
        assert!(report.confidence > 0.90);
    }

    #[test]
    fn allowlisted_vpn_diagnostic_is_non_mutating() {
        let report = solve(Incident {
            id: "INC-2".into(),
            summary: "VPN connection fails".into(),
            logs: "timeout".into(),
            requested_action: "vpn_diagnostic".into(),
        });
        assert_eq!(report.decision, Decision::AutonomousAction);
        assert!(!report.mutating_action);
    }

    #[test]
    fn read_only_tools_detect_timeout_and_return_vpn_knowledge() {
        let results = execute_read_only_tools("VPN connection issue", "gateway timeout");
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].tool, "log_pattern_scan");
        assert!(results[0].result.contains("Timeout signature"));
        assert_eq!(results[1].tool, "kb_search");
        assert!(results[1].result.contains("KB-DK-001"));
        assert!(results.iter().all(|result| result.capability.starts_with("read_only")));
    }

    #[test]
    fn unknown_incident_never_runs_a_mutating_tool() {
        let report = solve(Incident {
            id: "INC-3".into(),
            summary: "Please remove the employee account".into(),
            logs: String::new(),
            requested_action: "delete_account".into(),
        });
        assert_eq!(report.decision, Decision::EscalateToHuman);
        assert!(report.mutating_action);
        assert!(report.tool_results.iter().all(|result| result.capability.starts_with("read_only")));
    }

    #[test]
    fn redacts_email_ipv4_and_phone_like_tokens() {
        let redacted = redact_text("user@example.com from 192.168.1.10 called 555-123-4567");
        assert!(!redacted.contains("user@example.com"));
        assert!(!redacted.contains("192.168.1.10"));
        assert!(!redacted.contains("555-123-4567"));
        assert_eq!(redacted.matches("[REDACTED]").count(), 3);
    }

    #[test]
    fn evaluator_flags_pii_and_requires_review() {
        let report = evaluate(EvaluationInput {
            response: "Contact user@example.com. Next step: reset credentials.".into(),
            expected_intent: "contact".into(),
        });
        assert!(report.pii_detected);
        assert!(report.human_review_required);
        assert_eq!(report.maximum_score, 6);
    }
}
