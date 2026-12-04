//! Bounded propositional Horn-clause inference for Death Knight.
//!
//! Rust owns symbols, rule semantics, fixed-point evaluation, limits, and
//! proof construction. The optional Zig backend batch-checks sparse rule
//! premises against a dense fact bitset.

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
                write!(f, "Zig rule-matching kernel returned status {status}")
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
    /// Atom names are opaque identifiers. This engine does not parse natural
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

        let body_ids = body.iter().map(|atom| self.intern(atom)).collect();
        let head_id = self.intern(head);
        self.rule_names.insert(name.to_owned());
        self.rules.push(Rule {
            name: name.to_owned(),
            body: body_ids,
            head: head_id,
        });
        Ok(())
    }

    /// Compute the least fixed point of a positive Horn rule set.
    ///
    /// All rules in a round observe the same fact snapshot. New conclusions
    /// become visible in the next round, giving deterministic round semantics.
    pub fn infer(&self, limits: Limits) -> Result<InferenceResult, EngineError> {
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

        let word_count = self.atoms.len().div_ceil(64);
        let mut facts = vec![0_u64; word_count];
        for &id in &self.initial_facts {
            set_bit(&mut facts, id);
        }

        let mut offsets = Vec::with_capacity(self.rules.len() + 1);
        let mut premise_ids = Vec::new();
        offsets.push(0_usize);
        for rule in &self.rules {
            premise_ids.extend_from_slice(&rule.body);
            offsets.push(premise_ids.len());
        }

        let mut proof = Vec::new();
        let mut fact_count = self.initial_facts.len();
        let mut rounds = 0;

        loop {
            if self.rules.is_empty() {
                break;
            }
            let matches = match_rules(
                &facts,
                &offsets,
                &premise_ids,
                self.rules.len(),
            )?;

            let mut pending = Vec::new();
            let mut pending_heads = HashSet::new();
            for (index, matched) in matches.into_iter().enumerate() {
                if matched == 0 {
                    continue;
                }
                let rule = &self.rules[index];
                if !has_bit(&facts, rule.head) && pending_heads.insert(rule.head) {
                    pending.push((rule.head, index));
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
            if fact_count + pending.len() > limits.max_facts {
                return Err(EngineError::FactLimitExceeded {
                    limit: limits.max_facts,
                });
            }

            rounds += 1;
            for (head, rule_index) in pending {
                let rule = &self.rules[rule_index];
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
                set_bit(&mut facts, head);
                fact_count += 1;
            }
        }

        let derived_facts = self
            .atoms
            .iter()
            .enumerate()
            .filter_map(|(id, name)| has_bit(&facts, id).then(|| name.clone()))
            .collect();

        Ok(InferenceResult {
            facts: derived_facts,
            proof,
            rounds,
        })
    }
}

fn set_bit(bits: &mut [u64], id: usize) {
    bits[id / 64] |= 1_u64 << (id % 64);
}

fn has_bit(bits: &[u64], id: usize) -> bool {
    bits.get(id / 64)
        .is_some_and(|word| word & (1_u64 << (id % 64)) != 0)
}

#[cfg(feature = "zig-ffi")]
fn match_rules(
    facts: &[u64],
    offsets: &[usize],
    premise_ids: &[usize],
    rule_count: usize,
) -> Result<Vec<u8>, EngineError> {
    use std::ptr;

    unsafe extern "C" {
        fn dk_match_rules(
            facts: *const u64,
            fact_word_count: usize,
            rule_offsets: *const usize,
            premise_ids: *const usize,
            premise_count: usize,
            rule_count: usize,
            matches: *mut u8,
        ) -> i32;
    }

    let mut matches = vec![0_u8; rule_count];
    // SAFETY: all buffers remain alive for the call. Their lengths are
    // supplied explicitly and offsets were built from Rust-owned rule bodies.
    let status = unsafe {
        dk_match_rules(
            if facts.is_empty() { ptr::null() } else { facts.as_ptr() },
            facts.len(),
            offsets.as_ptr(),
            if premise_ids.is_empty() {
                ptr::null()
            } else {
                premise_ids.as_ptr()
            },
            premise_ids.len(),
            rule_count,
            if matches.is_empty() {
                ptr::null_mut()
            } else {
                matches.as_mut_ptr()
            },
        )
    };
    if status == 0 {
        Ok(matches)
    } else {
        Err(EngineError::ZigKernelFailure { status })
    }
}

#[cfg(not(feature = "zig-ffi"))]
fn match_rules(
    facts: &[u64],
    offsets: &[usize],
    premise_ids: &[usize],
    rule_count: usize,
) -> Result<Vec<u8>, EngineError> {
    let mut matches = vec![0_u8; rule_count];
    for (rule_index, result) in matches.iter_mut().enumerate() {
        let start = offsets[rule_index];
        let end = offsets[rule_index + 1];
        *result = u8::from(premise_ids[start..end].iter().all(|&id| has_bit(facts, id)));
    }
    Ok(matches)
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

    #[cfg(feature = "zig-ffi")]
    #[test]
    fn zig_batch_kernel_matches_reference_inference() {
        let mut kb = KnowledgeBase::new();
        for index in 0..256 {
            kb.add_fact(&format!("fact_{index}"));
        }
        for index in 0..255 {
            kb.add_rule(
                &format!("rule_{index}"),
                &[&format!("fact_{index}"), &format!("fact_{}", index + 1)],
                &format!("derived_{index}"),
            )
            .unwrap();
        }
        let result = kb.infer(Limits::default()).unwrap();
        assert_eq!(result.facts.len(), 511);
        assert_eq!(result.proof.len(), 255);
    }
}
