//! Reader for tpt-ml-proven's `.tptc` contract files.
//!
//! The format is specified in `tpt-ml-proven/docs/contracts/README.md`. This
//! reader accepts the directives it uses: `contract`, `source`, `requires[id]:`
//! and `ensures[id]:`. Comments start with `#`.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Requires,
    Ensures,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clause {
    pub kind: Kind,
    pub id: String,
    /// Clause text, exactly as written in the file.
    pub text: String,
    /// 1-based line number in the file.
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contract {
    /// File name, e.g. `kmeans.tptc`.
    pub file: String,
    pub name: String,
    /// Repo-relative path of the Rust file holding the runtime checks.
    pub source: Option<String>,
    pub clauses: Vec<Clause>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TptcError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for TptcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for TptcError {}

fn is_name(s: &str) -> bool {
    let mut cs = s.chars();
    matches!(cs.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && cs.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Parse one contract file. `file` is recorded on the result.
pub fn parse(file: &str, src: &str) -> Result<Contract, TptcError> {
    let mut name = None;
    let mut source = None;
    let mut clauses = Vec::new();

    for (idx, raw) in src.lines().enumerate() {
        let line = idx + 1;
        let body = raw.split('#').next().unwrap_or("").trim();
        if body.is_empty() {
            continue;
        }
        let err = |message: String| TptcError { line, message };

        if let Some(rest) = body.strip_prefix("contract ") {
            let n = rest.trim();
            if !is_name(n) {
                return Err(err(format!("invalid contract name {n:?}")));
            }
            if name.replace(n.to_string()).is_some() {
                return Err(err("duplicate contract directive".into()));
            }
        } else if let Some(rest) = body.strip_prefix("source ") {
            source = Some(rest.trim().to_string());
        } else if let Some((kind, rest)) = body
            .strip_prefix("requires[")
            .map(|r| (Kind::Requires, r))
            .or_else(|| body.strip_prefix("ensures[").map(|r| (Kind::Ensures, r)))
        {
            let (id, text) = rest
                .split_once("]:")
                .ok_or_else(|| err("expected `]:` after the clause id".into()))?;
            let id = id.trim();
            if !is_name(id) {
                return Err(err(format!("invalid clause id {id:?}")));
            }
            let text = text.trim();
            if text.is_empty() {
                return Err(err(format!("clause {id:?} has no text")));
            }
            if clauses.iter().any(|c: &Clause| c.id == id) {
                return Err(err(format!("duplicate clause id {id:?}")));
            }
            clauses.push(Clause {
                kind,
                id: id.to_string(),
                text: text.to_string(),
                line,
            });
        } else {
            return Err(err(format!("unrecognised directive: {body}")));
        }
    }

    let name = name.ok_or(TptcError {
        line: 0,
        message: "missing `contract` directive".into(),
    })?;
    Ok(Contract {
        file: file.to_string(),
        name,
        source,
        clauses,
    })
}
