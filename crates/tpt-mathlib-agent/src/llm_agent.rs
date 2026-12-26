//! `LlmAgent`: asks a model for the proof witnesses (Farkas multipliers) that
//! the solver cannot find within its bound, and accepts them only through the
//! solver gate.
//!
//! The model never writes the verdict. It proposes multipliers. Those are
//! turned into certificates and passed to
//! [`tpt_mathlib_smt::verify_with_certificates`], which runs the independent
//! checker and the in-crate entailment decision. If the gate rejects the reply, the agent
//! tells the model why and tries again, up to `max_attempts`.

use crate::error::AgentError;
use crate::provider::LlmProvider;
use std::cell::Cell;
use std::fmt::Write;
use tpt_mathlib_core::{Prop, Theorem};
use tpt_mathlib_smt::certificate::{Certificate, CERT_FORMAT_VERSION};
use tpt_mathlib_smt::rows::split_goal;
use tpt_mathlib_smt::{verify_with_certificates, VerifiedTheorem};

pub struct LlmAgent<P: LlmProvider> {
    provider: P,
    max_attempts: usize,
    /// Most provider calls this agent may make in total, across every theorem
    /// it proves. `None` means no limit beyond `max_attempts` per theorem.
    call_budget: Option<usize>,
    calls: Cell<usize>,
}

impl<P: LlmProvider> LlmAgent<P> {
    pub fn new(provider: P) -> Self {
        LlmAgent {
            provider,
            max_attempts: 3,
            call_budget: None,
            calls: Cell::new(0),
        }
    }

    pub fn with_max_attempts(mut self, n: usize) -> Self {
        self.max_attempts = n.max(1);
        self
    }

    /// Cap the total number of provider calls. A batch of theorems shares this
    /// budget, so spend is bounded however many theorems are given.
    pub fn with_call_budget(mut self, calls: usize) -> Self {
        self.call_budget = Some(calls);
        self
    }

    /// Provider calls made so far by this agent.
    pub fn calls_made(&self) -> usize {
        self.calls.get()
    }

    /// Ask the model for certificates and verify them. Returns the first
    /// verified result, or the last rejection after `max_attempts` tries.
    pub fn prove(&self, theorem: &Theorem) -> Result<VerifiedTheorem, AgentError> {
        let mut feedback: Option<String> = None;
        let mut last_error = String::new();
        for _ in 0..self.max_attempts {
            if let Some(budget) = self.call_budget {
                if self.calls.get() >= budget {
                    return Err(AgentError::BudgetExceeded { budget });
                }
            }
            let prompt = build_prompt(theorem, feedback.as_deref());
            self.calls.set(self.calls.get() + 1);
            let reply = self
                .provider
                .complete(&prompt)
                .map_err(AgentError::Provider)?;
            let attempt = parse_reply(theorem, &reply).and_then(|certs| {
                verify_with_certificates(theorem, &certs).map_err(|e| AgentError::BadReply {
                    message: e.to_string(),
                })
            });
            match attempt {
                Ok(verified) => return Ok(verified),
                Err(e) => {
                    last_error = e.to_string();
                    feedback = Some(last_error.clone());
                }
            }
        }
        Err(AgentError::Exhausted {
            attempts: self.max_attempts,
            last_error,
        })
    }
}

/// The prompt: the premises, each goal to justify, and the exact reply format.
pub fn build_prompt(theorem: &Theorem, feedback: Option<&str>) -> String {
    let mut s = String::new();
    s.push_str(
        "You are supplying proof witnesses for linear arithmetic over the rationals.\n\
         For each goal below, give Farkas multipliers over the hypotheses followed by \
         the negated goal, so that the weighted sum of the rows has no variables and is \
         either a negative constant, or zero with a positive multiplier on a strict row \
         (a row written with `<` or the negated `<=` goal). Inequality multipliers must be >= 0.\n\
         Reply with JSON only, in the form {\"multipliers\": [[...], ...]}, \
         one array per goal, in the order given, each of length hypotheses + 1.\n\n",
    );
    s.push_str("Hypotheses:\n");
    for p in &theorem.contract.requires {
        let _ = writeln!(s, "  {p}");
    }
    s.push_str("Goals:\n");
    for goal in &theorem.contract.ensures {
        for g in split_goal(goal) {
            let _ = writeln!(s, "  {g}");
        }
    }
    if let Some(fb) = feedback {
        let _ = write!(s, "\nYour previous reply was rejected: {fb}\nTry again.\n");
    }
    s
}

/// Turn a reply into certificates. Prose around the JSON is tolerated.
pub fn parse_reply(theorem: &Theorem, reply: &str) -> Result<Vec<Certificate>, AgentError> {
    let bad = |m: String| AgentError::BadReply { message: m };
    let start = reply
        .find('{')
        .ok_or_else(|| bad("no JSON object in reply".into()))?;
    let end = reply
        .rfind('}')
        .ok_or_else(|| bad("no JSON object in reply".into()))?;
    if end < start {
        return Err(bad("malformed JSON object".into()));
    }
    let v: serde_json::Value =
        serde_json::from_str(&reply[start..=end]).map_err(|e| bad(format!("invalid JSON: {e}")))?;
    let arrays = v
        .get("multipliers")
        .and_then(|m| m.as_array())
        .ok_or_else(|| bad("missing \"multipliers\" array".into()))?;

    let goals: Vec<Prop> = theorem
        .contract
        .ensures
        .iter()
        .flat_map(split_goal)
        .collect();
    if arrays.len() != goals.len() {
        return Err(bad(format!(
            "expected {} multiplier arrays, got {}",
            goals.len(),
            arrays.len()
        )));
    }
    let mut certs = Vec::with_capacity(goals.len());
    for (goal, arr) in goals.into_iter().zip(arrays) {
        let multipliers: Vec<i64> = arr
            .as_array()
            .ok_or_else(|| bad("each multiplier entry must be an array".into()))?
            .iter()
            .map(|x| {
                x.as_i64()
                    .ok_or_else(|| bad("multipliers must be integers".into()))
            })
            .collect::<Result<_, _>>()?;
        certs.push(Certificate {
            format_version: CERT_FORMAT_VERSION,
            premises: theorem.contract.requires.clone(),
            goal,
            multipliers,
        });
    }
    Ok(certs)
}

impl<P: LlmProvider> LlmAgent<P> {
    /// Give back the provider, for inspecting what it was sent.
    pub fn into_provider(self) -> P {
        self.provider
    }
}
