//! Linear rows over the core IR, computed without any solver.
//!
//! Both the certificate *search* and the independent certificate *checker*
//! use this module, and neither depends on the decision procedure. A [`Row`] is
//! `sum(coeff[v] * v) + constant`, required to be `>= 0`, `> 0` (when
//! `strict`), or `== 0` (when `is_eq`). Variables range over the rationals, so
//! strict inequalities are kept strict rather than tightened. Arithmetic is in
//! `i128`, so the inputs (which are bounded by [`crate::limits::MAX_CONSTANT`])
//! cannot overflow it.

use std::collections::BTreeMap;
use tpt_mathlib_core::{Expr, Prop, Rel};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub coeffs: BTreeMap<String, i128>,
    pub constant: i128,
    /// `true` for an equality row (`== 0`).
    pub is_eq: bool,
    /// `true` for a strict inequality (`> 0`). Ignored when `is_eq`.
    pub strict: bool,
}

/// Affine form of an expression: (coefficients, constant).
fn affine(e: &Expr) -> (BTreeMap<String, i128>, i128) {
    match e {
        Expr::Var { name } => {
            let mut m = BTreeMap::new();
            m.insert(name.clone(), 1);
            (m, 0)
        }
        Expr::Int { value } => (BTreeMap::new(), i128::from(*value)),
        Expr::Add { lhs, rhs } => combine(affine(lhs), affine(rhs), 1),
        Expr::Sub { lhs, rhs } => combine(affine(lhs), affine(rhs), -1),
        Expr::Neg { arg } => {
            let (c, k) = affine(arg);
            combine((BTreeMap::new(), 0), (c, k), -1)
        }
        Expr::Scale { factor, arg } => {
            let (c, k) = affine(arg);
            let f = i128::from(*factor);
            let mut coeffs: BTreeMap<String, i128> =
                c.into_iter().map(|(v, x)| (v, x * f)).collect();
            coeffs.retain(|_, x| *x != 0);
            (coeffs, k * f)
        }
    }
}

/// `a + sign * b`.
fn combine(
    a: (BTreeMap<String, i128>, i128),
    b: (BTreeMap<String, i128>, i128),
    sign: i128,
) -> (BTreeMap<String, i128>, i128) {
    let (mut coeffs, ka) = a;
    for (v, c) in b.0 {
        *coeffs.entry(v).or_insert(0) += sign * c;
    }
    coeffs.retain(|_, c| *c != 0);
    (coeffs, ka + sign * b.1)
}

/// `lhs - rhs` as an affine form.
fn diff(lhs: &Expr, rhs: &Expr) -> (BTreeMap<String, i128>, i128) {
    combine(affine(lhs), affine(rhs), -1)
}

/// The row a hypothesis contributes.
pub fn premise_row(p: &Prop) -> Row {
    match p.rel {
        // rhs - lhs >= 0
        Rel::Le => row_of(diff(&p.rhs, &p.lhs), false, false),
        // rhs - lhs > 0
        Rel::Lt => row_of(diff(&p.rhs, &p.lhs), false, true),
        // lhs - rhs == 0
        Rel::Eq => row_of(diff(&p.lhs, &p.rhs), true, false),
    }
}

/// The row for the *negation* of a goal that is `Le` or `Lt`.
///
/// * not (lhs <= rhs)  <=>  lhs - rhs > 0.
/// * not (lhs <  rhs)  <=>  lhs - rhs >= 0.
///
/// Returns `None` for `Eq`, which must be split into two inequalities first.
pub fn negated_goal_row(goal: &Prop) -> Option<Row> {
    match goal.rel {
        Rel::Le => Some(row_of(diff(&goal.lhs, &goal.rhs), false, true)),
        Rel::Lt => Some(row_of(diff(&goal.lhs, &goal.rhs), false, false)),
        Rel::Eq => None,
    }
}

fn row_of((coeffs, constant): (BTreeMap<String, i128>, i128), is_eq: bool, strict: bool) -> Row {
    Row {
        coeffs,
        constant,
        is_eq,
        strict,
    }
}

/// Split a goal into inequalities whose conjunction is the goal.
/// `l = r` becomes `l <= r` and `r <= l`; other goals are returned unchanged.
pub fn split_goal(goal: &Prop) -> Vec<Prop> {
    match goal.rel {
        Rel::Eq => vec![
            Prop::new(goal.lhs.clone(), Rel::Le, goal.rhs.clone()),
            Prop::new(goal.rhs.clone(), Rel::Le, goal.lhs.clone()),
        ],
        _ => vec![goal.clone()],
    }
}

/// True when the multipliers prove the rows contradictory over the rationals.
///
/// `sum_i m_i * rows_i` must have no variables, and its constant `c` must be
/// negative. Alternatively `c` may be zero if some strict row has a positive
/// multiplier: then the sum is strictly positive yet identically zero.
/// Multipliers of inequality rows must already be non-negative.
pub fn refutes(rows: &[Row], multipliers: &[i128]) -> bool {
    let (coeffs, constant) = weighted_sum(rows, multipliers);
    if !coeffs.is_empty() {
        return false;
    }
    if constant < 0 {
        return true;
    }
    constant == 0
        && rows
            .iter()
            .zip(multipliers)
            .any(|(row, m)| row.strict && *m > 0)
}

/// Sum of `multipliers[i] * rows[i]`: returns the variable coefficients that
/// remain (non-zero only) and the constant.
pub fn weighted_sum(rows: &[Row], multipliers: &[i128]) -> (BTreeMap<String, i128>, i128) {
    let mut coeffs: BTreeMap<String, i128> = BTreeMap::new();
    let mut constant: i128 = 0;
    for (row, m) in rows.iter().zip(multipliers) {
        if *m == 0 {
            continue;
        }
        for (v, c) in &row.coeffs {
            *coeffs.entry(v.clone()).or_insert(0) += m * c;
        }
        constant += m * row.constant;
    }
    coeffs.retain(|_, c| *c != 0);
    (coeffs, constant)
}
