//! Lowering of tpt-ml-proven clause text to the core IR.
//!
//! The clause language is a superset of ours: it has products, division,
//! function calls, booleans and decimals. This module accepts the part that
//! is linear integer arithmetic and records why each remaining piece is not.
//!
//! Soundness: a clause is only ever reported as mapped when every piece of it
//! that was mapped is a faithful linear-integer statement. Dropped pieces are
//! listed in [`Lowered::unmapped`]. Dropping a `requires` conjunct only weakens
//! the hypotheses, so proofs made from the remainder stay sound.

use std::fmt;
use tpt_mathlib_core::{Expr, Prop, Rel};

/// Largest integer coefficient written out as repeated addition.
pub const MAX_COEFFICIENT: i64 = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    Num(String),
    Ident(String),
    Sym(&'static str),
}

const TWO_CHAR: [&str; 7] = ["=>", "==", "!=", "<=", ">=", "&&", "||"];

pub fn tokenize(src: &str) -> Result<Vec<Tok>, String> {
    let c: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch.is_ascii_digit() {
            let start = i;
            while i < c.len() {
                let d = c[i];
                let exp_sign = (d == '-' || d == '+') && (c[i - 1] == 'e' || c[i - 1] == 'E');
                if d.is_ascii_digit() || d == '.' || d == 'e' || d == 'E' || exp_sign {
                    i += 1;
                } else {
                    break;
                }
            }
            out.push(Tok::Num(c[start..i].iter().collect()));
        } else if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_' || c[i] == '.') {
                i += 1;
            }
            out.push(Tok::Ident(c[start..i].iter().collect()));
        } else {
            let two: String = c[i..(i + 2).min(c.len())].iter().collect();
            if let Some(sym) = TWO_CHAR.iter().find(|s| **s == two) {
                out.push(Tok::Sym(sym));
                i += 2;
            } else {
                let one = match ch {
                    '+' => "+",
                    '-' => "-",
                    '*' => "*",
                    '/' => "/",
                    '(' => "(",
                    ')' => ")",
                    ',' => ",",
                    '!' => "!",
                    '<' => "<",
                    '>' => ">",
                    other => return Err(format!("unexpected character {other:?}")),
                };
                out.push(Tok::Sym(one));
                i += 1;
            }
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ast {
    Num(String),
    Var(String),
    Neg(Box<Ast>),
    /// `+`, `-`, `*`, `/`
    Bin(char, Box<Ast>, Box<Ast>),
    Call(String, Vec<Ast>),
    /// `==`, `!=`, `<=`, `<`, `>=`, `>`
    Cmp(&'static str, Box<Ast>, Box<Ast>),
    And(Box<Ast>, Box<Ast>),
    Or(Box<Ast>, Box<Ast>),
    Not(Box<Ast>),
    Implies(Box<Ast>, Box<Ast>),
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

const CMP_OPS: [&str; 6] = ["==", "!=", "<=", "<", ">=", ">"];

impl Parser {
    fn peek_sym(&self) -> Option<&'static str> {
        match self.toks.get(self.pos) {
            Some(Tok::Sym(s)) => Some(s),
            _ => None,
        }
    }

    fn eat(&mut self, sym: &str) -> bool {
        if self.peek_sym() == Some(sym) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, sym: &str) -> Result<(), String> {
        if self.eat(sym) {
            Ok(())
        } else {
            Err(format!("expected `{sym}`"))
        }
    }

    fn implies(&mut self) -> Result<Ast, String> {
        let l = self.or()?;
        if self.eat("=>") {
            Ok(Ast::Implies(Box::new(l), Box::new(self.implies()?)))
        } else {
            Ok(l)
        }
    }

    fn or(&mut self) -> Result<Ast, String> {
        let mut l = self.and()?;
        while self.eat("||") {
            l = Ast::Or(Box::new(l), Box::new(self.and()?));
        }
        Ok(l)
    }

    fn and(&mut self) -> Result<Ast, String> {
        let mut l = self.not()?;
        while self.eat("&&") {
            l = Ast::And(Box::new(l), Box::new(self.not()?));
        }
        Ok(l)
    }

    fn not(&mut self) -> Result<Ast, String> {
        if self.eat("!") {
            Ok(Ast::Not(Box::new(self.not()?)))
        } else {
            self.cmp()
        }
    }

    fn cmp(&mut self) -> Result<Ast, String> {
        let l = self.sum()?;
        if let Some(op) = self.peek_sym().filter(|s| CMP_OPS.contains(s)) {
            self.pos += 1;
            let r = self.sum()?;
            return Ok(Ast::Cmp(op, Box::new(l), Box::new(r)));
        }
        Ok(l)
    }

    fn sum(&mut self) -> Result<Ast, String> {
        let mut l = self.prod()?;
        loop {
            if self.eat("+") {
                l = Ast::Bin('+', Box::new(l), Box::new(self.prod()?));
            } else if self.eat("-") {
                l = Ast::Bin('-', Box::new(l), Box::new(self.prod()?));
            } else {
                return Ok(l);
            }
        }
    }

    fn prod(&mut self) -> Result<Ast, String> {
        let mut l = self.unary()?;
        loop {
            if self.eat("*") {
                l = Ast::Bin('*', Box::new(l), Box::new(self.unary()?));
            } else if self.eat("/") {
                l = Ast::Bin('/', Box::new(l), Box::new(self.unary()?));
            } else {
                return Ok(l);
            }
        }
    }

    fn unary(&mut self) -> Result<Ast, String> {
        if self.eat("-") {
            Ok(Ast::Neg(Box::new(self.unary()?)))
        } else {
            self.atom()
        }
    }

    fn atom(&mut self) -> Result<Ast, String> {
        let tok = self
            .toks
            .get(self.pos)
            .cloned()
            .ok_or_else(|| "unexpected end of clause".to_string())?;
        self.pos += 1;
        match tok {
            Tok::Num(s) => Ok(Ast::Num(s)),
            Tok::Ident(name) => {
                if self.eat("(") {
                    let mut args = Vec::new();
                    if !self.eat(")") {
                        loop {
                            args.push(self.implies()?);
                            if self.eat(")") {
                                break;
                            }
                            self.expect(",")?;
                        }
                    }
                    Ok(Ast::Call(name, args))
                } else {
                    Ok(Ast::Var(name))
                }
            }
            Tok::Sym("(") => {
                let e = self.implies()?;
                self.expect(")")?;
                Ok(e)
            }
            other => Err(format!("unexpected token {other:?}")),
        }
    }
}

/// Parse a clause's text.
pub fn parse(src: &str) -> Result<Ast, String> {
    let toks = tokenize(src)?;
    let mut p = Parser { toks, pos: 0 };
    let ast = p.implies()?;
    if p.pos != p.toks.len() {
        return Err("unexpected text after the clause".into());
    }
    Ok(ast)
}

/// Why a piece of a clause has no core IR form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unmapped {
    /// `f(...)`: an uninterpreted predicate in the source contract.
    UninterpretedCall(String),
    /// A product of two non-constant terms.
    NonLinearProduct,
    /// Division by a variable.
    DivisionByVariable,
    /// Division by a constant: a rational coefficient, outside the integer IR.
    RationalCoefficient,
    /// A decimal literal such as `0.5` or `1e-6`.
    NonIntegerConstant(String),
    /// An integer coefficient above [`MAX_COEFFICIENT`].
    LargeCoefficient(i64),
    Disjunction,
    Implication,
    Negation,
    NotEqual,
    /// Not a proposition at the top level, e.g. a bare term.
    NotAProposition,
    /// The clause text did not parse.
    Syntax(String),
}

impl fmt::Display for Unmapped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unmapped::UninterpretedCall(n) => write!(f, "uninterpreted call `{n}(...)`"),
            Unmapped::NonLinearProduct => write!(f, "product of two non-constant terms"),
            Unmapped::DivisionByVariable => write!(f, "division by a variable"),
            Unmapped::RationalCoefficient => {
                write!(f, "division by a constant (rational coefficient)")
            }
            Unmapped::NonIntegerConstant(s) => write!(f, "non-integer constant `{s}`"),
            Unmapped::LargeCoefficient(c) => {
                write!(f, "coefficient {c} exceeds {MAX_COEFFICIENT}")
            }
            Unmapped::Disjunction => write!(f, "disjunction"),
            Unmapped::Implication => write!(f, "implication"),
            Unmapped::Negation => write!(f, "negation"),
            Unmapped::NotEqual => write!(f, "disequality (`!=`)"),
            Unmapped::NotAProposition => write!(f, "not a proposition"),
            Unmapped::Syntax(m) => write!(f, "syntax: {m}"),
        }
    }
}

