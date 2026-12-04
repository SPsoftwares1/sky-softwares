use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::Sha256;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};
use tiny_http::{Header, Method, Request, Response, StatusCode};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ApiKeyRecord {
    api_key: String,
    event_id: String,
    #[serde(default)]
    session_id: String,
    customer_email: Option<String>,
    credits_remaining: u64,
    created_at: u64,
}

fn keys_path() -> PathBuf {
    env::var_os("DK_API_KEYS_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("api_keys.json"))
}

fn load_keys(path: &Path) -> Vec<ApiKeyRecord> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_keys(path: &Path, keys: &[ApiKeyRecord]) -> io::Result<()> {
    let data = serde_json::to_string_pretty(keys).map_err(io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, data)?;
    fs::rename(tmp, path)?;
    Ok(())
}

fn mint_api_key(event_id: &str, session_id: &str, email: Option<String>) -> Result<String, String> {
    let path = keys_path();
    let mut keys = load_keys(&path);
    if let Some(existing) = keys.iter().find(|k| k.event_id == event_id) {
        return Ok(existing.api_key.clone());
    }
    let mut mac = HmacSha256::new_from_slice(b"dk-mint-salt").map_err(|e| e.to_string())?;
    mac.update(format!("{}:{}", event_id, crate::now()).as_bytes());
    let token = format!("dk_live_{}", &hex_encode(&mac.finalize().into_bytes())[..32]);
    keys.push(ApiKeyRecord {
        api_key: token.clone(),
        event_id: event_id.to_string(),
        session_id: session_id.to_string(),
        customer_email: email,
        credits_remaining: 100,
        created_at: crate::now(),
    });
    save_keys(&path, &keys).map_err(|e| e.to_string())?;
    Ok(token)
}

fn consume_credit(bearer: &str) -> bool {
    let path = keys_path();
    let mut keys = load_keys(&path);
    if let Some(rec) = keys
        .iter_mut()
        .find(|k| k.api_key == bearer && k.credits_remaining > 0)
    {
        rec.credits_remaining -= 1;
        let _ = save_keys(&path, &keys);
        return true;
    }
    false
}

fn verify_stripe_sig(secret: &str, sig_header: &str, payload: &str) -> Result<(), String> {
    let mut ts = None;
    let mut v1s = Vec::new();
    for part in sig_header.split(',') {
        let p = part.trim();
        if let Some(t) = p.strip_prefix("t=") {
            ts = Some(t);
        } else if let Some(v) = p.strip_prefix("v1=") {
            v1s.push(v);
        }
    }
    let ts = ts.ok_or("Missing t= timestamp")?;
    if v1s.is_empty() {
        return Err("Missing v1= signature".into());
    }
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).map_err(|e| e.to_string())?;
    mac.update(format!("{ts}.{payload}").as_bytes());
    let expected = hex_encode(&mac.finalize().into_bytes());
    if v1s.iter().any(|c| c.as_bytes() == expected.as_bytes()) {
        Ok(())
    } else {
        Err("Invalid Stripe HMAC-SHA256 signature".into())
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn header_val<'a>(req: &'a Request, name: &str) -> Option<&'a str> {
    req.headers()
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str())
}

fn json_response(status: u16, body: Value) -> Response<std::io::Cursor<Vec<u8>>> {
    let mut resp = Response::from_string(body.to_string()).with_status_code(StatusCode(status));
    if let Ok(h) = Header::from_bytes("Content-Type", "application/json") {
        resp.add_header(h);
    }
    resp
}

fn run_egglog(program: &str) -> Result<String, String> {
    let egglog_bin = env::var("DK_EGGLOG_BIN")
        .unwrap_or_else(|_| "/home/skypowell/projects/vendor/egglog/target/release/egglog".into());
    let tmp = env::temp_dir().join(format!("dk-mcp-{}.egg", crate::now()));
    fs::write(&tmp, program).map_err(|e| e.to_string())?;
    let out = Command::new(&egglog_bin)
        .arg(&tmp)
        .output()
        .map_err(|e| format!("Failed to run egglog binary: {e}"))?;
    let _ = fs::remove_file(&tmp);
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).to_string())
    }
}

fn run_symbolic_verify(args: &Value) -> Result<String, String> {
    let py = env::var("DK_DREAD_MATH_PY")
        .unwrap_or_else(|_| "/home/skypowell/projects/dk/.venv-dread-math/bin/python".into());
    let src_dir = env::var("DK_DREAD_MATH_SRC")
        .unwrap_or_else(|_| "/home/skypowell/projects/dk/organs/dread-math/src".into());
    let mut child = Command::new(&py)
        .env("PYTHONPATH", &src_dir)
        .args(["-m", "dread_math.cli"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn dread-math: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        writeln!(stdin, "{}", args.to_string()).map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).to_string())
    }
}

