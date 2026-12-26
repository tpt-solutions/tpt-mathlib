//! Bounded counterexample search for goals that are not implied.
//!
//! When the solver says a goal is not entailed, this looks for a concrete
//! integer assignment that satisfies every `requires` clause and breaks an
//! `ensures` clause. It enumerates a small box, so it is a debugging aid and
//! not a decision procedure. "None found" does not mean the goal holds.

use tpt_mathlib_core::{Prop, Rel, Theorem};

/// Values tried for each variable: `-BOUND..=BOUND`.
pub const BOUND: i64 = 4;

/// Above this many variables the box is too large to enumerate quickly.
pub const MAX_VARS: usize = 4;

fn holds(p: &Prop, env: &impl Fn(&str) -> Option<i64>) -> Option<bool> {
    let l = p.lhs.eval(env)?;
    let r = p.rhs.eval(env)?;
    Some(match p.rel {
        Rel::Le => l <= r,
        Rel::Lt => l < r,
        Rel::Eq => l == r,
    })
}

/// A counterexample to `theorem`, as `(variable, value)` pairs in name order,
/// together with the `ensures` clause it breaks. `None` if nothing in the box
/// breaks a clause while satisfying every requirement.
pub fn find(theorem: &Theorem) -> Option<(Vec<(String, i64)>, Prop)> {
    let mut vars = std::collections::BTreeSet::new();
    for p in theorem
        .contract
        .requires
        .iter()
        .chain(theorem.contract.ensures.iter())
    {
        vars.extend(p.variables());
    }
    let names: Vec<String> = vars.into_iter().collect();
    if names.len() > MAX_VARS {
        return None;
    }
    let width = (2 * BOUND + 1) as u64;
    let total = width.checked_pow(names.len() as u32)?;
    for index in 0..total {
        let mut rest = index;
        let mut values = Vec::with_capacity(names.len());
        for _ in &names {
            values.push((rest % width) as i64 - BOUND);
            rest /= width;
        }
        let assignment: Vec<(String, i64)> = names.iter().cloned().zip(values).collect();
        let env = |n: &str| {
            assignment
                .iter()
                .find(|(name, _)| name == n)
                .map(|(_, v)| *v)
        };
        let requires_hold = theorem
            .contract
            .requires
            .iter()
            .all(|p| holds(p, &env) == Some(true));
        if !requires_hold {
            continue;
        }
        for goal in &theorem.contract.ensures {
            if holds(goal, &env) == Some(false) {
                return Some((assignment, goal.clone()));
            }
        }
    }
    None
}

/// A one-line description, e.g. `a = 0, b = 1, c = 0`, or `None`.
pub fn describe(theorem: &Theorem) -> Option<String> {
    let (assignment, goal) = find(theorem)?;
    let values: Vec<String> = assignment
        .iter()
        .map(|(n, v)| format!("{n} = {v}"))
        .collect();
    Some(format!("{} violates {goal}", values.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tpt_mathlib_core::{Contract, Expr};

    #[test]
    fn finds_the_gap_in_a_false_claim() {
        // a <= c does not imply a + b <= c: take b = 1, a = c = 0.
        let t = Theorem::new(
            "gap",
            Contract {
                requires: vec![Prop::new(Expr::var("a"), Rel::Le, Expr::var("c"))],
                ensures: vec![Prop::new(
                    Expr::add(Expr::var("a"), Expr::var("b")),
                    Rel::Le,
                    Expr::var("c"),
                )],
            },
        );
        let (assignment, _) = find(&t).expect("a counterexample exists");
        let env = |n: &str| assignment.iter().find(|(x, _)| x == n).map(|(_, v)| *v);
        // The assignment must satisfy the requirement and break the goal.
        assert!(holds(&t.contract.requires[0], &env) == Some(true));
        assert!(holds(&t.contract.ensures[0], &env) == Some(false));
    }

    #[test]
    fn a_true_theorem_has_no_counterexample() {
        let t = Theorem::new(
            "spine",
            Contract {
                requires: vec![
                    Prop::new(Expr::var("a"), Rel::Le, Expr::var("c")),
                    Prop::new(Expr::var("b"), Rel::Le, Expr::var("d")),
                ],
                ensures: vec![Prop::new(
                    Expr::add(Expr::var("a"), Expr::var("b")),
                    Rel::Le,
                    Expr::add(Expr::var("c"), Expr::var("d")),
                )],
            },
        );
        assert!(find(&t).is_none());
    }

    #[test]
    fn too_many_variables_is_skipped() {
        let vars: Vec<Expr> = (0..=MAX_VARS).map(|i| Expr::var(format!("v{i}"))).collect();
        let sum = vars
            .iter()
            .skip(1)
            .fold(vars[0].clone(), |acc, v| Expr::add(acc, v.clone()));
        let t = Theorem::new(
            "wide",
            Contract {
                requires: vec![],
                ensures: vec![Prop::new(sum, Rel::Le, Expr::int(-100))],
            },
        );
        assert!(find(&t).is_none());
    }
}
