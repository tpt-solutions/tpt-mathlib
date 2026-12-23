//! JSON reading and writing for the IR, with validation.
//!
//! [`parse_export`] never panics. Every problem with untrusted input is
//! reported as a [`ParseError`]: malformed JSON, an unsupported schema
//! version, invalid or duplicate names, over-deep expressions, and unbound
//! variables in definitions.

use crate::ir::{Definition, Export, Expr, Theorem, SCHEMA_VERSION};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fmt;

/// Longest accepted identifier.
pub const MAX_NAME_LEN: usize = 128;
/// Deepest accepted expression tree. Bounds recursion on untrusted input.
pub const MAX_EXPR_DEPTH: usize = 64;

/// Everything that can go wrong while reading an export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The text is not valid JSON or does not match the schema.
    Malformed {
        line: usize,
        column: usize,
        message: String,
    },
    /// The document declares a schema version this crate does not support.
    UnsupportedVersion { found: u64, supported: u32 },
    /// A name is empty, too long, or not an identifier.
    InvalidName { context: String, name: String },
    /// Two theorems (or two definitions) share a name.
    DuplicateName { kind: &'static str, name: String },
    /// An expression nests deeper than [`MAX_EXPR_DEPTH`].
    TooDeep { context: String },
    /// A definition's body mentions a variable that is not one of its parameters.
    UnboundVariable {
        definition: String,
        variable: String,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Malformed {
                line,
                column,
                message,
            } => write!(f, "malformed input at {line}:{column}: {message}"),
            ParseError::UnsupportedVersion { found, supported } => write!(
                f,
                "unsupported schema_version {found} (this build supports {supported})"
            ),
            ParseError::InvalidName { context, name } => {
                write!(f, "invalid name {name:?} in {context}")
            }
            ParseError::DuplicateName { kind, name } => {
                write!(f, "duplicate {kind} name {name:?}")
            }
            ParseError::TooDeep { context } => write!(
                f,
                "expression in {context} exceeds the maximum depth of {MAX_EXPR_DEPTH}"
            ),
            ParseError::UnboundVariable {
                definition,
                variable,
            } => write!(
                f,
                "definition {definition:?} uses {variable:?}, which is not a parameter"
            ),
        }
    }
}

impl std::error::Error for ParseError {}

/// True if `s` is a non-empty identifier of at most [`MAX_NAME_LEN`] characters:
/// an ASCII letter or `_`, then ASCII letters, digits, `_` or `'`.
pub fn is_identifier(s: &str) -> bool {
    if s.is_empty() || s.len() > MAX_NAME_LEN {
        return false;
    }
    let mut chars = s.chars();
    let first_ok = matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_');
    first_ok && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '\'')
}

/// Parse and validate an export document.
pub fn parse_export(src: &str) -> Result<Export, ParseError> {
    let value: Value = serde_json::from_str(src).map_err(|e| ParseError::Malformed {
        line: e.line(),
        column: e.column(),
        message: e.to_string(),
    })?;

    let version = value
        .get("schema_version")
        .and_then(Value::as_u64)
        .ok_or_else(|| ParseError::Malformed {
            line: 1,
            column: 1,
            message: "missing or non-integer schema_version".to_string(),
        })?;
    if version != u64::from(SCHEMA_VERSION) {
        return Err(ParseError::UnsupportedVersion {
            found: version,
            supported: SCHEMA_VERSION,
        });
    }

    let export: Export = serde_json::from_value(value).map_err(|e| ParseError::Malformed {
        line: 0,
        column: 0,
        message: e.to_string(),
    })?;

    validate(&export)?;
    Ok(export)
}

/// Serialise an export as pretty-printed JSON.
pub fn to_json_pretty(export: &Export) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(export)
}

fn validate(export: &Export) -> Result<(), ParseError> {
    check_unique("theorem", export.theorems.iter().map(|t| t.name.as_str()))?;
    check_unique(
        "definition",
        export.definitions.iter().map(|d| d.name.as_str()),
    )?;

    for t in &export.theorems {
        validate_theorem(t)?;
    }
    for d in &export.definitions {
        validate_definition(d)?;
    }
    Ok(())
}

fn check_unique<'a>(
    kind: &'static str,
    names: impl Iterator<Item = &'a str>,
) -> Result<(), ParseError> {
    let mut seen = BTreeSet::new();
    for name in names {
        if !seen.insert(name) {
            return Err(ParseError::DuplicateName {
                kind,
                name: name.to_string(),
            });
        }
    }
    Ok(())
}

fn validate_theorem(t: &Theorem) -> Result<(), ParseError> {
    let ctx = format!("theorem {:?}", t.name);
    check_name(&t.name, &ctx)?;
    for tag in &t.tags {
        if tag.is_empty() || tag.len() > MAX_NAME_LEN {
            return Err(ParseError::InvalidName {
                context: format!("tags of {ctx}"),
                name: tag.clone(),
            });
        }
    }
    for dep in &t.depends_on {
        check_name(dep, &format!("depends_on of {ctx}"))?;
    }
    for prop in t.contract.requires.iter().chain(t.contract.ensures.iter()) {
        check_depth(&prop.lhs, &ctx)?;
        check_depth(&prop.rhs, &ctx)?;
    }
    Ok(())
}

fn validate_definition(d: &Definition) -> Result<(), ParseError> {
    let ctx = format!("definition {:?}", d.name);
    check_name(&d.name, &ctx)?;
    for p in &d.params {
        check_name(p, &ctx)?;
    }
    check_depth(&d.body, &ctx)?;

    let params: BTreeSet<&str> = d.params.iter().map(String::as_str).collect();
    for v in d.body.variables() {
        if !params.contains(v.as_str()) {
            return Err(ParseError::UnboundVariable {
                definition: d.name.clone(),
                variable: v,
            });
        }
    }
    Ok(())
}

fn check_name(name: &str, context: &str) -> Result<(), ParseError> {
    if is_identifier(name) {
        Ok(())
    } else {
        Err(ParseError::InvalidName {
            context: context.to_string(),
            name: name.to_string(),
        })
    }
}

fn check_depth(expr: &Expr, context: &str) -> Result<(), ParseError> {
    if expr.depth() > MAX_EXPR_DEPTH {
        Err(ParseError::TooDeep {
            context: context.to_string(),
        })
    } else {
        Ok(())
    }
}
