"""Role families mapped to executable capability identifiers."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Role:
    id: str
    name: str
    capabilities: tuple[str, ...]


ROLES = (
    Role("fdse", "Forward Deployed Software Engineering",
         ("workflow_discovery", "requirements", "schema_design", "integration", "api_design", "deployment")),
    Role("fdai", "Forward Deployed AI Engineering",
         ("llm_orchestration", "tool_design", "retrieval", "guardrails", "evaluation", "observability")),
    Role("deployment", "Deployment Strategy",
         ("problem_framing", "stakeholder_mapping", "process_analysis", "value_measurement", "adoption")),
    Role("infra", "Infrastructure Engineering",
         ("linux", "networking", "containers", "provisioning", "service_health", "release_engineering")),
    Role("reliability", "Reliability Engineering",
         ("slo_design", "monitoring", "incident_analysis", "recovery")),
    Role("data", "Data Engineering",
         ("schema_design", "ingestion", "normalization", "lineage", "data_quality", "sql")),
    Role("query", "Query and Backend Systems",
         ("algorithms", "indexing", "query_planning", "performance", "concurrency")),
    Role("autonomy", "Autonomous Systems Engineering",
         ("simulation", "state_estimation", "planning", "control", "safety_cases", "telemetry")),
    Role("security", "Security Engineering",
         ("threat_modeling", "identity", "least_privilege", "secure_configuration", "audit_logging")),
    Role("applied_ai", "Applied AI and Decision Support",
         ("domain_modeling", "sensor_fusion", "human_review", "model_evaluation", "decision_support")),
)

ROLE_BY_ID = {role.id: role for role in ROLES}
