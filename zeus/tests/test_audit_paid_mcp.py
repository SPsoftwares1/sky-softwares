import unittest

from audit_paid_mcp import audit


class PaidMcpAuditTests(unittest.TestCase):
    def test_detects_hardcoded_key_derivation_secret(self):
        source = '''
fn mint_api_key() {
    let mac = HmacSha256::new_from_slice(b"fixed-secret").unwrap();
}
fn consume_credit() {}
'''
        self.assertIn("ZEUS-MCP-001", {f.rule for f in audit(source)})

    def test_detects_stale_timestamp_acceptance(self):
        source = '''
fn verify_stripe_sig() {
    let ts = header.strip_prefix("t=");
}
fn hex_encode() {}
'''
        self.assertIn("ZEUS-MCP-002", {f.rule for f in audit(source)})

    def test_detects_charge_before_execution_and_unknown_fallback(self):
        source = '''
if rpc_method == "tools/call" {
    if !consume_credit(token) { return; }
    let result = if tool == "symbolic_verify" {
        run_symbolic_verify(args)
    } else {
        let program = args["program"];
        run_egglog(program)
    };
}
let _ = req.respond(json_response(404, body));
'''
        rules = {f.rule for f in audit(source)}
        self.assertIn("ZEUS-MCP-003", rules)
        self.assertIn("ZEUS-MCP-004", rules)

    def test_does_not_flag_safe_dispatch_order_or_allowlist(self):
        source = '''
fn mint_api_key() { let token = getrandom(); }
fn consume_credit() {}
fn verify_stripe_sig() { check_timestamp_tolerance(); }
if rpc_method == "tools/call" {
    let result = match tool {
        "symbolic_verify" => run_symbolic_verify(args),
        "egglog_rewrite" => run_egglog(args),
        _ => return Err("unknown tool"),
    };
    if result.is_ok() { consume_credit(token); }
}
let _ = req.respond(json_response(404, body));
'''
        self.assertEqual([], audit(source))


if __name__ == "__main__":
    unittest.main()
