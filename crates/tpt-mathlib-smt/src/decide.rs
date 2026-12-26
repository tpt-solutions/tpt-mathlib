//! Entailment decision: does `premises` entail `goal` over the integers?
//!
//! This replaces the tpt-telos Fourier-Motzkin verifier, so the crate no
//! longer depends on a sibling checkout. The decision is:
//!
//! * Strict inequalities are tightened over the integers (`l < r` becomes
//!   `r - l - 1 >= 0`), and the negated goal is written as one more row.
//! * The system `rows >= 0` (equalities `== 0`) is infeasible over the
//!   rationals exactly when a Farkas witness exists. [`crate::lp`] finds one
//!   with exact simplex arithmetic.
//!
//! Rational infeasibility implies integer infeasibility, so a "yes" is sound
//! for the integers. The converse does not hold: some integer-only entailments
//! are not rational ones, and those are answered "no". That is the fail-closed
//! direction. A "yes" is not trusted on its own: [`crate::prove`] turns it into
//! a witness that [`crate::check_certificate`] re-verifies without this module.
//! If the exact arithmetic would overflow, the answer is also "no".

use crate::lp::find_farkas_multipliers;
use crate::rows::{negated_goal_row, premise_row, split_goal, Row};
use tpt_mathlib_core::Prop;

/// Whether `premises` entail `goal` over the integers. Equality goals must be
/// entailed on both sides.
pub fn entails(premises: &[Prop], goal: &Prop) -> bool {
    split_goal(goal)
        .iter()
        .all(|g| entails_inequality(premises, g))
}

fn entails_inequality(premises: &[Prop], goal: &Prop) -> bool {
    let mut rows: Vec<Row> = premises.iter().map(premise_row).collect();
    match negated_goal_row(goal) {
        Some(neg) => rows.push(neg),
        // `split_goal` has removed equalities, so this is unreachable in practice.
        None => return false,
    }
    find_farkas_multipliers(&rows).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tpt_mathlib_core::{Expr, Rel};

    fn v(n: &str) -> Expr {
        Expr::var(n)
    }

    #[test]
    fn spine_goal_is_entailed() {
        let premises = vec![
            Prop::new(v("a"), Rel::Le, v("c")),
            Prop::new(v("b"), Rel::Le, v("d")),
        ];
        let goal = Prop::new(
            Expr::add(v("a"), v("b")),
            Rel::Le,
            Expr::add(v("c"), v("d")),
        );
        assert!(entails(&premises, &goal));
    }

    #[test]
    fn non_implied_goal_is_not_entailed() {
        let premises = vec![Prop::new(v("x"), Rel::Le, Expr::int(5))];
        let goal = Prop::new(v("x"), Rel::Le, Expr::int(4));
        assert!(!entails(&premises, &goal));
    }

    #[test]
    fn integer_tightening_is_used() {
        // x > 0 entails x >= 1 only over the integers.
        let premises = vec![Prop::new(Expr::int(0), Rel::Lt, v("x"))];
        let goal = Prop::new(Expr::int(1), Rel::Le, v("x"));
        assert!(entails(&premises, &goal));
    }

    #[test]
    fn equality_goal_needs_both_sides() {
        let premises = vec![Prop::new(v("a"), Rel::Eq, v("b"))];
        assert!(entails(&premises, &Prop::new(v("a"), Rel::Eq, v("b"))));
        assert!(!entails(
            &premises,
            &Prop::new(v("a"), Rel::Eq, Expr::int(0))
        ));
    }

    #[test]
    fn contradictory_premises_entail_anything() {
        let premises = vec![
            Prop::new(v("x"), Rel::Le, Expr::int(0)),
            Prop::new(Expr::int(1), Rel::Le, v("x")),
        ];
        assert!(entails(
            &premises,
            &Prop::new(v("y"), Rel::Le, Expr::int(-99))
        ));
    }
}
