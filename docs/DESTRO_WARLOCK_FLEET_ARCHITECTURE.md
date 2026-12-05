# Destro Warlock — Neptune Robyte Fleet Architecture

**Status:** Design baseline 0.1  
**Authority:** Destro Warlock  
**Fleet coordinator:** Arion Matriarch  
**Execution boundary:** Simulation and design screening only; no physical actuation

## Fleet concept

MechBot is a heterogeneous robotic fleet and factory toolkit. A single rover is
only one possible chassis. The fleet combines mobile platforms, fixed workcells,
inspection nodes, material-handling systems and shared infrastructure.

| Class | Physical system concept | Primary mission | Fleet count target |
|---|---|---|---:|
| Arion Matriarch | Mobile manipulator / fleet carrier | Orchestrate work, transport tools, handle light manipulation | 1 |
| Nereid Scout | Compact autonomous mobile inspection base | Map, inspect, scan inventory, collect sensor data | 3 |
| Oceanus Titan | Heavy-duty autonomous material platform | Move bins, fixtures and pallet-scale loads | 2 |
| Leviathan Workcell | Fixed industrial manipulator cell | Machine tending, pick/place, assembly and fixture operations | 2 |
| Sentry Inspector | Fixed machine-vision / metrology station | Inspect parts, detect defects, monitor process state | 4 |
| Dispenser Logistics | Autonomous kitting and replenishment platform | Deliver parts, tools and consumables to cells | 2 |
| Teleporter Transfer | Docking / conveyor / transfer interface | Move workpieces between robots, conveyors and stations | 2 |

Target composition: **16 heterogeneous units**. Counts are planning variables, not
purchase quantities. The first design exercise is to compare fleet mixes and
capabilities against a specific factory mission.

## Destro Warlock responsibilities

Destro is the design-space search and engineering optimization organ. It must
generate a reproducible candidate matrix, not invent a single design and call it
optimal. For every candidate, preserve the parameter vector, constraints,
objective values, assumptions, software version and input manifest hash.

### Search dimensions

- Payload class and rated payload.
- Base mass and footprint.
- Target cruise speed and acceleration.
- Drive topology and wheel count.
- Motor torque per wheel and effective wheel radius.
- Battery energy and auxiliary power.
- Terrain grade requirement.
- Manipulator reach and payload where applicable.
- Cost index and serviceability.

### Hard constraints

1. Available wheel torque must meet the modeled grade and acceleration demand.
2. Payload, speed, footprint, runtime and reach must be within the archetype's declared design grid.
3. Candidate generation must be deterministic and bounded.
4. No candidate is a build authorization.
5. Safety-critical parameters require datasheet-backed limits and independent review.
6. The physical E-stop, watchdog and safe-state design are mandatory before any motion test.

### Objectives

Destro maintains a Pareto frontier rather than hiding trade-offs inside one
score. The initial transparent ranking weights are payload 0.25, runtime 0.20,
speed 0.10, reach 0.10, footprint 0.15 and cost index 0.20. Operators can
change these weights per mission, with the chosen profile recorded in evidence.

## Destro-to-factory pipeline

`MISSION → FLEET MIX → PARAMETRIC CANDIDATES → CONSTRAINT FILTER →
PARETO FRONTIER → SIMULATION → CAD / BOM → REVIEW → PROTOTYPE → TEST`

- **Mission:** throughput, payload envelope, cycle time, facility geometry, duty cycle.
- **Fleet mix:** determine which tasks belong to fixed cells versus mobile robots.
- **Parametric candidates:** enumerate architecture and component ranges.
- **Constraint filter:** reject impossible torque, power, geometry and safety combinations.
- **Pareto frontier:** expose cost / performance / footprint trade-offs.
- **Simulation:** verify kinematics, collision clearance, traffic, task cycle and fault cases.
- **CAD / BOM:** export only candidates that pass simulation and engineering review.
- **Prototype / test:** measure actual torque, energy, thermal behavior, payload and reliability.

## Software responsibilities

| Death Knight component | Fleet engineering role |
|---|---|
| Omen | Mission decomposition and variant proposals |
| Destro Warlock | Brute-force design-space exploration and Pareto selection |
| SHADOW | Work packages, dependencies and acceptance criteria |
| Necropolis | Policy, authorization and trusted-evidence gates |
| Grave Scheduler | Bounded concurrent simulation/search execution |
| C++20 | Kinematics, dynamics, collision and physics kernels |
| Zig Rune | Sensor frames, actuator packets and C ABI parsing |
| Rust Crypt | Design registry, signed work receipts and $NT accounting |
| Graveglass / Abyss-DB | Immutable design and test evidence |
| MechBot / Arion | Fleet lifecycle, dispatch, maintenance and resource allocation |

## External engineering interfaces

The fleet should interoperate with ROS 2 rather than inventing a proprietary
replacement for every robot middleware function. Nav2 is a candidate navigation
stack for mobile platforms. Open-RMF is a candidate coordination layer for
heterogeneous fleets and shared facility resources. NVIDIA Isaac Sim is a
candidate simulation environment with ROS 2 integration and multi-robot
software-in-the-loop workflows. These are integration candidates, not claims
that they are already installed or connected.

## Acceptance gates

- Every design candidate is reproducible from a versioned input manifest.
- Every rejected candidate has a machine-readable rejection reason.
- Every selected candidate retains all assumptions and objective values.
- Every mobile platform has an explicit kinematic model and verified stopping envelope.
- Every manipulator has a joint-level payload/reach/torque envelope.
- Fleet simulation includes congestion, blocked routes, communication loss,
  docking failures, low battery, and one robot unavailable.
- No CAD/BOM is marked build-ready before structural, electrical, controls,
  functional-safety and maintainability reviews.
