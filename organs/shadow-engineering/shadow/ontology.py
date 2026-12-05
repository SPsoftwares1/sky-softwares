"""Validated prerequisite graph shared by the mission planner."""

from collections import deque

DEPENDENCIES: dict[str, tuple[str, ...]] = {
    "problem_framing": (),
    "workflow_discovery": ("problem_framing",),
    "stakeholder_mapping": ("problem_framing",),
    "requirements": ("workflow_discovery",),
    "schema_design": ("requirements",),
    "sql": ("schema_design",),
    "ingestion": ("schema_design",),
    "normalization": ("ingestion",),
    "lineage": ("normalization",),
    "data_quality": ("lineage",),
    "integration": ("requirements", "schema_design"),
    "api_design": ("requirements",),
    "deployment": ("integration",),
    "linux": (),
    "networking": ("linux",),
    "containers": ("linux",),
    "provisioning": ("containers", "networking"),
    "service_health": ("provisioning",),
    "release_engineering": ("service_health",),
    "slo_design": ("service_health",),
    "monitoring": ("slo_design",),
    "incident_analysis": ("monitoring",),
    "recovery": ("incident_analysis",),
    "llm_orchestration": ("api_design",),
    "tool_design": ("llm_orchestration",),
    "retrieval": ("schema_design", "llm_orchestration"),
    "guardrails": ("tool_design",),
    "evaluation": ("guardrails",),
    "observability": ("monitoring", "evaluation"),
    "threat_modeling": ("requirements",),
    "identity": ("threat_modeling",),
    "least_privilege": ("identity",),
    "secure_configuration": ("least_privilege",),
    "audit_logging": ("secure_configuration",),
    "algorithms": (),
    "indexing": ("algorithms",),
    "query_planning": ("indexing", "schema_design"),
    "performance": ("query_planning",),
    "concurrency": ("algorithms",),
    "simulation": ("requirements",),
    "state_estimation": ("simulation",),
    "planning": ("state_estimation",),
    "control": ("planning",),
    "safety_cases": ("control", "threat_modeling"),
    "telemetry": ("service_health",),
    "human_review": ("requirements", "guardrails"),
    "model_evaluation": ("evaluation",),
    "sensor_fusion": ("data_quality", "state_estimation"),
    "decision_support": ("human_review", "model_evaluation"),
    "process_analysis": ("workflow_discovery",),
    "value_measurement": ("process_analysis",),
    "adoption": ("value_measurement",),
    "domain_modeling": ("requirements",),
}


def validate_graph(graph: dict[str, tuple[str, ...]] = DEPENDENCIES) -> bool:
    visiting: set[str] = set()
    visited: set[str] = set()

    def visit(node: str) -> None:
        if node in visiting:
            raise ValueError(f"dependency cycle at {node}")
        if node in visited:
            return
        if node not in graph:
            raise ValueError(f"unknown capability: {node}")
        visiting.add(node)
        for dependency in graph[node]:
            if dependency not in graph:
                raise ValueError(f"unknown dependency {dependency!r} referenced by {node!r}")
            visit(dependency)
        visiting.remove(node)
        visited.add(node)

    for capability in graph:
        visit(capability)
    return True


def dependency_path(target: str, graph: dict[str, tuple[str, ...]] = DEPENDENCIES) -> list[str]:
    if target not in graph:
        raise KeyError(f"unknown capability: {target}")
    ordered: list[str] = []
    seen: set[str] = set()

    def visit(node: str) -> None:
        if node in seen:
            return
        for dependency in graph[node]:
            visit(dependency)
        seen.add(node)
        ordered.append(node)

    visit(target)
    return ordered


def build_path(targets: tuple[str, ...] | list[str]) -> list[str]:
    ordered: list[str] = []
    seen: set[str] = set()
    for target in targets:
        for capability in dependency_path(target):
            if capability not in seen:
                seen.add(capability)
                ordered.append(capability)
    return ordered
