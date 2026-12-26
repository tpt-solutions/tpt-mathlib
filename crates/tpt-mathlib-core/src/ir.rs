//! The canonical IR: `Theorem`, `Definition`, `Contract { requires, ensures }`
//! and the linear-arithmetic expression AST.
//!
//! The expression language is deliberately small: integer constants,
//! variables, `+`, binary `-` and unary `-`. Because there is no
//! multiplication of two non-constant terms, every expression is linear by
//! construction. Propositions compare two expressions with `≤`, `<` or `=`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;

/// Version of the JSON schema emitted and accepted by this crate.
pub const SCHEMA_VERSION: u32 = 1;

/// A linear expression: integer constants, variables over the rationals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Expr {
    /// A named variable, e.g. `a`.
    Var { name: String },
    /// An integer constant, e.g. `3`.
    Int { value: i64 },
    /// `lhs + rhs`.
    Add { lhs: Box<Expr>, rhs: Box<Expr> },
    /// `lhs - rhs`.
    Sub { lhs: Box<Expr>, rhs: Box<Expr> },
    /// `-arg`.
    Neg { arg: Box<Expr> },
    /// `factor * arg`, where `factor` is an integer constant. Only a constant
    /// may multiply, so the expression stays linear.
    Scale { factor: i64, arg: Box<Expr> },
}

#[allow(clippy::should_implement_trait)] // constructors mirror the enum variants
impl Expr {
    pub fn var(name: impl Into<String>) -> Expr {
        Expr::Var { name: name.into() }
    }

    pub fn int(value: i64) -> Expr {
        Expr::Int { value }
    }

    pub fn add(lhs: Expr, rhs: Expr) -> Expr {
        Expr::Add {
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        }
    }

    pub fn sub(lhs: Expr, rhs: Expr) -> Expr {
        Expr::Sub {
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        }
    }

    pub fn neg(arg: Expr) -> Expr {
        Expr::Neg { arg: Box::new(arg) }
    }

    /// `factor * arg` for an integer constant `factor`.
    pub fn scale(factor: i64, arg: Expr) -> Expr {
        Expr::Scale {
            factor,
            arg: Box::new(arg),
        }
    }

    /// Every variable mentioned in the expression.
    pub fn variables(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        self.collect_variables(&mut out);
        out
    }

    fn collect_variables(&self, out: &mut BTreeSet<String>) {
        match self {
            Expr::Var { name } => {
                out.insert(name.clone());
            }
            Expr::Int { .. } => {}
            Expr::Add { lhs, rhs } | Expr::Sub { lhs, rhs } => {
                lhs.collect_variables(out);
                rhs.collect_variables(out);
            }
            Expr::Neg { arg } | Expr::Scale { arg, .. } => arg.collect_variables(out),
        }
    }

    /// Evaluate under an assignment. Returns `None` if a variable is unbound
    /// or an intermediate value overflows `i64`.
    pub fn eval(&self, env: &impl Fn(&str) -> Option<i64>) -> Option<i64> {
        match self {
            Expr::Var { name } => env(name),
            Expr::Int { value } => Some(*value),
            Expr::Add { lhs, rhs } => lhs.eval(env)?.checked_add(rhs.eval(env)?),
            Expr::Sub { lhs, rhs } => lhs.eval(env)?.checked_sub(rhs.eval(env)?),
            Expr::Neg { arg } => arg.eval(env)?.checked_neg(),
            Expr::Scale { factor, arg } => factor.checked_mul(arg.eval(env)?),
        }
    }

    /// Nesting depth, used to bound recursion on untrusted input.
    pub fn depth(&self) -> usize {
        match self {
            Expr::Var { .. } | Expr::Int { .. } => 1,
            Expr::Add { lhs, rhs } | Expr::Sub { lhs, rhs } => 1 + lhs.depth().max(rhs.depth()),
            Expr::Neg { arg } | Expr::Scale { arg, .. } => 1 + arg.depth(),
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Var { name } => write!(f, "{name}"),
            Expr::Int { value } => write!(f, "{value}"),
            Expr::Add { lhs, rhs } => write!(f, "({lhs} + {rhs})"),
            Expr::Sub { lhs, rhs } => write!(f, "({lhs} - {rhs})"),
            Expr::Neg { arg } => write!(f, "(-{arg})"),
            Expr::Scale { factor, arg } => write!(f, "({factor} * {arg})"),
        }
    }
}

/// Comparison relation between two expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rel {
    /// `≤`
    Le,
    /// `<`
    Lt,
    /// `=`
    Eq,
}

impl Rel {
    pub fn symbol(self) -> &'static str {
        match self {
            Rel::Le => "≤",
            Rel::Lt => "<",
            Rel::Eq => "=",
        }
    }

    /// Evaluate the relation on two concrete values.
    pub fn holds(self, lhs: i64, rhs: i64) -> bool {
        match self {
            Rel::Le => lhs <= rhs,
            Rel::Lt => lhs < rhs,
            Rel::Eq => lhs == rhs,
        }
    }
}

/// An atomic proposition `lhs rel rhs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prop {
    pub lhs: Expr,
    pub rel: Rel,
    pub rhs: Expr,
}

impl Prop {
    pub fn new(lhs: Expr, rel: Rel, rhs: Expr) -> Prop {
        Prop { lhs, rel, rhs }
    }

    pub fn variables(&self) -> BTreeSet<String> {
        let mut out = self.lhs.variables();
        out.extend(self.rhs.variables());
        out
    }

    /// Evaluate the proposition under an assignment (`None` if unbound/overflow).
    pub fn eval(&self, env: &impl Fn(&str) -> Option<i64>) -> Option<bool> {
        Some(self.rel.holds(self.lhs.eval(env)?, self.rhs.eval(env)?))
    }
}

impl fmt::Display for Prop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.lhs, self.rel.symbol(), self.rhs)
    }
}

/// Pre- and post-conditions. Each list is a conjunction.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contract {
    #[serde(default)]
    pub requires: Vec<Prop>,
    #[serde(default)]
    pub ensures: Vec<Prop>,
}

/// A named theorem with its contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Theorem {
    pub name: String,
    /// Optional human-readable statement, used for search and display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Names of other theorems this one relies on (dependency-graph edges).
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub contract: Contract,
}

impl Theorem {
    pub fn new(name: impl Into<String>, contract: Contract) -> Theorem {
        Theorem {
            name: name.into(),
            statement: None,
            tags: Vec::new(),
            depends_on: Vec::new(),
            contract,
        }
    }

    /// All variables appearing in the contract, sorted.
    pub fn variables(&self) -> BTreeSet<String> {
        self.contract
            .requires
            .iter()
            .chain(self.contract.ensures.iter())
            .flat_map(|p| p.variables())
            .collect()
    }
}

/// A named, non-recursive definition `name(params) := body`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Definition {
    pub name: String,
    #[serde(default)]
    pub params: Vec<String>,
    pub body: Expr,
}

/// A whole exported document: the unit read and written as JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Export {
    pub schema_version: u32,
    #[serde(default)]
    pub theorems: Vec<Theorem>,
    #[serde(default)]
    pub definitions: Vec<Definition>,
}

impl Export {
    pub fn new(theorems: Vec<Theorem>, definitions: Vec<Definition>) -> Export {
        Export {
            schema_version: SCHEMA_VERSION,
            theorems,
            definitions,
        }
    }

    pub fn theorem(&self, name: &str) -> Option<&Theorem> {
        self.theorems.iter().find(|t| t.name == name)
    }
}