/// The result of lowering one clause.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Lowered {
    /// Conjuncts that are faithful core IR propositions.
    pub mapped: Vec<Prop>,
    /// Conjuncts that were dropped, with the reason.
    pub unmapped: Vec<Unmapped>,
}

/// Lower a clause. Top-level `&&` is split into separate conjuncts.
pub fn lower_clause(src: &str) -> Lowered {
    let mut out = Lowered::default();
    match parse(src) {
        Ok(ast) => split(&ast, &mut out),
        Err(e) => out.unmapped.push(Unmapped::Syntax(e)),
    }
    out
}

fn split(ast: &Ast, out: &mut Lowered) {
    match ast {
        Ast::And(a, b) => {
            split(a, out);
            split(b, out);
        }
        Ast::Cmp(op, l, r) => match lower_cmp(op, l, r) {
            Ok(p) => out.mapped.push(p),
            Err(u) => out.unmapped.push(u),
        },
        Ast::Or(..) => out.unmapped.push(Unmapped::Disjunction),
        Ast::Implies(..) => out.unmapped.push(Unmapped::Implication),
        Ast::Not(..) => out.unmapped.push(Unmapped::Negation),
        _ => out.unmapped.push(Unmapped::NotAProposition),
    }
}

fn lower_cmp(op: &str, l: &Ast, r: &Ast) -> Result<Prop, Unmapped> {
    if op == "!=" {
        return Err(Unmapped::NotEqual);
    }
    let le = linear(l)?;
    let re = linear(r)?;
    Ok(match op {
        "==" => Prop::new(le, Rel::Eq, re),
        "<=" => Prop::new(le, Rel::Le, re),
        "<" => Prop::new(le, Rel::Lt, re),
        ">=" => Prop::new(re, Rel::Le, le),
        ">" => Prop::new(re, Rel::Lt, le),
        _ => unreachable!("parser only produces comparison operators"),
    })
}

