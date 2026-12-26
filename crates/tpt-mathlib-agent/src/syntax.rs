//! A small tokenizer and parser for linear propositions, shared by the
//! LaTeX and docstring front ends.
//!
//! Grammar:
//!
//! ```text
//! prop   := expr REL expr
//! expr   := term (('+' | '-') term)*
//! term   := '-' term | INT ('*' | '\\cdot' | '\\times')? term | INT term
//!         | IDENT ('*' INT)? | '(' expr ')' | INT
//! REL    := '\le' | '\leq' | '\lt' | '\ge' | '\geq' | '\gt'
//!         | '<=' | '<' | '>=' | '>' | '==' | '=' | '≤' | '≥' | '<' ...
//! ```
//!
//! Only linear arithmetic is accepted, with integer constants and variables over
//! the rationals. A constant may multiply a term
//! (`2a`, `2*a`, `2 \\cdot (a + b)`, `a * 2`); a variable times a variable is
//! rejected.

use crate::error::AgentError;
use tpt_mathlib_core::{Expr, Prop, Rel};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Ident(String),
    Int(i64),
    Plus,
    Minus,
    LParen,
    RParen,
    Le,
    Lt,
    Ge,
    Gt,
    Eq,
    Star,
}

fn tokenize(src: &str) -> Result<Vec<Tok>, AgentError> {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        // Two-character operators first.
        let two: String = chars[i..chars.len().min(i + 2)].iter().collect();
        let two_tok = match two.as_str() {
            "<=" => Some(Tok::Le),
            ">=" => Some(Tok::Ge),
            "==" => Some(Tok::Eq),
            _ => None,
        };
        if let Some(t) = two_tok {
            out.push(t);
            i += 2;
            continue;
        }
        match c {
            '+' => out.push(Tok::Plus),
            '-' | '−' => out.push(Tok::Minus),
            '(' => out.push(Tok::LParen),
            ')' => out.push(Tok::RParen),
            '<' => out.push(Tok::Lt),
            '>' => out.push(Tok::Gt),
            '=' => out.push(Tok::Eq),
            '≤' => out.push(Tok::Le),
            '≥' => out.push(Tok::Ge),
            '*' => out.push(Tok::Star),
            '\\' => {
                let start = i + 1;
                let mut end = start;
                while end < chars.len() && chars[end].is_ascii_alphabetic() {
                    end += 1;
                }
                let cmd: String = chars[start..end].iter().collect();
                let tok = match cmd.as_str() {
                    "le" | "leq" => Tok::Le,
                    "lt" => Tok::Lt,
                    "ge" | "geq" => Tok::Ge,
                    "gt" => Tok::Gt,
                    "cdot" | "times" => Tok::Star,
                    other => {
                        return Err(AgentError::Unsupported {
                            detail: format!("LaTeX command \\{other}"),
                        })
                    }
                };
                out.push(tok);
                i = end;
                continue;
            }
            d if d.is_ascii_digit() => {
                let mut end = i;
                while end < chars.len() && chars[end].is_ascii_digit() {
                    end += 1;
                }
                let s: String = chars[i..end].iter().collect();
                let v: i64 = s.parse().map_err(|_| AgentError::Parse {
                    message: format!("integer {s} is out of range"),
                })?;
                out.push(Tok::Int(v));
                i = end;
                continue;
            }
            a if a.is_alphabetic() || a == '_' => {
                let mut end = i;
                while end < chars.len() && (chars[end].is_alphanumeric() || chars[end] == '_') {
                    end += 1;
                }
                let s: String = chars[i..end].iter().collect();
                if !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    return Err(AgentError::Unsupported {
                        detail: format!("non-ASCII identifier {s:?}"),
                    });
                }
                out.push(Tok::Ident(s));
                i = end;
                continue;
            }
            other => {
                return Err(AgentError::Parse {
                    message: format!("unexpected character {other:?}"),
                })
            }
        }
        i += 1;
    }
    Ok(out)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn bump(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        self.pos += 1;
        t
    }

    fn expr(&mut self) -> Result<Expr, AgentError> {
        let mut lhs = self.term()?;
        loop {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.bump();
                    lhs = Expr::add(lhs, self.term()?);
                }
                Some(Tok::Minus) => {
                    self.bump();
                    lhs = Expr::sub(lhs, self.term()?);
                }
                _ => return Ok(lhs),
            }
        }
    }

    fn term(&mut self) -> Result<Expr, AgentError> {
        match self.bump() {
            Some(Tok::Minus) => Ok(Expr::neg(self.term()?)),
            Some(Tok::LParen) => {
                let e = self.expr()?;
                match self.bump() {
                    Some(Tok::RParen) => Ok(e),
                    _ => Err(parse_err("expected ')'")),
                }
            }
            Some(Tok::Int(v)) => match self.peek() {
                // `2*a` and `2 \cdot a`: the explicit product.
                Some(Tok::Star) => {
                    self.bump();
                    Ok(Expr::scale(v, self.term()?))
                }
                // `2a` and `2 (a + 1)`: juxtaposition is the same product.
                Some(Tok::Ident(_)) | Some(Tok::LParen) => Ok(Expr::scale(v, self.term()?)),
                _ => Ok(Expr::int(v)),
            },
            Some(Tok::Ident(name)) => {
                if self.peek() == Some(&Tok::Star) {
                    self.bump();
                    match self.bump() {
                        Some(Tok::Int(v)) => Ok(Expr::scale(v, Expr::var(name))),
                        _ => Err(parse_err(
                            "only an integer constant may multiply a variable",
                        )),
                    }
                } else {
                    Ok(Expr::var(name))
                }
            }
            Some(Tok::Plus) | Some(Tok::Le) | Some(Tok::Lt) | Some(Tok::Ge) | Some(Tok::Gt)
            | Some(Tok::Eq) | Some(Tok::Star) | Some(Tok::RParen) | None => Err(parse_err(
                "expected a term (variable, integer, or parenthesised expression)",
            )),
        }
    }
}

fn parse_err(msg: &str) -> AgentError {
    AgentError::Parse {
        message: msg.to_string(),
    }
}

/// Parse one proposition such as `a + b \le c + d`, `x > 0` or `y == 2`.
/// `>` and `≥` are rewritten so that the result uses only `Le`, `Lt`, `Eq`.
pub fn parse_prop(src: &str) -> Result<Prop, AgentError> {
    let toks = tokenize(src)?;
    if toks.is_empty() {
        return Err(parse_err("empty proposition"));
    }
    let mut p = Parser { toks, pos: 0 };
    let lhs = p.expr()?;
    let rel = match p.bump() {
        Some(Tok::Le) => Rel::Le,
        Some(Tok::Lt) => Rel::Lt,
        Some(Tok::Ge) => Rel::Le,
        Some(Tok::Gt) => Rel::Lt,
        Some(Tok::Eq) => Rel::Eq,
        _ => {
            return Err(parse_err(
                "expected a relation (\\le, \\lt, \\ge, \\gt, =, <=, <, >=, >, ==)",
            ))
        }
    };
    let flipped = matches!(p.toks.get(p.pos - 1), Some(Tok::Ge) | Some(Tok::Gt));
    let rhs = p.expr()?;
    if p.pos != p.toks.len() {
        return Err(parse_err("unexpected text after the proposition"));
    }
    Ok(if flipped {
        Prop::new(rhs, rel, lhs)
    } else {
        Prop::new(lhs, rel, rhs)
    })
}
