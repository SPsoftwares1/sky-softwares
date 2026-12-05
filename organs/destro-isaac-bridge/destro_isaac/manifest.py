"""Export Destro fleet designs into an Isaac Sim / ROS 2 scene manifest.

The exporter is simulator-independent. It does not import NVIDIA modules, so
schema validation and CI work on ordinary Python hosts without a GPU.
"""
from __future__ import annotations

import json
from pathlib import Path
from typing import Any, Mapping

from destro.engine import fleet_blueprint

SCHEMA_VERSION = "mechbot.isaac-fleet/v1"
ISAAC_SIM_VERSION = "6.2"
ISAAC_LAB_VERSION = "3.0.0"
SUPPORTED_ROS_DISTROS = ("humble", "jazzy")


class ManifestError(ValueError):
    """Raised when a fleet manifest cannot be safely constructed."""


def build_manifest(
    asset_map: Mapping[str, str] | None = None,
    ros_distro: str = "jazzy",
    world_usd: str | None = None,
) -> dict[str, Any]:
    if ros_distro not in SUPPORTED_ROS_DISTROS:
        raise ManifestError(
            f"unsupported ROS 2 distribution {ros_distro!r}; "
            f"choose one of {', '.join(SUPPORTED_ROS_DISTROS)}"
        )
    assets = dict(asset_map or {})
    blueprint = fleet_blueprint()
    robots: list[dict[str, Any]] = []
    ordinal = 0

    for robot_class in blueprint["classes"]:
        class_name = robot_class["name"]
        asset_uri = assets.get(class_name)
        for index in range(1, int(robot_class["count_target"]) + 1):
            ordinal += 1
            instance_id = f"{class_name.lower()}-{index:02d}"
            robots.append({
                "id": instance_id,
                "class": class_name,
                "role": robot_class["role"],
                "asset_uri": asset_uri,
                "asset_format": (
                    Path(asset_uri).suffix.lower().lstrip(".")
                    if asset_uri else None
                ),
                "prim_path": f"/World/MechBotFleet/{instance_id}",
                "ros_namespace": f"/mechbot/{instance_id}",
                "spawn_index": ordinal,
                "readiness": (
                    "ASSET_CONFIGURED" if asset_uri
                    else "BLOCKED_MISSING_ROBOT_ASSET"
                ),
            })

    missing = sorted({
        robot["class"] for robot in robots if not robot["asset_uri"]
    })
    return {
        "schema": SCHEMA_VERSION,
        "fleet": blueprint["fleet"],
        "design_authority": blueprint["design_authority"],
        "simulation": {
            "simulator": "NVIDIA Isaac Sim",
            "target_version": ISAAC_SIM_VERSION,
            "isaac_lab_target_version": ISAAC_LAB_VERSION,
            "ros_distro": ros_distro,
            "world_usd": world_usd,
            "physics_backend": "physx",
            "time_step_s": 0.01,
            "rendering": "RTX",
            "status": (
                "READY_FOR_ASSET_IMPORT" if not missing
                else "BLOCKED_PENDING_ROBOT_ASSETS"
            ),
        },
        "fleet_count": len(robots),
        "robot_classes": len(blueprint["classes"]),
        "missing_robot_assets": missing,
        "robots": robots,
        "safety": {
            "simulation_only": True,
            "hardware_actuation_enabled": False,
            "procurement_authorized": False,
            "requires_review_before_simulation": True,
        },
    }


def validate_manifest(manifest: Mapping[str, Any]) -> None:
    if manifest.get("schema") != SCHEMA_VERSION:
        raise ManifestError("unknown manifest schema")
    robots = manifest.get("robots")
    if not isinstance(robots, list) or not robots:
        raise ManifestError("robots must be a non-empty array")
    ids = [robot.get("id") for robot in robots]
    namespaces = [robot.get("ros_namespace") for robot in robots]
    prim_paths = [robot.get("prim_path") for robot in robots]
    if len(ids) != len(set(ids)):
        raise ManifestError("robot instance IDs must be unique")
    if len(namespaces) != len(set(namespaces)):
        raise ManifestError("ROS namespaces must be unique")
    if len(prim_paths) != len(set(prim_paths)):
        raise ManifestError("USD prim paths must be unique")
    for robot in robots:
        asset_uri = robot.get("asset_uri")
        if asset_uri is not None:
            if not isinstance(asset_uri, str) or not asset_uri.strip():
                raise ManifestError("asset_uri must be a non-empty string or null")
            if Path(asset_uri).suffix.lower() not in (".usd", ".usda", ".usdc", ".urdf"):
                raise ManifestError(f"unsupported robot asset format: {asset_uri}")
    missing = sorted({
        robot["class"] for robot in robots if not robot.get("asset_uri")
    })
    if manifest.get("missing_robot_assets") != missing:
        raise ManifestError("missing_robot_assets does not match robot asset assignments")
    expected_status = "READY_FOR_ASSET_IMPORT" if not missing else "BLOCKED_PENDING_ROBOT_ASSETS"
    if manifest.get("simulation", {}).get("status") != expected_status:
        raise ManifestError("simulation status conflicts with asset assignments")
    safety = manifest.get("safety", {})
    if safety.get("hardware_actuation_enabled") is not False:
        raise ManifestError("Isaac export must never enable physical hardware actuation")
    if safety.get("procurement_authorized") is not False:
        raise ManifestError("simulation export must never authorize procurement")


def write_manifest(
    output: Path,
    asset_map: Mapping[str, str] | None = None,
    ros_distro: str = "jazzy",
    world_usd: str | None = None,
) -> dict[str, Any]:
    manifest = build_manifest(asset_map, ros_distro, world_usd)
    validate_manifest(manifest)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return manifest