/// An integer literal, if `a` is one. Decimals and exponents are not.
fn numeral(a: &Ast) -> Option<&str> {
    match a {
        Ast::Num(s) => Some(s),
        Ast::Neg(inner) => numeral(inner),
        _ => None,
    }
}

fn linear(a: &Ast) -> Result<Expr, Unmapped> {
    match a {
        Ast::Num(raw) => raw
            .parse::<i64>()
            .map(Expr::int)
            .map_err(|_| Unmapped::NonIntegerConstant(raw.clone())),
        Ast::Var(name) => Ok(Expr::var(name.replace('.', "_"))),
        Ast::Neg(x) => Ok(Expr::neg(linear(x)?)),
        Ast::Bin('+', l, r) => Ok(Expr::add(linear(l)?, linear(r)?)),
        Ast::Bin('-', l, r) => Ok(Expr::sub(linear(l)?, linear(r)?)),
        Ast::Bin('*', l, r) => {
            if let Some(raw) = numeral(l) {
                let c = int_of(raw)?;
                scale(linear(r)?, c)
            } else if let Some(raw) = numeral(r) {
                let c = int_of(raw)?;
                scale(linear(l)?, c)
            } else {
                Err(Unmapped::NonLinearProduct)
            }
        }
        Ast::Bin('/', _, r) => {
            if numeral(r).is_some() {
                Err(Unmapped::RationalCoefficient)
            } else {
                Err(Unmapped::DivisionByVariable)
            }
        }
        Ast::Call(name, _) => Err(Unmapped::UninterpretedCall(name.clone())),
        _ => Err(Unmapped::NotAProposition),
    }
}

fn int_of(raw: &str) -> Result<i64, Unmapped> {
    raw.parse::<i64>()
        .map_err(|_| Unmapped::NonIntegerConstant(raw.to_string()))
}

/// `c * e` for an integer literal `c`, as repeated addition.
fn scale(e: Expr, c: i64) -> Result<Expr, Unmapped> {
    if c.unsigned_abs() > MAX_COEFFICIENT as u64 {
        return Err(Unmapped::LargeCoefficient(c));
    }
    let mut acc: Option<Expr> = None;
    for _ in 0..c.unsigned_abs() {
        acc = Some(match acc {
            None => e.clone(),
            Some(a) => Expr::add(a, e.clone()),
        });
    }
    let pos = acc.unwrap_or_else(|| Expr::int(0));
    Ok(if c < 0 { Expr::neg(pos) } else { pos })
}
