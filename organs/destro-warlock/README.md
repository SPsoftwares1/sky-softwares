# Destro Warlock — MechBot Fleet Forge

Destro Warlock is the mechanical/electrical design-space exploration organ for the
Neptune Robyte fleet. It is not a rover-only project. Its initial fleet blueprint
contains seven distinct physical archetypes and a 16-unit target composition:

| Class | Fleet role | Target |
|---|---|---:|
| Arion Matriarch | Mobile manipulation and fleet coordination | 1 |
| Nereid Scout | Inspection, mapping, inventory | 3 |
| Oceanus Titan | Heavy material transport | 2 |
| Leviathan Workcell | Stationary manipulation and machine tending | 2 |
| Sentry Inspector | Fixed inspection and machine vision | 4 |
| Dispenser Logistics | Parts kitting and replenishment | 2 |
| Teleporter Transfer | Docking and inter-cell transfer | 2 |

## Run

```sh
PYTHONPATH=organs/destro-warlock python -m destro.cli fleet
PYTHONPATH=organs/destro-warlock python -m destro.cli search --limit 12 --output build/destro/fleet-search.json
PYTHONPATH=organs/destro-warlock python -m unittest discover -s organs/destro-warlock/tests -v
```

## Destro search loop

1. Enumerate every discrete combination in each archetype's declared design grid.
2. Reject mobile candidates whose per-wheel torque is below the grade + acceleration requirement.
3. Estimate runtime and power using explicit screening assumptions.
4. Compute a Pareto frontier across payload, runtime, speed, reach, footprint and cost index.
5. Rank the frontier with published normalized weights and emit JSON for review.

The output is a screening shortlist, not a fabricated CAD assembly or validated
robot design. The current model uses an explicit 100 mm effective wheel-radius
assumption for mobile platforms and coarse power estimates. It does not yet model
wheel slip, motor thermal limits, gearboxes, structural stress, center of gravity,
battery discharge curves, manipulators' joint torque envelopes, braking distance,
or safety-rated control. Those are required before hardware selection.

## Stack integration

- **Omen** proposes mission and design variants.
- **Destro Warlock** enumerates and scores mechanical/electrical configurations.
- **SHADOW** decomposes approved designs into engineering work packages.
- **Necropolis** enforces policy and evidence gates.
- **Grave Scheduler** runs bounded simulation/optimization batches.
- **C++20** hosts future physics and kinematics kernels.
- **Zig Rune** handles compact sensor/actuator protocol parsing.
- **Rust Crypt** coordinates design records, signed work receipts and later $NT settlement.
- **Graveglass / Abyss-DB** preserve manifests, assumptions, CAD exports, simulation logs and verification evidence.
- **MechBot / Arion Matriarch** manages the fleet lifecycle; no robot can bypass safety interlocks.

## Evidence status

The fleet composition and search engine are design-stage software. No CAD, FEA,
robot physics simulation, firmware, motor sizing validation, or physical fleet
deployment is claimed by this package. Hardware interfaces must be confirmed
against exact component datasheets before actuation or procurement.
