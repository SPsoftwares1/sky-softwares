# MechBot — the Engineer's Digital Robotics Chassis

Implements the uploaded design's three layers: **Orchestration**, **Chassis**, and **Execution**. The vocabulary is retained: Guardian Module (Sentry), Supply Node (Dispenser), Conduit Pair (Teleporter), Digital Metal, WRENCH, BLINK, Pareto Caliper, Darwin-Gödel Hammer, and J-ROBOL.

## Install and run

```sh
python3 -m venv .venv-mechbot
. .venv-mechbot/bin/activate
python -m pip install -e organs/mechbot
mechbot --config organs/mechbot/examples/mechbot_config.txt inspect
mechbot --config organs/mechbot/examples/mechbot_config.txt plan
mechbot --config organs/mechbot/examples/mechbot_config.txt observe '{"sequence":1,"severity":"critical","message":"thermal throttle"}'
mechbot compile organs/mechbot/examples/poseidons_galleon.jrb
PYTHONPATH=organs/mechbot python -m unittest discover -s organs/mechbot/tests -v
```

## Engineer mapping

| TF2 | MechBot | Behavior |
|---|---|---|
| Sentry | Guardian Module | Deterministic event observer and auditable alert. |
| Dispenser | Supply Node | Bounded LRU cache and evidence-linked, non-executable skill catalog. |
| Teleporter | Conduit Pair | Allowlisted local transfer with byte cap and SHA-256 verification. |
| Metal | Digital Metal | Bounded local resource ledger; no overspending. |
| Wrench | WRENCH | Repair and level 1–3 upgrade operations. |
| Eureka Effect | BLINK | In-memory mission-state anchor and restore. |
| Loadout | Pareto Caliper | Non-dominated candidate filtering over cost, latency, risk. |

The initial Guardian Module consumes 130 Digital Metal. Stable planning builds the Dispenser (100) and Teleporter (125); high threat prioritizes monitoring. These credits are an internal resource abstraction, not money or generated compute.

## Physical and M2M boundary

The PDF identifies a Waveshare 4WD rover / ESP32 concept, but does not specify exact SKU, firmware protocol, baud rate, pin map, sensor models, electrical limits, or E-stop wiring. The default rover is simulated. The optional JSON-lines UART adapter is a protocol contract only; the ESP32 firmware must implement it. Physical movement is disabled by default, requires operator approval and short bounded pulses, and checks E-stop and motor-fault telemetry. An independent electrical E-stop is mandatory.

M2M procurement validates typed supplier quotes against part identity, budget, tolerance, and capability. Procurement is disabled by default. Even when enabled, the implementation only solicits quotes; it never places orders, signs contracts, or sends payments. Supplier-specific MCP adapters require actual provider API schemas.

## J-ROBOL status

The manifest preserves the design vocabulary and compiles a restricted declarative subset to an inspectable JSON plan. Unknown modules fail closed. This is not yet a native compiler, Cobalt transpiler, LSP, or general-purpose runtime. Model output is untrusted; no generated code is executed. BLINK cannot undo physical or external actions.
