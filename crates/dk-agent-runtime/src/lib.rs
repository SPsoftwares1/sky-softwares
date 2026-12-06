//! Necropolis: a governed, deterministic agent execution runtime.
//!
//! Model providers implement [Planner]. External capabilities implement
//! [Tool]. Necropolis owns policy enforcement, bounded execution, approval
//! gates, and an append-only hash-chained journal. It never grants a planner
//! direct access to the host operating system.

pub mod ollama;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

const MAX_JOURNAL_LINE_BYTES: u64 = 1_048_576;
const MAX_JOURNAL_BYTES: u64 = 67_108_864;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mission {
    pub id: String,
    pub objective: String,
}

impl Mission {
    pub fn validate(&self) -> Result<(), RuntimeError> {
        if self.id.is_empty() || self.id.len() > 128 || !self.id.is_ascii() {
            return Err(RuntimeError::InvalidMission("id must be 1..=128 ASCII bytes".into()));
        }
        if self.objective.trim().is_empty() || self.objective.len() > 16_384 {
            return Err(RuntimeError::InvalidMission(
                "objective must contain 1..=16384 bytes".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Decision {
    CallTool { tool: String, input: Value },
    Complete { summary: String },
}

pub trait Planner {
    fn decide(&mut self, mission: &Mission, history: &[EventRecord])
        -> Result<Decision, String>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolFailure {
    pub code: String,
    pub message: String,
}

pub trait Tool: Send + Sync {
    fn execute(&self, input: Value) -> Result<Value, ToolFailure>;
}

#[derive(Default)]
pub struct ToolRegistry {
    tools: BTreeMap<String, Arc<dyn Tool>>,
}

impl ToolRegistry {
    pub fn register<T: Tool + 'static>(
        &mut self,
        name: impl Into<String>,
        tool: T,
    ) -> Result<(), RuntimeError> {
        let name = name.into();
        if !valid_tool_name(&name) {
            return Err(RuntimeError::InvalidToolName(name));
        }
        if self.tools.contains_key(&name) {
            return Err(RuntimeError::DuplicateTool(name));
        }
        self.tools.insert(name, Arc::new(tool));
        Ok(())
    }

    fn get(&self, name: &str) -> Option<&Arc<dyn Tool>> {
        self.tools.get(name)
    }
}

fn valid_tool_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
}

#[derive(Debug, Clone)]
pub struct Policy {
    pub allowed_tools: BTreeSet<String>,
    pub approval_required_tools: BTreeSet<String>,
    pub max_steps: usize,
    pub max_tool_input_bytes: usize,
    pub max_tool_output_bytes: usize,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            allowed_tools: BTreeSet::new(),
            approval_required_tools: BTreeSet::new(),
            max_steps: 12,
            max_tool_input_bytes: 65_536,
            max_tool_output_bytes: 262_144,
        }
    }
}

impl Policy {
    pub fn validate(&self) -> Result<(), RuntimeError> {
        if self.max_steps == 0 || self.max_steps > 256 {
            return Err(RuntimeError::InvalidPolicy("max_steps must be 1..=256".into()));
        }
        if self.max_tool_input_bytes == 0 || self.max_tool_output_bytes == 0 {
            return Err(RuntimeError::InvalidPolicy("tool byte limits must be nonzero".into()));
        }
        for name in self.allowed_tools.iter().chain(self.approval_required_tools.iter()) {
            if !valid_tool_name(name) {
                return Err(RuntimeError::InvalidPolicy(format!("invalid tool name: {name}")));
            }
        }
        if !self.approval_required_tools.is_subset(&self.allowed_tools) {
            return Err(RuntimeError::InvalidPolicy(
                "approval-required tools must also be explicitly allowed".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    MissionStarted { mission_id: String },
    DecisionIssued { mission_id: String, decision: Decision },
    ApprovalRequired { mission_id: String, tool: String },
    ToolStarted { mission_id: String, tool: String, input_sha256: String },
    ToolSucceeded { mission_id: String, tool: String, output: Value },
    ToolFailed { mission_id: String, tool: String, failure: ToolFailure },
    MissionCompleted { mission_id: String, summary: String },
    MissionPaused { mission_id: String, reason: String },
    MissionFailed { mission_id: String, reason: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventRecord {
    pub sequence: u64,
    pub previous_hash: String,
    pub event: Event,
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOutcome {
    Completed { steps: usize, summary: String },
    ApprovalRequired { tool: String, steps: usize },
    Paused { reason: String, steps: usize },
}

#[derive(Debug)]
pub enum RuntimeError {
    InvalidMission(String),
    InvalidPolicy(String),
    InvalidToolName(String),
    DuplicateTool(String),
    Journal(String),
    Planner(String),
    Serialization(String),
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidMission(s) => write!(f, "invalid mission: {s}"),
            Self::InvalidPolicy(s) => write!(f, "invalid policy: {s}"),
            Self::InvalidToolName(s) => write!(f, "invalid tool name: {s}"),
            Self::DuplicateTool(s) => write!(f, "duplicate tool: {s}"),
            Self::Journal(s) => write!(f, "journal error: {s}"),
            Self::Planner(s) => write!(f, "planner error: {s}"),
            Self::Serialization(s) => write!(f, "serialization error: {s}"),
        }
    }
}

impl std::error::Error for RuntimeError {}

#[derive(Default)]
pub struct Journal {
    path: Option<PathBuf>,
    records: Vec<EventRecord>,
}

impl Journal {
    pub fn memory() -> Self {
        Self::default()
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self, RuntimeError> {
        let path = path.as_ref().to_path_buf();
        let file = match File::open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self { path: Some(path), records: Vec::new() });
            }
            Err(error) => return Err(RuntimeError::Journal(error.to_string())),
        };
        let size = file.metadata().map_err(|e| RuntimeError::Journal(e.to_string()))?.len();
        if size > MAX_JOURNAL_BYTES {
            return Err(RuntimeError::Journal(format!("journal exceeds {MAX_JOURNAL_BYTES} bytes")));
        }
        let mut records = Vec::new();
        for (index, line) in BufReader::new(file).lines().enumerate() {
            let line = line.map_err(|e| RuntimeError::Journal(e.to_string()))?;
            if line.len() as u64 > MAX_JOURNAL_LINE_BYTES {
                return Err(RuntimeError::Journal(format!("line {} exceeds size limit", index + 1)));
            }
            let record: EventRecord = serde_json::from_str(&line)
                .map_err(|e| RuntimeError::Journal(format!("line {}: {e}", index + 1)))?;
            verify_record(&record, records.last())?;
            records.push(record);
        }
        Ok(Self { path: Some(path), records })
    }

    pub fn records(&self) -> &[EventRecord] {
        &self.records
    }

    pub fn append(&mut self, event: Event) -> Result<(), RuntimeError> {
        let sequence = self.records.len() as u64 + 1;
        let previous_hash = self.records.last().map(|r| r.hash.clone()).unwrap_or_default();
        let hash = record_hash(sequence, &previous_hash, &event)?;
        let record = EventRecord { sequence, previous_hash, event, hash };
        let mut line = serde_json::to_vec(&record)
            .map_err(|e| RuntimeError::Serialization(e.to_string()))?;
        line.push(b'\n');
        if let Some(path) = &self.path {
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                fs::create_dir_all(parent).map_err(|e| RuntimeError::Journal(e.to_string()))?;
            }
            let mut file = OpenOptions::new().create(true).append(true).open(path)
                .map_err(|e| RuntimeError::Journal(e.to_string()))?;
            file.write_all(&line).and_then(|_| file.sync_data())
                .map_err(|e| RuntimeError::Journal(e.to_string()))?;
        }
        self.records.push(record);
        Ok(())
    }
}

fn verify_record(record: &EventRecord, previous: Option<&EventRecord>) -> Result<(), RuntimeError> {
    let expected_sequence = previous.map(|r| r.sequence + 1).unwrap_or(1);
    let expected_previous = previous.map(|r| r.hash.as_str()).unwrap_or("");
    if record.sequence != expected_sequence || record.previous_hash != expected_previous {
        return Err(RuntimeError::Journal(format!("broken chain at sequence {}", record.sequence)));
    }
    let expected_hash = record_hash(record.sequence, &record.previous_hash, &record.event)?;
    if record.hash != expected_hash {
        return Err(RuntimeError::Journal(format!("hash mismatch at sequence {}", record.sequence)));
    }
    Ok(())
}

fn record_hash(sequence: u64, previous_hash: &str, event: &Event) -> Result<String, RuntimeError> {
    let payload = serde_json::to_vec(&(sequence, previous_hash, event))
        .map_err(|e| RuntimeError::Serialization(e.to_string()))?;
    Ok(hex_digest(&payload))
}

fn hex_digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

pub struct Runtime<'a> {
    pub policy: Policy,
    pub tools: &'a ToolRegistry,
    pub journal: &'a mut Journal,
}

impl Runtime<'_> {
    pub fn run<P: Planner>(
        &mut self,
        mission: &Mission,
        planner: &mut P,
        approved_tools: &BTreeSet<String>,
    ) -> Result<RunOutcome, RuntimeError> {
        mission.validate()?;
        self.policy.validate()?;
        self.journal.append(Event::MissionStarted { mission_id: mission.id.clone() })?;

        for step in 0..self.policy.max_steps {
            let decision = match planner.decide(mission, self.journal.records()) {
                Ok(decision) => decision,
                Err(error) => {
                    self.journal.append(Event::MissionFailed {
                        mission_id: mission.id.clone(), reason: error.clone(),
                    })?;
                    return Err(RuntimeError::Planner(error));
                }
            };
            self.journal.append(Event::DecisionIssued {
                mission_id: mission.id.clone(), decision: decision.clone(),
            })?;

            match decision {
                Decision::Complete { summary } => {
                    if summary.trim().is_empty() || summary.len() > 16_384 {
                        let reason = "completion summary must contain 1..=16384 bytes".to_string();
                        self.journal.append(Event::MissionFailed {
                            mission_id: mission.id.clone(), reason: reason.clone(),
                        })?;
                        return Err(RuntimeError::Planner(reason));
                    }
                    self.journal.append(Event::MissionCompleted {
                        mission_id: mission.id.clone(), summary: summary.clone(),
                    })?;
                    return Ok(RunOutcome::Completed { steps: step + 1, summary });
                }
                Decision::CallTool { tool, input } => {
                    if !self.policy.allowed_tools.contains(&tool) {
                        let reason = format!("tool is not allowed by policy: {tool}");
                        self.journal.append(Event::MissionFailed {
                            mission_id: mission.id.clone(), reason: reason.clone(),
                        })?;
                        return Err(RuntimeError::InvalidPolicy(reason));
                    }
                    let implementation = self.tools.get(&tool)
                        .ok_or_else(|| RuntimeError::InvalidPolicy(format!("tool is not registered: {tool}")))?;
                    let input_bytes = serde_json::to_vec(&input)
                        .map_err(|e| RuntimeError::Serialization(e.to_string()))?;
                    if input_bytes.len() > self.policy.max_tool_input_bytes {
                        let reason = format!("tool input exceeds {} bytes", self.policy.max_tool_input_bytes);
                        self.journal.append(Event::MissionPaused {
                            mission_id: mission.id.clone(), reason: reason.clone(),
                        })?;
                        return Ok(RunOutcome::Paused { reason, steps: step + 1 });
                    }
                    if self.policy.approval_required_tools.contains(&tool)
                        && !approved_tools.contains(&tool)
                    {
                        self.journal.append(Event::ApprovalRequired {
                            mission_id: mission.id.clone(), tool: tool.clone(),
                        })?;
                        return Ok(RunOutcome::ApprovalRequired { tool, steps: step + 1 });
                    }
                    let input_sha256 = hex_digest(&input_bytes);
                    self.journal.append(Event::ToolStarted {
                        mission_id: mission.id.clone(), tool: tool.clone(), input_sha256,
                    })?;
                    match implementation.execute(input) {
                        Ok(output) => {
                            let output_bytes = serde_json::to_vec(&output)
                                .map_err(|e| RuntimeError::Serialization(e.to_string()))?;
                            if output_bytes.len() > self.policy.max_tool_output_bytes {
                                let reason = format!("tool output exceeds {} bytes", self.policy.max_tool_output_bytes);
                                self.journal.append(Event::MissionPaused {
                                    mission_id: mission.id.clone(), reason: reason.clone(),
                                })?;
                                return Ok(RunOutcome::Paused { reason, steps: step + 1 });
                            }
                            self.journal.append(Event::ToolSucceeded {
                                mission_id: mission.id.clone(), tool, output,
                            })?;
                        }
                        Err(failure) => {
                            self.journal.append(Event::ToolFailed {
                                mission_id: mission.id.clone(), tool, failure,
                            })?;
                        }
                    }
                }
            }
        }
        let reason = format!("step budget exhausted ({})", self.policy.max_steps);
        self.journal.append(Event::MissionPaused {
            mission_id: mission.id.clone(), reason: reason.clone(),
        })?;
        Ok(RunOutcome::Paused { reason, steps: self.policy.max_steps })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::VecDeque, sync::{Arc, atomic::{AtomicUsize, Ordering}}};

    struct ScriptedPlanner(VecDeque<Decision>);
    impl Planner for ScriptedPlanner {
        fn decide(&mut self, _: &Mission, _: &[EventRecord]) -> Result<Decision, String> {
            self.0.pop_front().ok_or_else(|| "planner script exhausted".into())
        }
    }

    struct EchoTool(Arc<AtomicUsize>);
    impl Tool for EchoTool {
        fn execute(&self, input: Value) -> Result<Value, ToolFailure> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(input)
        }
    }

    fn mission() -> Mission {
        Mission { id: "mission-001".into(), objective: "verify a bounded tool call".into() }
    }

    fn setup(approval: bool) -> (ToolRegistry, Policy, Arc<AtomicUsize>) {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut tools = ToolRegistry::default();
        tools.register("echo", EchoTool(calls.clone())).unwrap();
        let mut policy = Policy::default();
        policy.allowed_tools.insert("echo".into());
        if approval { policy.approval_required_tools.insert("echo".into()); }
        (tools, policy, calls)
    }

    #[test]
    fn executes_allowed_tool_and_completes() {
        let (tools, policy, calls) = setup(false);
        let mut journal = Journal::memory();
        let mut runtime = Runtime { policy, tools: &tools, journal: &mut journal };
        let mut planner = ScriptedPlanner(VecDeque::from([
            Decision::CallTool { tool: "echo".into(), input: serde_json::json!({"x": 7}) },
            Decision::Complete { summary: "verified".into() },
        ]));
        let outcome = runtime.run(&mission(), &mut planner, &BTreeSet::new()).unwrap();
        assert_eq!(outcome, RunOutcome::Completed { steps: 2, summary: "verified".into() });
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(journal.records().len(), 6);
    }

    #[test]
    fn approval_gate_never_executes_before_approval() {
        let (tools, policy, calls) = setup(true);
        let mut journal = Journal::memory();
        let mut runtime = Runtime { policy, tools: &tools, journal: &mut journal };
        let mut planner = ScriptedPlanner(VecDeque::from([
            Decision::CallTool { tool: "echo".into(), input: serde_json::json!({"x": 1}) },
        ]));
        let outcome = runtime.run(&mission(), &mut planner, &BTreeSet::new()).unwrap();
        assert_eq!(outcome, RunOutcome::ApprovalRequired { tool: "echo".into(), steps: 1 });
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn policy_denies_unlisted_tool() {
        let (tools, mut policy, calls) = setup(false);
        policy.allowed_tools.clear();
        let mut journal = Journal::memory();
        let mut runtime = Runtime { policy, tools: &tools, journal: &mut journal };
        let mut planner = ScriptedPlanner(VecDeque::from([
            Decision::CallTool { tool: "echo".into(), input: Value::Null },
        ]));
        assert!(runtime.run(&mission(), &mut planner, &BTreeSet::new()).is_err());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn tool_input_limit_stops_execution() {
        let (tools, mut policy, calls) = setup(false);
        policy.max_tool_input_bytes = 2;
        let mut journal = Journal::memory();
        let mut runtime = Runtime { policy, tools: &tools, journal: &mut journal };
        let mut planner = ScriptedPlanner(VecDeque::from([
            Decision::CallTool { tool: "echo".into(), input: serde_json::json!({"large": true}) },
        ]));
        assert!(matches!(
            runtime.run(&mission(), &mut planner, &BTreeSet::new()).unwrap(),
            RunOutcome::Paused { .. }
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn journal_round_trips_and_detects_tampering() {
        let path = std::env::temp_dir().join(format!("dk-agent-journal-{}.jsonl", std::process::id()));
        let _ = fs::remove_file(&path);
        let mut journal = Journal::open(&path).unwrap();
        journal.append(Event::MissionStarted { mission_id: "m1".into() }).unwrap();
        journal.append(Event::MissionPaused { mission_id: "m1".into(), reason: "test".into() }).unwrap();
        drop(journal);
        let reopened = Journal::open(&path).unwrap();
        assert_eq!(reopened.records().len(), 2);
        let mut content = fs::read_to_string(&path).unwrap();
        content = content.replace("test", "evil");
        fs::write(&path, content).unwrap();
        assert!(Journal::open(&path).is_err());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn invalid_policy_rejects_approval_without_allowlist() {
        let mut policy = Policy::default();
        policy.approval_required_tools.insert("dangerous".into());
        assert!(policy.validate().is_err());
    }
}
