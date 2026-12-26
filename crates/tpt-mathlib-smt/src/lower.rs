//! Lowering from the core IR into `tpt-telos` constraints.
//!
//! Every constraint is written as `expression relation 0`, with the
//! relation `Ge` (`>= 0`) or `Eq` (`== 0`). Variables range over the
//! integers, so strict inequalities are tightened: `l < r` becomes
//! `r - l - 1 >= 0`.

use tpt_mathlib_core::{Expr, Prop, Rel};
use tpt_telos_ir::{Constraint, Linear, Relation};

/// Convert an expression into the solver's linear form.
pub fn linear(e: &Expr) -> Linear {
    match e {
        Expr::Var { name } => Linear::var(name),
        Expr::Int { value } => Linear::constant_only(*value),
        Expr::Add { lhs, rhs } => linear(lhs).add(&linear(rhs)),
        Expr::Sub { lhs, rhs } => linear(lhs).sub(&linear(rhs)),
        Expr::Neg { arg } => linear(arg).neg(),
        Expr::Scale { factor, arg } => scaled(&linear(arg), *factor),
    }
}

/// `factor * lin`. Callers bound `factor` and the coefficients first (see
/// `prove`), so these products fit in `i64`.
fn scaled(lin: &Linear, factor: i64) -> Linear {
    Linear {
        terms: lin
            .terms
            .iter()
            .map(|(v, c)| (v.clone(), c * factor))
            .filter(|(_, c)| *c != 0)
            .collect(),
        constant: lin.constant * factor,
        products: Vec::new(),
    }
}

/// Lower a proposition to a single constraint (`>= 0` or `== 0`).
pub fn constraint(p: &Prop) -> Constraint {
    let lhs = linear(&p.lhs);
    let rhs = linear(&p.rhs);
    match p.rel {
        // lhs <= rhs  <=>  rhs - lhs >= 0
        Rel::Le => Constraint(rhs.sub(&lhs), Relation::Ge),
        // lhs < rhs  <=>  rhs - lhs - 1 >= 0 (integers)
        Rel::Lt => Constraint(rhs.sub(&lhs).sub(&Linear::constant_only(1)), Relation::Ge),
        // lhs = rhs  <=>  lhs - rhs == 0
        Rel::Eq => Constraint(lhs.sub(&rhs), Relation::Eq),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_lowers_to_nonnegative_difference() {
        let p = Prop::new(Expr::var("a"), Rel::Le, Expr::var("c"));
        let Constraint(lin, rel) = constraint(&p);
        assert_eq!(rel, Relation::Ge);
        // c - a
        assert!(lin.terms.contains(&("c".to_string(), 1)));
        assert!(lin.terms.contains(&("a".to_string(), -1)));
        assert_eq!(lin.constant, 0);
    }

    #[test]
    fn lt_is_tightened_for_integers() {
        let p = Prop::new(Expr::var("a"), Rel::Lt, Expr::int(5));
        let Constraint(lin, _) = constraint(&p);
        // 5 - a - 1 = 4 - a
        assert_eq!(lin.constant, 4);
        assert!(lin.terms.contains(&("a".to_string(), -1)));
    }
}
