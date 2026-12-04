# Death Knight (DK) Local Worker Rules
1. Never guess file contents or Cargo package names. Always quote exact lines from `file_read`.
2. Symbolic verification binary is at `/home/skypowell/projects/vendor/egglog/target/release/egglog`.
3. Python symbolic environment is at `/home/skypowell/projects/dk/.venv-dread-math/bin/python`.
4. Rust toolchain is `rustc 1.85.1`. Run `cargo test -p crypt` after any change to `crypt/`.
5. When a paid Stripe mission arrives in `missions.json`, inspect the mission title, run the requested `.egg` or Python verification script, and save the output to `artifacts/mission_<id>.txt`.
