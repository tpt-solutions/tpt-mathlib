//! Theorem index and TF-IDF semantic search over theorem statements.
//!
//! This is the token-based search that Phase 2 asks for ("token/TF-IDF
//! first, no heavy ML deps"). Each theorem is indexed by its name, its
//! statement (or its rendered contract when no statement is given), and its
//! tags. Names are split on `_` so that `add_le_add` matches "add".

use std::collections::{BTreeMap, HashMap};
use tpt_mathlib_core::{Export, Theorem};

/// Lower-case word tokens. Symbols are mapped to words so that a query for
/// "le" or "leq" matches `≤`.
pub fn tokenize(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let normalised = text
        .replace("≤", " le ")
        .replace("<=", " le ")
        .replace('<', " lt ")
        .replace("≥", " ge ")
        .replace(">=", " ge ")
        .replace("==", " eq ")
        .replace('=', " eq ");
    for raw in normalised.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
        if raw.is_empty() {
            continue;
        }
        let lower = raw.to_lowercase();
        if lower.contains('_') {
            for part in lower.split('_').filter(|p| !p.is_empty()) {
                out.push(part.to_string());
            }
            out.push(lower);
        } else {
            out.push(lower);
        }
    }
    out
}

/// Text the index uses for a theorem: name, statement, tags.
fn document_text(t: &Theorem) -> String {
    let statement = match &t.statement {
        Some(s) => s.clone(),
        None => {
            let parts: Vec<String> = t
                .contract
                .requires
                .iter()
                .chain(t.contract.ensures.iter())
                .map(|p| p.to_string())
                .collect();
            parts.join(" ; ")
        }
    };
    format!("{} {} {}", t.name, statement, t.tags.join(" "))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub name: String,
    pub score: f64,
    pub statement: String,
}

/// An immutable TF-IDF index over a set of theorems.
#[derive(Debug, Clone)]
pub struct TheoremIndex {
    names: Vec<String>,
    statements: Vec<String>,
    /// Per-document TF-IDF weights.
    vectors: Vec<HashMap<String, f64>>,
    norms: Vec<f64>,
    idf: HashMap<String, f64>,
}

impl TheoremIndex {
    pub fn build(export: &Export) -> TheoremIndex {
        let docs: Vec<Vec<String>> = export
            .theorems
            .iter()
            .map(|t| tokenize(&document_text(t)))
            .collect();
        let n = docs.len() as f64;

        let mut df: HashMap<String, usize> = HashMap::new();
        for doc in &docs {
            let mut seen: Vec<&String> = doc.iter().collect();
            seen.sort();
            seen.dedup();
            for term in seen {
                *df.entry(term.clone()).or_insert(0) += 1;
            }
        }
        let idf: HashMap<String, f64> = df
            .iter()
            .map(|(term, d)| (term.clone(), ((n + 1.0) / (*d as f64 + 1.0)).ln() + 1.0))
            .collect();

        let mut vectors = Vec::with_capacity(docs.len());
        let mut norms = Vec::with_capacity(docs.len());
        for doc in &docs {
            let mut tf: BTreeMap<&String, f64> = BTreeMap::new();
            for term in doc {
                *tf.entry(term).or_insert(0.0) += 1.0;
            }
            let len = doc.len().max(1) as f64;
            let vec: HashMap<String, f64> = tf
                .into_iter()
                .map(|(term, count)| (term.clone(), (count / len) * idf[term]))
                .collect();
            let norm = vec.values().map(|w| w * w).sum::<f64>().sqrt();
            vectors.push(vec);
            norms.push(norm);
        }

        TheoremIndex {
            names: export.theorems.iter().map(|t| t.name.clone()).collect(),
            statements: export
                .theorems
                .iter()
                .map(|t| {
                    t.statement.clone().unwrap_or_else(|| {
                        t.contract
                            .ensures
                            .iter()
                            .map(|p| p.to_string())
                            .collect::<Vec<_>>()
                            .join(" ; ")
                    })
                })
                .collect(),
            vectors,
            norms,
            idf,
        }
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Rank theorems by cosine similarity to `query`. Only non-zero matches
    /// are returned, best first, at most `limit`.
    pub fn search(&self, query: &str, limit: usize) -> Vec<Hit> {
        let q_terms = tokenize(query);
        let mut q: BTreeMap<&String, f64> = BTreeMap::new();
        for t in &q_terms {
            if self.idf.contains_key(t) {
                *q.entry(t).or_insert(0.0) += 1.0;
            }
        }
        let q_weights: HashMap<&String, f64> =
            q.into_iter().map(|(t, c)| (t, c * self.idf[t])).collect();
        let q_norm = q_weights.values().map(|w| w * w).sum::<f64>().sqrt();
        if q_norm == 0.0 {
            return Vec::new();
        }

        let mut hits: Vec<Hit> = Vec::new();
        for i in 0..self.names.len() {
            if self.norms[i] == 0.0 {
                continue;
            }
            let dot: f64 = q_weights
                .iter()
                .filter_map(|(t, w)| self.vectors[i].get(*t).map(|v| v * w))
                .sum();
            if dot > 0.0 {
                hits.push(Hit {
                    name: self.names[i].clone(),
                    score: dot / (q_norm * self.norms[i]),
                    statement: self.statements[i].clone(),
                });
            }
        }
        hits.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.name.cmp(&b.name))
        });
        hits.truncate(limit);
        hits
    }
}
