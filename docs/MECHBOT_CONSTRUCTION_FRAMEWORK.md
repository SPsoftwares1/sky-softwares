# MechBot Construction Framework

Implements the uploaded MechBot document's three-layer Orchestration / Chassis / Execution architecture and its TF2 Engineer build-maintain-upgrade hierarchy.

- **Guardian Module / Sentry:** bounded structured event observation and auditable alerts.
- **Supply Node / Dispenser:** bounded cache and evidence-linked skill metadata; generated skills are not executable.
- **Conduit Pair / Teleporter:** allowlisted local file transfer, maximum byte limit, SHA-256 verification.
- **Digital Metal:** local resource credits using the source example costs (Sentry 130, Dispenser 100, Teleporter 125, upgrade 200).
- **Pareto Caliper:** non-dominated selection across cost, latency, and risk.
- **Darwin-Gödel Hammer:** represented by evidence-based candidate promotion boundaries, not arbitrary self-modifying code.
- **BLINK:** in-memory mission-state anchors; it does not roll back physical or external actions.
- **J-ROBOL:** restricted parser for LOAD_MODULE / BUILD / STORM manifests that emits a plan-only JSON representation.

The source names Nemotron and NemoClaw but does not provide provider endpoints or tool schemas. The source identifies a Waveshare 4WD / ESP32 mobile chassis but does not provide its exact firmware protocol, pinout, motor controller, sensor models, or electrical limits. Those integrations are therefore explicit interfaces, not invented working drivers. Physical movement and procurement are opt-in and require operator approval. No order or payment is performed.
