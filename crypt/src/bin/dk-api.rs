use hmac::{Hmac, Mac};
use rusqlite::{params, Connection};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env,
    io::{Read, Write},
    time::{SystemTime, UNIX_EPOCH},
};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

type HmacSha256 = Hmac<Sha256>;
const MAX_BODY_BYTES: usize = 64 * 1024;
const SIGNATURE_TOLERANCE_SECONDS: u64 = 300;

#[derive(Clone)]
struct Config {
    bind: String,
    database: String,
    stripe_secret: String,
    stripe_webhook_secret: String,
    stripe_price_id: String,
    public_base_url: String,
    api_key_secret: String,
}

#[derive(Debug, Deserialize)]
struct Incident {
    id: String,
    summary: String,
    #[serde(default)]
    logs: String,
    #[serde(default)]
    requested_action: String,
}

fn required_env(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("missing required environment variable {name}"))
}

fn load_config() -> Result<Config, String> {
    let public_base_url = required_env("DK_PUBLIC_BASE_URL")?;
    if !(public_base_url.starts_with("https://") || public_base_url.starts_with("http://localhost")) {
        return Err("DK_PUBLIC_BASE_URL must use HTTPS (HTTP is allowed only for localhost)".into());
    }
    let api_key_secret = required_env("DK_API_KEY_SECRET")?;
    if api_key_secret.len() < 32 {
        return Err("DK_API_KEY_SECRET must contain at least 32 characters".into());
    }
    Ok(Config {
        bind: env::var("DK_API_BIND").unwrap_or_else(|_| "127.0.0.1:8090".into()),
        database: env::var("DK_API_DATABASE).unwrap_or_else(|_| "dk-api.sqlite3".into()),
        stripe_secret: required_env("STRIPE_SECRET_KEY")?,
        stripe_webhook_secret: required_env("STRIPE_WEBHOOK_SECRET")?,
        stripe_price_id: required_env("STRIPE_PRICE_ID")?,
        public_base_url,
        api_key_secret,
    })
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn open_db(config: &Config) -> Result<Connection, String> {
    let db = Connection::open(&config.database).map_err(|e| e.to_string())?;
    db.execute_batch(
        "PRAGMA journal_mode=WAL;
         PRAGMA foreign_keys=ON;
         CREATE TABLE IF NOT EXISTS subscriptions (
             stripe_subscription_id TEXT PRIMARY KEY,
             api_key_hash TEXT NOT NULL UNIQUE,
             status TEXT NOT NULL,
             updated_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS processed_stripe_events (
             event_id TEXT PRIMARY KEY,
             processed_at INTEGER NOT NULL
         );",
    )
    .map_err(|e| e.to_string())?;
    Ok(db)
}

fn sha256_hex(value: &str) -> String {
    hex::encode(Sha256::digest(value.as_bytes()))
}

fn derive_api_key(config: &Config, checkout_session_id: &str) -> Result<String, String> {
    let mut mac = HmacSha256::new_from_slice(config.api_key_secret.as_bytes())
        .map_err(|e| e.to_string())?;
    mac.update(checkout_session_id.as_bytes());
    let prefix = if config.stripe_secret.starts_with("sk_test_") {
        "dk_test_"
    } else {
        "dk_live_"
    };
    Ok(format!("{prefix}{}", hex::encode(mac.finalize().into_bytes())))
}

fn verify_stripe_signature(payload: &str, signature_header: &str, secret: &str) -> bool {
    let mut timestamp = None;
    let mut signatures = Vec::new();
    for part in signature_header.split(',') {
        let Some((key, value)) = part.trim().split_once('=') else {
            continue;
        };
        match key {
            "t" => timestamp = value.parse::<u64>().ok(),
            "v1" => signatures.push(value.to_string()),
            _ => {}
        }
    }
    let Some(timestamp) = timestamp else {
        return false;
    };
    if now_unix().abs_diff(timestamp) > SIGNATURE_TOLERANCE_SECONDS {
        return false;
    }
    let signed_payload = format!("{timestamp}.{payload}");
    for signature in signatures {
        let Ok(signature_bytes) = hex::decode(signature) else {
            continue;
        };
        let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
            return false;
        };
        mac.update(signed_payload.as_bytes());
        if mac.verify_slice(&signature_bytes).is_ok() {
            return true;
        }
    }
    false
}

fn stripe_get(config: &Config, resource: &str) -> Result<Value, String> {
    if resource.contains("..") || resource.contains('?') || resource.contains('#') {
        return Err("invalid Stripe resource identifier".into());
    }
    let response = ureq::get(&format!("https://api.stripe.com/v1/{resource}"))
        .set("Authorization", &format!("Bearer {}", config.stripe_secret))
        .call()
        .map_err(|e| format!("Stripe API request failed: {e}"))?;
    response
        .into_json::<Value>()
        .map_err(|e| format!("Stripe returned invalid JSON: {e}"))
}

fn stripe_subscription_status(config: &Config, subscription_id: &str) -> Result<String, String> {
    if !subscription_id.starts_with("sub_")
        || !subscription_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err("invalid Stripe subscription identifier".into());
    }
    let subscription = stripe_get(config, &format!("subscriptions/{subscription_id}"))?;
    subscription
        .get("status")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "Stripe subscription response omitted status".into())
}