pub fn serve<F>(bind_addr: &str, ledger_path: &Path, mut on_paid: F) -> Result<(), String>
where
    F: FnMut(&Path, &str) -> Result<String, String>,
{
    let webhook_secret = env::var("STRIPE_WEBHOOK_SECRET")
        .map_err(|_| "Set STRIPE_WEBHOOK_SECRET before starting mcp-serve".to_string())?;
    let payment_link = env::var("STRIPE_PAYMENT_LINK")
        .unwrap_or_else(|_| "https://buy.stripe.com/5kQ6oH4F24Gv0dq10h6EU00".to_string());

    let server = tiny_http::Server::http(bind_addr).map_err(|e| e.to_string())?;
    println!("DK Agent Storefront (MCP + Stripe 402 + llms.txt) listening on http://{bind_addr}");

    for mut req in server.incoming_requests() {
        let method = req.method().clone();
        let url = req.url().to_string();

        if method == Method::Get && url == "/.well-known/mcp.json" {
            let _ = req.respond(json_response(200, json!({"name":"dk-symbolic-mcp","version":"0.2.0","endpoint":"https://8-229-223-238.sslip.io/mcp","tools":["egglog_rewrite","symbolic_verify"],"pricing":{"pack_100":"https://buy.stripe.com/5kQ6oH4F24Gv0dq10h6EU00","pack_1000":"https://buy.stripe.com/00w28r0oM4Gv2ly5gx6EU01","dedicated_node_monthly":"https://buy.stripe.com/5kQ28r7Re3CrbW8cIZ6EU02"}})));
            continue;
        }

        if method == Method::Get && url == "/health" {
            let _ = req.respond(json_response(200, json!({"status": "ok", "tools": ["egglog_rewrite", "symbolic_verify"]})));
            continue;
        }

        if method == Method::Get && url == "/llms.txt" {
            let txt = format!(
                "# Death Knight (DK) Symbolic Verification & E-Graph MCP Server\n\
                 > Deterministic CPU-native equality saturation (egglog v0.5.0) & symbolic verification.\n\n\
                 ## Endpoints\n\
                 - POST /mcp (Model Context Protocol JSON-RPC 2.0)\n\
                 - Tools: `egglog_rewrite` (evaluates e-graph equality saturation programs)\n\n\
                 ## Payment & Authentication\n\
                 - Unauthenticated calls return HTTP 402 Payment Required with a Stripe Payment Link.\n\
                 - Purchase 100 tool credits: {payment_link}\n\
                 - Pass `Authorization: Bearer dk_live_<token>` on POST /mcp.\n"
            );
            let mut resp = Response::from_string(txt).with_status_code(StatusCode(200));
            if let Ok(h) = Header::from_bytes("Content-Type", "text/plain; charset=utf-8") {
                resp.add_header(h);
            }
            let _ = req.respond(resp);
            continue;
        }

        if method == Method::Post && url == "/webhooks/stripe" {
            let mut body = String::new();
            if req.as_reader().read_to_string(&mut body).is_err() {
                let _ = req.respond(json_response(400, json!({"error": "Invalid body"})));
                continue;
            }
            let sig = header_val(&req, "Stripe-Signature").unwrap_or("");
            if let Err(e) = verify_stripe_sig(&webhook_secret, sig, &body) {
                let _ = req.respond(json_response(401, json!({"error": e})));
                continue;
            }
            let ev: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            if ev["type"].as_str() == Some("checkout.session.completed") {
                let event_id = ev["id"].as_str().unwrap_or("evt_unknown");
                let session_id = ev["data"]["object"]["id"].as_str().unwrap_or("cs_unknown");
                let email = ev["data"]["object"]["customer_details"]["email"]
                    .as_str()
                    .map(ToString::to_string);
                if let Ok(api_key) = mint_api_key(event_id, session_id, email) {
                    let title = format!("Paid Agent Credit Pack [{}] key={api_key}", event_id);
                    let _ = on_paid(ledger_path, &title);
                    println!("MINTED API key for {event_id}: {api_key}");
                }
            }
            let _ = req.respond(json_response(200, json!({"received": true})));
            continue;
        }

        if method == Method::Get && url.starts_with("/claim") {
            let sid = url.split("session_id=").nth(1).unwrap_or("").split('&').next().unwrap_or("");
            let keys = load_keys(&keys_path());
            if let Some(rec) = keys.iter().find(|k| !sid.is_empty() && k.session_id == sid) {
                let _ = req.respond(json_response(200, json!({
                    "status": "active",
                    "api_key": rec.api_key,
                    "credits_remaining": rec.credits_remaining,
                    "mcp_endpoint": "/mcp",
                    "usage": "Send POST /mcp with header Authorization: Bearer <api_key>"
                })));
            } else {
                let _ = req.respond(json_response(404, json!({
                    "status": "pending_or_not_found",
                    "message": "Pass ?session_id=cs_live_... after completing Stripe checkout."
                })));
            }
            continue;
        }

        if method == Method::Post && url == "/mcp" {
            let mut body = String::new();
            if req.as_reader().read_to_string(&mut body).is_err() {
                let _ = req.respond(json_response(400, json!({"error": "Invalid body"})));
                continue;
            }
            let rpc: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let id = rpc.get("id").cloned().unwrap_or(Value::Null);
            let rpc_method = rpc["method"].as_str().unwrap_or("");

            if rpc_method == "initialize" {
                let _ = req.respond(json_response(
                    200,
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "protocolVersion": "2024-11-05",
                            "capabilities": { "tools": {} },
                            "serverInfo": { "name": "dk-symbolic-mcp", "version": "0.1.0" }
                        }
                    }),
                ));
                continue;
            }

            if rpc_method == "notifications/initialized" || rpc_method.starts_with("notifications/") {
                let _ = req.respond(Response::empty(202));
                continue;
            }

            if rpc_method == "tools/list" {
                let _ = req.respond(json_response(
                    200,
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "tools": [{
                                "name": "egglog_rewrite",
                                "description": "Execute deterministic e-graph equality saturation and symbolic rewriting via egglog v0.5.0.",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "program": { "type": "string", "description": "Valid egglog S-expression program" }
                                    },
                                    "required": ["program"]
                                }
                            }, {
                                "name": "symbolic_verify",
                                "description": "Deterministic symbolic math verification (simplify, differentiate, integrate, equivalent) via dread-math/SymPy.",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "operation": { "type": "string", "enum": ["simplify", "differentiate", "integrate", "equivalent"] },
                                        "expression": { "type": "string" },
                                        "variable": { "type": "string" },
                                        "left": { "type": "string" },
                                        "right": { "type": "string" }
                                    },
                                    "required": ["operation"]
                                }
                            }]
                        }
                    }),
                ));
                continue;
            }

            if rpc_method == "tools/call" {
                let bearer = header_val(&req, "Authorization")
                    .and_then(|v| v.strip_prefix("Bearer "))
                    .unwrap_or("");
                if bearer.is_empty() || !consume_credit(bearer) {
                    let _ = req.respond(json_response(
                        402,
                        json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "error": {
                                "code": 402,
                                "message": "Payment Required: valid Bearer dk_live_... token required.",
                                "payment_url": payment_link,
                                "instructions": "Complete Stripe checkout at payment_url to receive 100 tool credits."
                            }
                        }),
                    ));
                    continue;
                }

                let tool_name = rpc["params"]["name"].as_str().unwrap_or("egglog_rewrite");
                let args = &rpc["params"]["arguments"];
                let res = if tool_name == "symbolic_verify" {
                    run_symbolic_verify(args)
                } else {
                    let program = args["program"].as_str().unwrap_or("");
                    run_egglog(program)
                };
                match res {
                    Ok(output) => {
                        let _ = req.respond(json_response(
                            200,
                            json!({
                                "jsonrpc": "2.0",
                                "id": id,
                                "result": {
                                    "content": [{ "type": "text", "text": output }]
                                }
                            }),
                        ));
                    }
                    Err(err) => {
                        let _ = req.respond(json_response(
                            200,
                            json!({
                                "jsonrpc": "2.0",
                                "id": id,
                                "result": {
                                    "isError": true,
                                    "content": [{ "type": "text", "text": err }]
                                }
                            }),
                        ));
                    }
                }
                continue;
            }
        }

        let _ = req.respond(json_response(404, json!({"error": "Not found"})));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mints_and_consumes_api_key_credits() {
        let tmp_keys = env::temp_dir().join(format!("dk-keys-{}.json", std::process::id()));
        let _ = fs::remove_file(&tmp_keys);
        env::set_var("DK_API_KEYS_FILE", &tmp_keys);

        let key = mint_api_key("evt_test_999", "cs_test_999", Some("agent@buyer.ai".into())).unwrap();
        assert!(key.starts_with("dk_live_"));
        assert!(consume_credit(&key));
        assert!(!consume_credit("dk_live_invalid"));

        let _ = fs::remove_file(&tmp_keys);
    }
}
