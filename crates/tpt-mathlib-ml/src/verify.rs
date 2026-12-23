//! Verdicts for each clause of a contract.
//!
//! Each mapped `requires` clause becomes a hypothesis. Each mapped `ensures`
//! conjunct is proved from the hypotheses with the tpt-mathlib solver, so the
//! proof carries a checked certificate. Every other clause is reported with a
//! reason. Linkage checks that the Rust source contains the runtime check
//! `"contract.id"` that tpt-ml-proven CI requires.

use crate::lower::{lower_clause, Lowered, Unmapped};
use crate::tptc::{Contract, Kind};
use std::path::Path;
use tpt_mathlib_core::Prop;
use tpt_mathlib_smt::prove_goal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// A `requires` clause, used as a hypothesis.
    Hypothesis,
    /// Every mapped conjunct was proved. `certificates` counts the checked
    /// Farkas witnesses.
    Proven { certificates: usize },
    /// At least one mapped conjunct was not proved.
    NotProven { reason: String },
    /// Nothing in the clause has a core IR form.
    Unmapped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClauseReport {
    pub contract: String,
    pub file: String,
    pub kind: Kind,
    pub id: String,
    pub text: String,
    pub mapped: Vec<Prop>,
    pub unmapped: Vec<Unmapped>,
    pub verdict: Verdict,
    /// `None` when the contract has no `source`. Otherwise whether the source
    /// contains the `"contract.id"` runtime-check literal.
    pub linked: Option<bool>,
}

impl ClauseReport {
    /// A single status word for the report.
    pub fn status(&self) -> &'static str {
        match (&self.verdict, self.unmapped.is_empty()) {
            (Verdict::Hypothesis, true) => "HYPOTHESIS",
            (Verdict::Hypothesis, false) => "HYPOTHESIS (partly unmapped)",
            (Verdict::Proven { .. }, true) => "PROVEN",
            (Verdict::Proven { .. }, false) => "PARTIALLY PROVEN",
            (Verdict::NotProven { .. }, _) => "NOT PROVEN",
            (Verdict::Unmapped, _) => "UNMAPPED",
        }
    }
}

/// Analyse every clause of `contract`. `root` is the tpt-ml-proven checkout,
/// used to resolve `source` paths.
pub fn analyse(contract: &Contract, root: &Path) -> Vec<ClauseReport> {
    let lowered: Vec<(usize, Lowered)> = contract
        .clauses
        .iter()
        .enumerate()
        .map(|(i, c)| (i, lower_clause(&c.text)))
        .collect();

    // Hypotheses: every mapped requires conjunct, from all requires clauses.
    let hypotheses: Vec<Prop> = contract
        .clauses
        .iter()
        .zip(&lowered)
        .filter(|(c, _)| c.kind == Kind::Requires)
        .flat_map(|(_, (_, l))| l.mapped.clone())
        .collect();

    let source_text = contract
        .source
        .as_ref()
        .map(|s| std::fs::read_to_string(root.join(s)).ok());

    contract
        .clauses
        .iter()
        .zip(&lowered)
        .map(|(clause, (_, l))| {
            let verdict = match clause.kind {
                Kind::Requires if l.mapped.is_empty() => Verdict::Unmapped,
                Kind::Requires => Verdict::Hypothesis,
                Kind::Ensures => prove_all(&hypotheses, &l.mapped),
            };
            let linked = source_text.as_ref().map(|text| match text {
                Some(src) => src.contains(&format!("\"{}.{}\"", contract.name, clause.id)),
                None => false,
            });
            ClauseReport {
                contract: contract.name.clone(),
                file: contract.file.clone(),
                kind: clause.kind,
                id: clause.id.clone(),
                text: clause.text.clone(),
                mapped: l.mapped.clone(),
                unmapped: l.unmapped.clone(),
                verdict: if l.mapped.is_empty() && clause.kind == Kind::Ensures {
                    Verdict::Unmapped
                } else {
                    verdict
                },
                linked,
            }
        })
        .collect()
}

fn prove_all(hypotheses: &[Prop], goals: &[Prop]) -> Verdict {
    let mut certificates = 0;
    for goal in goals {
        match prove_goal(hypotheses, goal) {
            Ok(certs) => certificates += certs.len(),
            Err(e) => {
                return Verdict::NotProven {
                    reason: format!("`{goal}`: {e}"),
                }
            }
        }
    }
    Verdict::Proven { certificates }
}