fn upsert_subscription(
    config: &Config,
    subscription_id: &str,
    api_key_hash: &str,
    status: &str,
) -> Result<(), String> {
    let db = open_db(config)?;
    db.execute(
        "INSERT INTO subscriptions (stripe_subscription_id, api_key_hash, status, updated_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(stripe_subscription_id) DO UPDATE SET
           api_key_hash=excluded.api_key_hash,
           status=excluded.status,
           updated_at=excluded.updated_at",
        params![subscription_id, api_key_hash, status, now_unix()],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn update_subscription_status(
    config: &Config,
    subscription_id: &str,
    status: &str,
) -> Result<(), String> {
    let db = open_db(config)?;
    db.execute(
        "UPDATE subscriptions SET status=?1, updated_at=?2 WHERE stripe_subscription_id=?3",
        params![status, now_unix(), subscription_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn subscription_is_active(status: &str) -> bool {
    matches!(status, "active" | "trialing")
}

fn checkout_session_id_from_url(path: &str) -> Result<String, String> {
    let parsed = url::Url::parse(&format!("http://localhost{path}"))
        .map_err(|e| format!("invalid request URL: {e}"))?;
    let id = parsed
        .query_pairs()
        .find(|(key, _)| key == "session_id")
        .map(|(_, value)| value.into_owned())
        .ok_or_else(|| "missing session_id".to_string())?;
    if !id.starts_with("cs_")
        || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err("invalid Checkout Session identifier".into());
    }
    Ok(id)
}

fn fulfill_checkout_session(config: &Config, session_id: &str) -> Result<(String, String), String> {
    let session = stripe_get(config, &format!("checkout/sessions/{session_id}"))?;
    let mode = session.get("mode").and_then(Value::as_str).unwrap_or_default();
    let session_status = session.get("status").and_then(Value::as_str).unwrap_or_default();
    let payment_status = session
        .get("payment_status")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let subscription_id = session
        .get("subscription")
        .and_then(Value::as_str)
        .ok_or_else(|| "Checkout Session has no subscription".to_string())?;

    if mode != "subscription"
        || session_status != "complete"
        || !matches!(payment_status, "paid" | "no_payment_required")
    {
        return Err("Checkout Session is not a completed, paid subscription".into());
    }

    let status = stripe_subscription_status(config, subscription_id)?;
    if !subscription_is_active(&status) {
        return Err(format!("subscription is not active (current status: {status})"));
    }

    let api_key = derive_api_key(config, session_id)?;
    upsert_subscription(config, subscription_id, &sha256_hex(&api_key), &status)?;
    Ok((api_key, status))
}

fn process_stripe_event(config: &Config, event: &Value) -> Result<(), String> {
    let event_id = event
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| "Stripe event omitted id".to_string())?;
    let event_type = event
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| "Stripe event omitted type".to_string())?;
    let object = event
        .pointer("/data/object")
        .ok_or_else(|| "Stripe event omitted data.object".to_string())?;

    {
        let db = open_db(config)?;
        let exists: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM processed_stripe_events WHERE event_id=?1)",
                [event_id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        if exists {
            return Ok(());
        }
    }

    match event_type {
        "checkout.session.completed" | "checkout.session.async_payment_succeeded" => {
            if object.get("mode").and_then(Value::as_str) == Some("subscription") {
                let session_id = object
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "Checkout Session event omitted id".to_string())?;
                if !session_id.starts_with("cs_")
                    || !session_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    return Err("invalid Checkout Session id in event".into());
                }
                // Retrieve current Stripe state; never trust an old event snapshot to grant access.
                let _ = fulfill_checkout_session(config, session_id)?;
            }
        }
        "customer.subscription.created"
        | "customer.subscription.updated"
        | "customer.subscription.deleted" => {
            let subscription_id = object
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| "Subscription event omitted id".to_string())?;
            let current_status = stripe_subscription_status(config, subscription_id)?;
            update_subscription_status(config, subscription_id, &current_status)?;
        }
        _ => {}
    }

    let db = open_db(config)?;
    db.execute(
        "INSERT OR IGNORE INTO processed_stripe_events (event_id, processed_at) VALUES (?1, ?2)",
        params![event_id, now_unix()],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn redact_text(input: &str) -> String {
    input
        .split_whitespace()
        .map(|token| {
            let clean = token.trim_matches(|c: char| {
                !c.is_ascii_alphanumeric() && c != '@' && c != '.' && c != '-' && c != '_'
            });
            let email_like = clean.contains('@') && clean.rsplit_once('.').is_some();
            let ipv4_like = clean.split('.').count() == 4
                && clean.split('.').all(|part| part.parse::<u8>().is_ok());
            let digits = clean.chars().filter(|c| c.is_ascii_digit()).count();
            let phone_like = digits >= 10
                && clean
                    .chars()
                    .all(|c| c.is_ascii_digit() || "+()-.".contains(c));
            if email_like || ipv4_like || phone_like {
                token.replace(clean, "[REDACTED]")
            } else {
                token.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn triage(incident: Incident) -> Value {
    let requested = incident.requested_action.trim().to_ascii_lowercase();
    let summary = incident.summary.trim().to_ascii_lowercase();
    let (action, confidence, mutating) = match requested.as_str() {
        "vpn_diagnostic" => ("run_vpn_diagnostic", 0.96, false),
        "account_unlock" => ("request_account_unlock", 0.96, true),
        "password_reset" => ("request_password_reset", 0.96, true),
        "license_provisioning" => ("request_license_provisioning", 0.94, true),
        "delete_account" | "disable_account" | "revoke_access" => {
            ("privileged_change", 0.99, true)
        }
        "" if summary.contains("vpn") => ("collect_vpn_diagnostics", 0.82, false),
        _ => ("classify_and_escalate", 0.50, false),
    };
    let (decision, rationale) = if mutating {
        (
            "escalate_to_human",
            "Requested operation changes identity, access, or account state; human approval is required.",
        )
    } else if confidence >= 0.90 && action == "run_vpn_diagnostic" {
        (
            "autonomous_action",
            "Allowlisted local diagnostic proposal; no external system is modified.",
        )
    } else {
        (
            "escalate_to_human",
            "Insufficient evidence or action is not on the non-mutating allowlist.",
        )
    };
    json!({
        "incident_id": incident.id,
        "decision": decision,
        "confidence": confidence,
        "proposed_action": action,
        "mutating_action": mutating,
        "redacted_summary": redact_text(&incident.summary),
        "redacted_logs": redact_text(&incident.logs),
        "rationale": rationale,
        "engine": "dk-supportcrypt-rules-1.0"
    })
}

fn request_header<'a>(request: &'a Request, name: &str) -> Option<&'a str> {
    request
        .headers()
        .iter()
        .find(|header| header.field.equiv(name))
        .map(|header| header.value.as_str())
}

fn read_body(request: &mut Request) -> Result<String, String> {
    let mut bytes = Vec::new();
    request
        .as_reader()
        .take((MAX_BODY_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_BODY_BYTES {
        return Err("request body exceeds 64 KiB limit".into());
    }
    String::from_utf8(bytes).map_err(|e| format!("request body is not UTF-8: {e}"))
}

fn json_response(request: Request, status: u16, value: Value) {
    let body = serde_json::to_string(&value).unwrap_or_else(|_| "{\"error\":\"serialization failure\"}".into());
    let response = Response::from_string(body)
        .with_status_code(StatusCode(status))
        .with_header(Header::from_bytes("Content-Type", "application/json").expect("static header"));
    let _ = request.respond(response);
}

fn text_response(request: Request, status: u16, body: &str) {
    let response = Response::from_string(body.to_owned())
        .with_status_code(StatusCode(status))
        .with_header(Header::from_bytes("Content-Type", "text/plain; charset=utf-8").expect("static header"))
        .with_header(Header::from_bytes("Cache-Control", "no-store").expect("static header"));
    let _ = request.respond(response);
}

fn handle_request(mut request: Request, config: &Config) {
    let method = request.method().clone();
    let path = request.url().to_owned();

    if method == Method::Get && path == "/healthz" {
        json_response(request, 200, json!({"status":"ok","service":"dk-supportcrypt"}));
        return;
    }

    if method == Method::Post && path == "/billing/checkout" {
        let form = [
            ("mode", "subscription"),
            ("line_items[0][price]", config.stripe_price_id.as_str()),
            ("line_items[0][quantity]", "1"),
            (
                "success_url",
                // Stripe replaces this literal with the completed Checkout Session id.
                Box::leak(format!("{}/billing/success?session_id={{CHECKOUT_SESSION_ID}}", config.public_base_url.trim_end_matches('/')).into_boxed_str()) as &str,
            ),
            (
                "cancel_url",
                Box::leak(format!("{}/pricing?checkout=cancelled", config.public_base_url.trim_end_matches('/')).into_boxed_str()) as &str,
            ),
        ];
        let result = ureq::post("https://api.stripe.com/v1/checkout/sessions")
            .set("Authorization", &format!("Bearer {}", config.stripe_secret))
            .send_form(&form)
            .map_err(|e| e.to_string())
            .and_then(|response| response.into_json::<Value>().map_err(|e| e.to_string()));
        match result {
            Ok(session) => {
                if let Some(url) = session.get("url").and_then(Value::as_str) {
                    json_response(request, 200, json!({"checkout_url":url}));
                } else {
                    json_response(request, 502, json!({"error":"Stripe response omitted Checkout URL"}));
                }
            }
            Err(error) => json_response(request, 502, json!({"error":"Stripe Checkout creation failed","detail":error})),
        }
        return;
    }

    if method == Method::Get && path.starts_with("/billing/success") {
        let result = checkout_session_id_from_url(&path)
            .and_then(|session_id| fulfill_checkout_session(config, &session_id));
        match result {
            Ok((api_key, status)) => {
                text_response(
                    request,
                    200,
                    &format!("Subscription active ({status}). Your API key:\n{api_key}\n\nStore this key securely. It will not be shown in application logs."),
                );
            }
            Err(error) => json_response(request, 409, json!({"error":error})),
        }
        return;
    }

    if method == Method::Post && path == "/webhooks/stripe" {
        let signature = request_header(&request, "Stripe-Signature").unwrap_or("").to_owned();
        let body = match read_body(&mut request) {
            Ok(body) => body,
            Err(error) => {
                json_response(request, 413, json!({"error":error}));
                return;
            }
        };
        if !verify_stripe_signature(&body, &signature, &config.stripe_webhook_secret) {
            json_response(request, 400, json!({"error":"invalid Stripe webhook signature"}));
            return;
        }
        let event: Value = match serde_json::from_str(&body) {
            Ok(event) => event,
            Err(error) => {
                json_response(request, 400, json!({"error":format!("invalid event JSON: {error}")}));
                return;
            }
        };
        match process_stripe_event(config, &event) {
            Ok(()) => json_response(request, 200, json!({"received":true})),
            Err(error) => json_response(request, 500, json!({"error":"webhook processing failed","detail":error})),
        }
        return;
    }

    if method == Method::Post && path == "/v1/triage" {
        let authorization = request_header(&request, "Authorization").unwrap_or("");
        let Some(api_key) = authorization.strip_prefix("Bearer ") else {
            json_response(request, 401, json!({"error":"Bearer API key required"}));
            return;
        };
        let key_hash = sha256_hex(api_key);
        let active = open_db(config)
            .and_then(|db| {
                db.query_row(
                    "SELECT status FROM subscriptions WHERE api_key_hash=?1",
                    [key_hash],
                    |row| row.get::<_, String>(0),
                )
                .map_err(|e| e.to_string())
            })
            .map(|status| subscription_is_active(&status))
            .unwrap_or(false);
        if !active {
            json_response(request, 403, json!({"error":"subscription inactive or API key invalid"}));
            return;
        }
        let body = match read_body(&mut request) {
            Ok(body) => body,
            Err(error) => {
                json_response(request, 413, json!({"error":error}));
                return;
            }
        };
        let incident: Incident = match serde_json::from_str(&body) {
            Ok(incident) => incident,
            Err(error) => {
                json_response(request, 400, json!({"error":format!("invalid incident JSON: {error}")}));
                return;
            }
        };
        if incident.id.trim().is_empty() || incident.summary.trim().is_empty() {
            json_response(request, 400, json!({"error":"incident id and summary must be non-empty"}));
            return;
        }
        json_response(request, 200, triage(incident));
        return;
    }

    json_response(request, 404, json!({"error":"not found"}));
}

fn run() -> Result<(), String> {
    let config = load_config()?;
    open_db(&config)?;
    let server = Server::http(&config.bind).map_err(|e| format!("cannot bind HTTP server: {e}"))?;
    eprintln!("DK-SUPPORTCRYPT API listening on {}", config.bind);
    for request in server.incoming_requests() {
        handle_request(request, &config);
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("dk-api: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signature_for(payload: &str, secret: &str, timestamp: u64) -> String {
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(format!("{timestamp}.{payload}").as_bytes());
        format!("t={timestamp},v1={}", hex::encode(mac.finalize().into_bytes()))
    }

    #[test]
    fn verifies_current_stripe_signature_and_rejects_tampering() {
        let payload = "{\"id\":\"evt_example\"}";
        let secret = "whsec_test_secret";
        let signature = signature_for(payload, secret, now_unix());
        assert!(verify_stripe_signature(payload, &signature, secret));
        assert!(!verify_stripe_signature("{\"id\":\"evt_changed\"}", &signature, secret));
    }

    #[test]
    fn rejects_stale_stripe_signature() {
        let payload = "{}";
        let secret = "whsec_test_secret";
        let signature = signature_for(payload, secret, now_unix().saturating_sub(600));
        assert!(!verify_stripe_signature(payload, &signature, secret));
    }

    #[test]
    fn triage_never_autonomously_performs_account_mutations() {
        let output = triage(Incident {
            id: "INC-1".into(),
            summary: "Unlock this account".into(),
            logs: String::new(),
            requested_action: "account_unlock".into(),
        });
        assert_eq!(output["decision"], "escalate_to_human");
        assert_eq!(output["mutating_action"], true);
    }

    #[test]
    fn triage_allows_only_explicit_non_mutating_vpn_diagnostic() {
        let output = triage(Incident {
            id: "INC-2".into(),
            summary: "VPN failure".into(),
            logs: "gateway timeout".into(),
            requested_action: "vpn_diagnostic".into(),
        });
        assert_eq!(output["decision"], "autonomous_action");
        assert_eq!(output["mutating_action"], false);
    }

    #[test]
    fn redacts_email_ipv4_and_phone_like_tokens() {
        let result = redact_text("user@example.com 192.168.1.10 555-123-4567");
        assert!(!result.contains("user@example.com"));
        assert!(!result.contains("192.168.1.10"));
        assert!(!result.contains("555-123-4567"));
        assert_eq!(result.matches("[REDACTED]").count(), 3);
    }

    #[test]
    fn api_keys_are_deterministic_per_checkout_session_and_environment() {
        let config = Config {
            bind: "127.0.0.1:8090".into(),
            database: ":memory:".into(),
            stripe_secret: "sk_test_example".into(),
            stripe_webhook_secret: "whsec_example".into(),
            stripe_price_id: "price_example".into(),
            public_base_url: "http://localhost:8090".into(),
            api_key_secret: "01234567890123456789012345678901".into(),
        };
        let first = derive_api_key(&config, "cs_test_123").unwrap();
        let second = derive_api_key(&config, "cs_test_123").unwrap();
        assert_eq!(first, second);
        assert!(first.starts_with("dk_test_"));
        assert_ne!(sha256_hex(&first), first);
    }
}
