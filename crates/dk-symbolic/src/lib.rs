//! Bounded propositional Horn-clause inference for Death Knight.
//!
//! Rust owns symbols, rule semantics, fixed-point evaluation, limits, and
//! proof construction. The optional Zig backend accelerates agenda propagation
//! over a compressed-sparse-row (CSR) fact-to-rule index.

use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    EmptyRuleBody,
    DuplicateRuleName(String),
    ZeroRoundLimit,
    ZeroFactLimit,
    FactLimitExceeded { limit: usize },
    RoundLimitExceeded { limit: usize },
    ZigKernelFailure { status: i32 },
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRuleBody => write!(f, "rule body must contain at least one atom"),
            Self::DuplicateRuleName(name) => write!(f, "duplicate rule name: {name}"),
            Self::ZeroRoundLimit => write!(f, "max_rounds must be greater than zero"),
            Self::ZeroFactLimit => write!(f, "max_facts must be greater than zero"),
            Self::FactLimitExceeded { limit } => write!(f, "inference exceeded fact limit {limit}"),
            Self::RoundLimitExceeded { limit } => {
                write!(f, "inference did not converge within {limit} rounds")
            }
            Self::ZigKernelFailure { status } => {
                write!(f, "Zig propagation kernel returned status {status}")
            }
        }
    }
}

impl std::error::Error for EngineError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub max_rounds: usize,
    pub max_facts: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_rounds: 256,
            max_facts: 65_536,
        }
    }
}

