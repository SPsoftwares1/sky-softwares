# Zeus Local Operator — AMD Halo quick start

This is the shortest path to checking the local Zeus development stack. It uses Python's standard library and does not install packages, change services, or send source code to a cloud model.

## 1. Run the cockpit check

From the `sky-softwares` repository root:

```bash
python -m zeus.doctor
```

The diagnostic checks Python, the `nullclaw` executable, the OpenAI-compatible local model endpoint at `127.0.0.1:8001/v1/models`, and the DK service health endpoint at `127.0.0.1:8090/health`.

Override defaults without editing source:

```bash
DK_MODEL_BASE_URL=http://127.0.0.1:8001 \
DK_MODEL_NAME=Qwen3-Coder-30B-A3B-Instruct-Q4_K_M \
DK_HEALTH_URL=http://127.0.0.1:8090/health \
python -m zeus.doctor
```

A passing diagnostic proves reachability only. It does not claim that NullClaw has Zeus tools registered or that a model-generated change has been executed.

## 2. Verify the Zeus runtime

```bash
python -m unittest discover -s zeus/tests -v
```

## 3. The intended daily workflow

1. You type a plain-language build request.
2. Zeus turns it into a bounded mission with files in scope, acceptance tests, risk level, and a rollback point.
3. NullClaw uses the configured local Qwen model to inspect and edit the repo.
4. DK runs the declared tests and static checks.
5. Zeus reports the diff, test evidence, and any blocked actions.
6. You approve the patch before consequential actions such as deployment, external messages, purchases, or secret changes.

## Current integration boundary

The current runtime validates and executes registered Python capabilities; it does not yet call Qwen, invoke NullClaw, or expose a complete coding-agent loop. Do not treat the daily workflow above as implemented until the adapter, repo workspace tools, test runner, and approval path have all been connected and exercised locally. The diagnostic is the first operator-facing step: it tells us which local dependencies are actually reachable before wiring them together.

## Local-first defaults

- Model endpoint: `http://127.0.0.1:8001`
- Expected model: `Qwen3-Coder-30B-A3B-Instruct-Q4_K_M`
- DK health: `http://127.0.0.1:8090/health`
- No cloud fallback is attempted.
- No credentials or source files are printed by the diagnostic.
