//! `StaticAgent`: deterministic parsers for a limited LaTeX subset and a
//! limited Python docstring subset. No model is involved.
//!
//! **LaTeX subset.** A theorem is a block with optional name, containing
//! assumptions and a conclusion:
//!
//! ```text
//! \begin{theorem}[add_le_add]
//!   \assume{a \le c}
//!   \assume{b \le d}
//!   \show{a + b \le c + d}
//! \end{theorem}
//! ```
//!
//! `\assume` lines become `requires`; `\show` lines become `ensures`. Text
//! outside `\assume`/`\show` in a block is ignored, as prose.
//!
//! **Docstring subset.** Inside a Python docstring (or any text), lines
//! starting with `name:`, `requires:` or `ensures:` are read. Other lines
//! are treated as prose and ignored. If the text contains `def NAME(`, that
//! name is used when no `name:` line is given.

use crate::error::AgentError;
use crate::syntax::parse_prop;
use tpt_mathlib_core::{Contract, Export, Prop, Theorem};

/// Name used when a theorem has no name in its source.
pub const DEFAULT_NAME: &str = "unnamed";

/// Parse every `\begin{theorem} … \end{theorem}` block in `src`.
pub fn parse_latex(src: &str) -> Result<Vec<Theorem>, AgentError> {
    let mut theorems = Vec::new();
    let mut rest = src;
    while let Some(start) = rest.find("\\begin{theorem}") {
        let after_begin = &rest[start + "\\begin{theorem}".len()..];
        let end = after_begin
            .find("\\end{theorem}")
            .ok_or_else(|| AgentError::Parse {
                message: "\\begin{theorem} without \\end{theorem}".into(),
            })?;
        let block = &after_begin[..end];
        theorems.push(latex_block(block)?);
        rest = &after_begin[end + "\\end{theorem}".len()..];
    }
    if theorems.is_empty() {
        return Err(AgentError::Parse {
            message: "no \\begin{theorem} block found".into(),
        });
    }
    Ok(theorems)
}

fn latex_block(block: &str) -> Result<Theorem, AgentError> {
    let (name, body) = match block.trim_start().strip_prefix('[') {
        Some(after) => {
            let close = after.find(']').ok_or_else(|| AgentError::Parse {
                message: "unclosed [name] in \\begin{theorem}".into(),
            })?;
            (after[..close].trim().to_string(), &after[close + 1..])
        }
        None => (DEFAULT_NAME.to_string(), block),
    };

    let mut requires = Vec::new();
    let mut ensures = Vec::new();
    let mut rest = body;
    while let Some(pos) = next_command(rest) {
        let (cmd, after) = rest[pos..]
            .split_once('{')
            .ok_or_else(|| AgentError::Parse {
                message: "command without an argument".into(),
            })?;
        let close = after.find('}').ok_or_else(|| AgentError::Parse {
            message: format!("unclosed brace after {cmd}"),
        })?;
        let prop = parse_prop(&after[..close])?;
        match cmd {
            "\\assume" => requires.push(prop),
            "\\show" => ensures.push(prop),
            other => {
                return Err(AgentError::Unsupported {
                    detail: format!("command {other}"),
                })
            }
        }
        rest = &after[close + 1..];
    }
    build(name, requires, ensures)
}

/// Byte offset of the next `\assume` or `\show` in `s`, if any.
fn next_command(s: &str) -> Option<usize> {
    match (s.find("\\assume"), s.find("\\show")) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

/// Parse a docstring-style text into one theorem.
pub fn parse_docstring(src: &str) -> Result<Theorem, AgentError> {
    let mut name: Option<String> = None;
    let mut requires = Vec::new();
    let mut ensures = Vec::new();
    for raw in src.lines() {
        let line = raw.trim();
        if let Some(v) = line.strip_prefix("name:") {
            name = Some(v.trim().to_string());
        } else if let Some(v) = line.strip_prefix("requires:") {
            requires.push(parse_prop(v)?);
        } else if let Some(v) = line.strip_prefix("ensures:") {
            ensures.push(parse_prop(v)?);
        }
    }
    let name = name
        .or_else(|| def_name(src))
        .unwrap_or_else(|| DEFAULT_NAME.to_string());
    build(name, requires, ensures)
}

/// The `NAME` in `def NAME(`, if present.
fn def_name(src: &str) -> Option<String> {
    let after = src.split("def ").nth(1)?;
    let name: String = after
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    (!name.is_empty()).then_some(name)
}

fn build(name: String, requires: Vec<Prop>, ensures: Vec<Prop>) -> Result<Theorem, AgentError> {
    if !tpt_mathlib_core::is_identifier(&name) {
        return Err(AgentError::Parse {
            message: format!("theorem name {name:?} is not an identifier"),
        });
    }
    if ensures.is_empty() {
        return Err(AgentError::Parse {
            message: format!("theorem {name:?} has no conclusion (\\show or ensures:)"),
        });
    }
    Ok(Theorem::new(name, Contract { requires, ensures }))
}

/// Wrap parsed theorems as an export document.
pub fn to_export(theorems: Vec<Theorem>) -> Export {
    Export::new(theorems, vec![])
}
