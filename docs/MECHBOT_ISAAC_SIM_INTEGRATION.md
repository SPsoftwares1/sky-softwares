# MechBot Isaac Sim / Isaac Lab Integration Contract

**Owner:** Destro Warlock  
**Fleet:** Neptune Robyte Fleet  
**Status:** Integration baseline — manifest export implemented; simulator execution pending validated robot assets

## Upstream repositories reviewed

| Repository | Responsibility in MechBot | Selected baseline |
|---|---|---|
| isaac-sim/IsaacSim | USD stage, PhysX, RTX sensors, robot import and simulation | Isaac Sim 6.2 |
| isaac-sim/IsaacLab | Robot learning, policy training, batched simulation workflows | release/3.0.0 (compatible with Sim 6.2) |
| isaac-sim/IsaacSim-ros_workspaces | ROS 2 workspace and bridge integration examples | Humble or Jazzy |

The Isaac Lab main branch currently documents its Isaac Sim 6.2 compatibility. The
project must keep the simulator and Lab release pair aligned; do not independently
upgrade one side based only on a newer branch name.

## Responsibility split

- **Destro Warlock:** design-space search, fleet mix, parametric candidate generation,
  feasibility filters, Pareto trade-offs and machine-readable manifests.
- **Isaac Sim:** physical scene, imported robot descriptions, articulated rigid-body
  dynamics, collision, contact, sensors and facility digital twin.
- **Isaac Lab:** training/evaluation of policies against the selected simulated
  embodiments and tasks.
- **ROS 2:** robot-facing message and control interfaces. Namespaces are isolated per
  robot instance.
- **MechBot / Arion Matriarch:** fleet dispatch, lifecycle, maintenance and task
  coordination.
- **Death Knight:** versioned design records, bounded compute, evidence and policy gates.

## Manifest contract

Schema: `mechbot.isaac-fleet/v1`

Each fleet instance has a stable ID, robot class, role, USD prim path, ROS namespace,
and optional USD/URDF asset URI. The exporter validates uniqueness and asset formats.
A manifest without all robot assets is explicitly marked
`BLOCKED_PENDING_ROBOT_ASSETS`. The complete 16-robot roster is represented, but
the export does not fabricate robot geometry.

## Simulation gates before any candidate is called validated

1. Each mobile robot has a dimensioned chassis, wheel radius, wheelbase/track width,
   mass, center of gravity, inertias, wheel collision geometry and drive model.
2. Each manipulator has joint limits, link inertias, collision meshes, actuator limits,
   payload/reach envelope and tool-center-point definition.
3. Sensor models define mount transforms, frame IDs, rates, noise and fields of view.
4. Facility USD contains measured dimensions, obstacles, floor friction and docking/
   transfer geometry.
5. Tests include payload extremes, slopes, stopping, collisions, blocked aisles,
   low battery, communications loss and robot removal.
6. Simulation results are correlated against bench measurements before sim-to-real
   policy deployment.
7. Functional safety, E-stop, watchdog and safe-state design are independently reviewed.

## Platform placement

Isaac Sim belongs on a supported RTX workstation or cloud GPU host. ROS 2 robot
software can be deployed separately to robot computers and controllers. Do not
assume the Jetson Orin NX or ESP32 rover controller can host the full Isaac Sim
workstation runtime. Use the simulator as the engineering/digital-twin environment
and keep deployment targets separate.

## Licensing

The Isaac Sim GitHub source is Apache-2.0, but the upstream documentation identifies
additional licensing for Omniverse Kit SDK and certain assets/materials. Isaac Lab
also has its own license notices. MechBot must preserve upstream notices and verify
redistribution rights before packaging runtimes or assets into a commercial product.