#[derive(Debug, Clone)]
struct Rule {
    name: String,
    body: Vec<usize>,
    head: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofStep {
    pub rule: String,
    pub premises: Vec<String>,
    pub conclusion: String,
    pub round: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InferenceResult {
    /// All known facts, in stable atom-interning order.
    pub facts: Vec<String>,
    /// One first-derivation explanation for each newly derived fact.
    pub proof: Vec<ProofStep>,
    /// Number of inference rounds executed.
    pub rounds: usize,
}

#[derive(Debug, Default, Clone)]
pub struct KnowledgeBase {
    atoms: Vec<String>,
    atom_ids: HashMap<String, usize>,
    initial_facts: HashSet<usize>,
    rules: Vec<Rule>,
    rule_names: HashSet<String>,
}

impl KnowledgeBase {
    pub fn new() -> Self {
        Self::default()
    }

    fn intern(&mut self, name: &str) -> usize {
        if let Some(&id) = self.atom_ids.get(name) {
            return id;
        }
        let id = self.atoms.len();
        let owned = name.to_owned();
        self.atoms.push(owned.clone());
        self.atom_ids.insert(owned, id);
        id
    }

    /// Add a ground fact to the initial knowledge base.
    pub fn add_fact(&mut self, atom: &str) {
        let id = self.intern(atom);
        self.initial_facts.insert(id);
    }

    /// Add a propositional Horn rule: body[0] AND ... AND body[n] => head.
    ///
    /// Repeated premises are canonicalized because A AND A is equivalent to A.
    /// Atom names are opaque identifiers; this engine does not parse natural
    /// language or assign application semantics to names.
    pub fn add_rule(
        &mut self,
        name: &str,
        body: &[&str],
        head: &str,
    ) -> Result<(), EngineError> {
        if body.is_empty() {
            return Err(EngineError::EmptyRuleBody);
        }
        if self.rule_names.contains(name) {
            return Err(EngineError::DuplicateRuleName(name.to_owned()));
        }

        let mut seen = HashSet::with_capacity(body.len());
        let mut body_ids = Vec::with_capacity(body.len());
        for atom in body {
            let id = self.intern(atom);
            if seen.insert(id) {
                body_ids.push(id);
            }
        }
        let head_id = self.intern(head);
        self.rule_names.insert(name.to_owned());
        self.rules.push(Rule {
            name: name.to_owned(),
            body: body_ids,
            head: head_id,
        });
        Ok(())
    }

    /// Compute the least fixed point using semi-naive agenda propagation.
    ///
    /// Each newly known fact visits only rules that depend on that fact.
    /// Rule counters ensure each premise edge is processed once. The runtime
    /// is O(atoms + rules + premise edges + derived facts), excluding string
    /// interning and proof serialization.
    pub fn infer(&self, limits: Limits) -> Result<InferenceResult, EngineError> {
        self.infer_internal(limits, true)
    }

    /// Evaluate the same rules without constructing a proof trace.
    ///
    /// Use this path for high-throughput policy checks when the caller needs
    /// the derived facts but will not persist an explanation. The rule
    /// semantics and resource limits are identical to `infer`.
    pub fn infer_fast(&self, limits: Limits) -> Result<InferenceResult, EngineError> {
        self.infer_internal(limits, false)
    }

    fn infer_internal(
        &self,
        limits: Limits,
        include_proof: bool,
    ) -> Result<InferenceResult, EngineError> {
        if limits.max_rounds == 0 {
            return Err(EngineError::ZeroRoundLimit);
        }
        if limits.max_facts == 0 {
            return Err(EngineError::ZeroFactLimit);
        }
        if self.initial_facts.len() > limits.max_facts {
            return Err(EngineError::FactLimitExceeded {
                limit: limits.max_facts,
            });
        }

        let atom_count = self.atoms.len();
        let rule_count = self.rules.len();
        let mut known = vec![false; atom_count];
        let mut frontier = Vec::with_capacity(self.initial_facts.len());
        for (atom_id, is_known) in known.iter_mut().enumerate() {
            if self.initial_facts.contains(&atom_id) {
                *is_known = true;
                frontier.push(atom_id);
            }
        }

        let (watcher_offsets, watcher_rules) = self.build_watchers(atom_count);
        let mut remaining: Vec<usize> = self.rules.iter().map(|rule| rule.body.len()).collect();
        let mut proof = Vec::new();
        let mut fact_count = frontier.len();
        let mut rounds = 0;

        while !frontier.is_empty() && rule_count != 0 {
            let ready = activate_rules(
                &mut remaining,
                &watcher_offsets,
                atom_count,
                &watcher_rules,
                &frontier,
                rule_count,
            )?;

            let mut pending = Vec::new();
            let mut pending_heads = vec![false; atom_count];
            for rule_index in ready {
                let rule = &self.rules[rule_index];
                if !known[rule.head] && !pending_heads[rule.head] {
                    pending_heads[rule.head] = true;
                    pending.push((rule.head, rule_index));
                }
            }

            if pending.is_empty() {
                break;
            }
            if rounds == limits.max_rounds {
                return Err(EngineError::RoundLimitExceeded {
                    limit: limits.max_rounds,
                });
            }
            if pending.len() > limits.max_facts.saturating_sub(fact_count) {
                return Err(EngineError::FactLimitExceeded {
                    limit: limits.max_facts,
                });
            }

            rounds += 1;
            frontier.clear();
            for (head, rule_index) in pending {
                let rule = &self.rules[rule_index];
                if include_proof {
                    let premises = rule
                        .body
                        .iter()
                        .map(|&id| self.atoms[id].clone())
                        .collect();
                    proof.push(ProofStep {
                        rule: rule.name.clone(),
                        premises,
                        conclusion: self.atoms[head].clone(),
                        round: rounds,
                    });
                }
                known[head] = true;
                frontier.push(head);
                fact_count += 1;
            }
        }

        let facts = self
            .atoms
            .iter()
            .enumerate()
            .filter(|(id, _)| known[*id])
            .map(|(_, name)| name.clone())
            .collect();

        Ok(InferenceResult {
            facts,
            proof,
            rounds,
        })
    }

    fn build_watchers(&self, atom_count: usize) -> (Vec<usize>, Vec<usize>) {
        let mut offsets = vec![0_usize; atom_count + 1];
        for rule in &self.rules {
            for &atom_id in &rule.body {
                offsets[atom_id + 1] += 1;
            }
        }
        let mut prefix = 0_usize;
        for offset in offsets.iter_mut().skip(1) {
            prefix += *offset;
            *offset = prefix;
        }

        let edge_count = offsets[atom_count];
        let mut watcher_rules = vec![0_usize; edge_count];
        let mut cursors = offsets[..atom_count].to_vec();
        for (rule_index, rule) in self.rules.iter().enumerate() {
            for &atom_id in &rule.body {
                let position = cursors[atom_id];
                watcher_rules[position] = rule_index;
                cursors[atom_id] += 1;
            }
        }
        (offsets, watcher_rules)
    }
}

fn activate_rules(
    remaining: &mut [usize],
    watcher_offsets: &[usize],
    atom_count: usize,
    watcher_rules: &[usize],
    frontier: &[usize],
    rule_count: usize,
) -> Result<Vec<usize>, EngineError> {
    #[cfg(feature = "zig-ffi")]
    {
        use std::ptr;

        #[link(name = "dk_zig_engine", kind = "static")]
        unsafe extern "C" {
            fn dk_activate_rules(
                remaining: *mut usize,
                rule_count: usize,
                watcher_offsets: *const usize,
                atom_count: usize,
                watcher_rules: *const usize,
                edge_count: usize,
                fact_ids: *const usize,
                fact_count: usize,
                ready_rules: *mut usize,
                ready_capacity: usize,
                ready_count: *mut usize,
            ) -> i32;
        }

        let mut ready = vec![0_usize; rule_count];
        let mut ready_count = 0_usize;
        // SAFETY: all slices are Rust-owned and remain alive for the call.
        // CSR offsets and IDs are constructed from validated internal rules.
        let status = unsafe {
            dk_activate_rules(
                remaining.as_mut_ptr(),
                rule_count,
                watcher_offsets.as_ptr(),
                atom_count,
                if watcher_rules.is_empty() {
                    ptr::null()
                } else {
                    watcher_rules.as_ptr()
                },
                watcher_rules.len(),
                if frontier.is_empty() {
                    ptr::null()
                } else {
                    frontier.as_ptr()
                },
                frontier.len(),
                if ready.is_empty() {
                    ptr::null_mut()
                } else {
                    ready.as_mut_ptr()
                },
                ready.len(),
                &mut ready_count,
            )
        };
        if status != 0 {
            return Err(EngineError::ZigKernelFailure { status });
        }
        ready.truncate(ready_count);
        Ok(ready)
    }

    #[cfg(not(feature = "zig-ffi"))]
    {
        let mut ready = Vec::new();
        for &fact_id in frontier {
            if fact_id >= atom_count {
                continue;
            }
            for &rule_id in watcher_rules
                .iter()
                .take(watcher_offsets[fact_id + 1])
                .skip(watcher_offsets[fact_id])
            {
                if remaining[rule_id] == 0 {
                    continue;
                }
                remaining[rule_id] -= 1;
                if remaining[rule_id] == 0 {
                    ready.push(rule_id);
                }
            }
        }
        let _ = rule_count;
        Ok(ready)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_transitive_facts_to_a_fixed_point() {
        let mut kb = KnowledgeBase::new();
        kb.add_fact("task_received");
        kb.add_fact("repository_inspected");
        kb.add_fact("worker_authorized");
        kb.add_rule(
            "validate_task",
            &["task_received", "repository_inspected"],
            "task_valid",
        )
        .unwrap();
        kb.add_rule(
            "authorize_execution",
            &["task_valid", "worker_authorized"],
            "execution_permitted",
        )
        .unwrap();

        let result = kb.infer(Limits::default()).unwrap();
        assert!(result.facts.iter().any(|fact| fact == "task_valid"));
        assert!(result.facts.iter().any(|fact| fact == "execution_permitted"));
        assert_eq!(result.proof.len(), 2);
        assert_eq!(result.proof[0].round, 1);
        assert_eq!(result.proof[1].round, 2);
    }

    #[test]
    fn fast_inference_matches_full_inference_without_proof_allocations() {
        let mut kb = KnowledgeBase::new();
        kb.add_fact("source");
        kb.add_rule("derive_middle", &["source"], "middle").unwrap();
        kb.add_rule("derive_target", &["middle"], "target").unwrap();

        let full = kb.infer(Limits::default()).unwrap();
        let fast = kb.infer_fast(Limits::default()).unwrap();
        assert_eq!(fast.facts, full.facts);
        assert!(fast.proof.is_empty());
        assert_eq!(fast.rounds, full.rounds);
    }

    #[test]
    fn cycles_terminate_at_the_least_fixed_point() {
        let mut kb = KnowledgeBase::new();
        kb.add_fact("a");
        kb.add_rule("a_to_b", &["a"], "b").unwrap();
        kb.add_rule("b_to_a", &["b"], "a").unwrap();

        let result = kb.infer(Limits::default()).unwrap();
        assert_eq!(result.facts, vec!["a", "b"]);
        assert_eq!(result.proof.len(), 1);
    }

    #[test]
    fn repeated_premises_are_canonicalized() {
        let mut kb = KnowledgeBase::new();
        kb.add_fact("a");
        kb.add_rule("duplicate_premise", &["a", "a"], "b").unwrap();
        let result = kb.infer(Limits::default()).unwrap();
        assert_eq!(result.facts, vec!["a", "b"]);
        assert_eq!(result.proof[0].premises, vec!["a"]);
    }

    #[test]
    fn duplicate_initial_facts_are_idempotent() {
        let mut kb = KnowledgeBase::new();
        kb.add_fact("ready");
        kb.add_fact("ready");
        let result = kb.infer(Limits::default()).unwrap();
        assert_eq!(result.facts, vec!["ready"]);
    }

    #[test]
    fn empty_rule_bodies_are_rejected() {
        let mut kb = KnowledgeBase::new();
        assert_eq!(
            kb.add_rule("unconditional", &[], "unsafe"),
            Err(EngineError::EmptyRuleBody)
        );
    }

    #[test]
    fn duplicate_rule_names_are_rejected() {
        let mut kb = KnowledgeBase::new();
        kb.add_rule("same", &["a"], "b").unwrap();
        assert_eq!(
            kb.add_rule("same", &["c"], "d"),
            Err(EngineError::DuplicateRuleName("same".to_owned()))
        );
    }

    #[test]
    fn fact_limit_is_enforced() {
        let mut kb = KnowledgeBase::new();
        kb.add_fact("a");
        kb.add_rule("derive_b", &["a"], "b").unwrap();
        assert_eq!(
            kb.infer(Limits {
                max_rounds: 4,
                max_facts: 1,
            }),
            Err(EngineError::FactLimitExceeded { limit: 1 })
        );
    }

    #[test]
    fn round_limit_is_enforced() {
        let mut kb = KnowledgeBase::new();
        kb.add_fact("a");
        kb.add_rule("a_to_b", &["a"], "b").unwrap();
        kb.add_rule("b_to_c", &["b"], "c").unwrap();
        assert_eq!(
            kb.infer(Limits {
                max_rounds: 1,
                max_facts: 8,
            }),
            Err(EngineError::RoundLimitExceeded { limit: 1 })
        );
    }

    #[test]
    fn zero_limits_are_rejected() {
        let kb = KnowledgeBase::new();
        assert_eq!(
            kb.infer(Limits {
                max_rounds: 0,
                max_facts: 1,
            }),
            Err(EngineError::ZeroRoundLimit)
        );
        assert_eq!(
            kb.infer(Limits {
                max_rounds: 1,
                max_facts: 0,
            }),
            Err(EngineError::ZeroFactLimit)
        );
    }

    #[test]
    fn deep_chain_uses_bounded_agenda_rounds() {
        let mut kb = KnowledgeBase::new();
        kb.add_fact("chain_0");
        for index in 0..128 {
            kb.add_rule(
                &format!("chain_rule_{index}"),
                &[&format!("chain_{index}")],
                &format!("chain_{}", index + 1),
            )
            .unwrap();
        }
        let result = kb
            .infer(Limits {
                max_rounds: 128,
                max_facts: 129,
            })
            .unwrap();
        assert_eq!(result.facts.len(), 129);
        assert_eq!(result.proof.len(), 128);
        assert_eq!(result.rounds, 128);
    }

    #[cfg(feature = "zig-ffi")]
    #[test]
    fn zig_agenda_kernel_matches_rust_inference() {
        let mut kb = KnowledgeBase::new();
        for index in 0..512 {
            kb.add_fact(&format!("fact_{index}"));
        }
        for index in 0..511 {
            kb.add_rule(
                &format!("rule_{index}"),
                &[&format!("fact_{index}"), &format!("fact_{}", index + 1)],
                &format!("derived_{index}"),
            )
            .unwrap();
        }
        let result = kb.infer(Limits::default()).unwrap();
        assert_eq!(result.facts.len(), 1023);
        assert_eq!(result.proof.len(), 511);
    }
}

pub mod mission;
