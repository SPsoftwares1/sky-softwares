# Destro Warlock → NVIDIA Isaac Sim Bridge

This package exports the Destro Warlock heterogeneous fleet design into a
versioned, simulator-independent JSON manifest for NVIDIA Isaac Sim and ROS 2.
It deliberately has no NVIDIA Python dependency, so schema generation and
validation run in ordinary CI without a GPU or Isaac Sim installation.

## Upstream compatibility baseline

The initial integration baseline follows NVIDIA's published compatibility
matrix: Isaac Lab `release/3.0.0` with Isaac Sim 6.2. The ROS workspace repository
provides ROS 2 Humble and Jazzy workspaces. The versions are pinned here as
integration targets; update them only after testing the paired upstream releases.

- Isaac Sim: https://github.com/isaac-sim/IsaacSim
- Isaac Lab: https://github.com/isaac-sim/IsaacLab
- ROS workspaces: https://github.com/isaac-sim/IsaacSim-ros_workspaces
- Isaac Sim 6.2 documentation: https://docs.isaacsim.omniverse.nvidia.com/6.2.0/

## Generate a 16-robot scene manifest

```sh
PYTHONPATH=organs/destro-warlock:organs/destro-isaac-bridge \
  python -m destro_isaac.cli \
  --ros-distro jazzy \
  --output build/isaac/mechbot_fleet.json
```

The default output intentionally reports `BLOCKED_PENDING_ROBOT_ASSETS`.
The design repository does not yet contain validated USD/URDF geometry for
all seven robot classes. Do not invent robot meshes or mark those designs
simulation-ready.

Once robot descriptions exist, supply a JSON asset map:

```json
{
  "NEREID_SCOUT": "/absolute/path/to/nereid_scout.usd",
  "ARION_MATRIARCH": "/absolute/path/to/arion_matriarch.usd"
}
```

Then run:

```sh
PYTHONPATH=organs/destro-warlock:organs/destro-isaac-bridge \
  python -m destro_isaac.cli \
  --assets config/isaac_assets.json \
  --world-usd /absolute/path/to/factory.usd \
  --ros-distro jazzy \
  --output build/isaac/mechbot_fleet.json
```

Only classes with supplied assets receive an asset URI; the manifest remains
blocked until every fleet instance has a robot asset. Supported asset suffixes
are USD/USD ASCII/USD crate and URDF. This bridge validates references and
emits scene/prim/ROS namespace assignments; it does not yet load the scene in
Isaac Sim, convert URDF, create collision geometry, or execute physics.

## Fleet namespace layout

Each unit receives a stable namespace and USD prim path, for example:

- `/mechbot/nereid_scout-01`
- `/World/MechBotFleet/nereid_scout-01`

This gives each robot a distinct ROS namespace and stage location. ROS topic
contracts, TF frames, sensor frames, QoS and controller interfaces must be
specified per robot class before live bridge execution.

## Tests

```sh
PYTHONPATH=organs/destro-warlock:organs/destro-isaac-bridge \
  python -m unittest discover -s organs/destro-isaac-bridge/tests -v
```

## Hardware and licensing boundary

Isaac Sim is GPU-intensive and its upstream requirements list supported RTX
workstation/datacenter GPUs. The user's Jetson/rover controller should be
treated as a deployment target only after its ROS 2 and hardware interfaces
are validated; do not assume it can run the full Isaac Sim workstation stack.

The Isaac Sim source repository is Apache-2.0, but the NVIDIA Omniverse Kit SDK,
assets, and other materials may carry separate license terms. Isaac Lab has
its own license files. Review upstream notices before redistributing any
NVIDIA runtime, asset, or bundled component.

No physical robot movement, procurement, or $NT settlement is enabled by this
exporter.
