//! Proving contracts.
//!
//! The pipeline for one goal `premises ⊢ goal`:
//!
//! 1. Size-guard the obligation ([`crate::limits`]).
//! 2. Decide whether the goal is entailed ([`crate::decide::entails`]).
//!    It is the decision procedure: if it says "no", we stop.
//! 3. Search for a Farkas certificate ([`find_certificate`]): first with small
//!    multipliers (up to [`MAX_MULTIPLIER`]), then with an exact LP that
//!    finds multipliers of any size ([`crate::lp`]). A miss is reported as
//!    [`ProveError::NoCertificate`].
//! 4. Re-check the certificate with [`check_certificate`], which does not use
//!    the solver, before returning it.

use crate::certificate::{check_certificate, Certificate, CheckError, CERT_FORMAT_VERSION};
use crate::decide::entails;
use crate::limits::{MAX_CONSTANT, MAX_MULTIPLIER, MAX_PREMISES, MAX_SEARCH_STEPS, MAX_VARIABLES};
use crate::lp::find_farkas_multipliers;
use crate::rows::{negated_goal_row, premise_row, split_goal, Row};
use std::collections::BTreeSet;
use std::fmt;
use tpt_mathlib_core::{Expr, Prop, Theorem};

/// Why a proof obligation was not discharged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProveError {
    /// The obligation is larger than the size guards allow.
    TooLarge {
        what: &'static str,
        limit: u64,
        actual: u64,
    },
    /// The solver reports that the premises do not entail the goal.
    NotEntailed { goal: String },
    /// The goal is entailed, but no certificate exists within the multiplier bound.
    NoCertificate { goal: String, max_multiplier: i64 },
    /// The certificate search found a witness that the checker rejects.
    /// This indicates a bug and should never happen.
    CheckerRejected { goal: String, reason: CheckError },
    /// The solver and the certificate search disagree (solver says entailed,
    /// but the search produced an invalid witness). Reported as an internal error.
    Internal { goal: String },
}

impl fmt::Display for ProveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProveError::TooLarge {
                what,
                limit,
                actual,
            } => write!(f, "{what} is {actual}, over the limit of {limit}"),
            ProveError::NotEntailed { goal } => write!(f, "goal `{goal}` is not entailed"),
            ProveError::NoCertificate {
                goal,
                max_multiplier,
            } => write!(
                f,
                "goal `{goal}` is entailed but no certificate exists with multipliers up to {max_multiplier}"
            ),
            ProveError::CheckerRejected { goal, reason } => {
                write!(f, "certificate for `{goal}` rejected by checker: {reason}")
            }
            ProveError::Internal { goal } => write!(f, "internal error proving `{goal}`"),
        }
    }
}

impl std::error::Error for ProveError {}

/// A theorem whose every `ensures` clause has been proved and checked.
///
/// Fields are private and the only constructor is [`verify_theorem`], so a
/// value of this type is evidence that the proof pipeline ran. Code
/// generators accept this type rather than a raw [`Theorem`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedTheorem {
    theorem: Theorem,
    certificates: Vec<Certificate>,
}

impl VerifiedTheorem {
    pub fn theorem(&self) -> &Theorem {
        &self.theorem
    }

    pub fn certificates(&self) -> &[Certificate] {
        &self.certificates
    }
}

/// Prove every `ensures` clause of `theorem` from its `requires` clauses.
pub fn verify_theorem(theorem: &Theorem) -> Result<VerifiedTheorem, ProveError> {
    let mut certificates = Vec::new();
    for goal in &theorem.contract.ensures {
        certificates.extend(prove_goal(&theorem.contract.requires, goal)?);
    }
    Ok(VerifiedTheorem {
        theorem: theorem.clone(),
        certificates,
    })
}

/// Verify a theorem against certificates supplied from outside the solver's
/// search (for example, proposed by an LLM).
///
/// Nothing supplied is trusted. For every `ensures` clause (split as usual),
/// there must be a certificate with the same premises and goal that:
///
/// 1. passes [`check_certificate`], the solver-free checker, and
/// 2. agrees with the entailment decision ([`crate::decide::entails`]) that
///    the goal is entailed.
///
/// Extra certificates are ignored. Any failure rejects the whole theorem.
pub fn verify_with_certificates(
    theorem: &Theorem,
    supplied: &[Certificate],
) -> Result<VerifiedTheorem, ProveError> {
    let requires = &theorem.contract.requires;
    let mut certificates = Vec::new();
    for goal in &theorem.contract.ensures {
        guard(requires, goal)?;
        for g in split_goal(goal) {
            let cert = supplied
                .iter()
                .find(|c| c.goal == g && c.premises == *requires)
                .ok_or_else(|| ProveError::NoCertificate {
                    goal: g.to_string(),
                    max_multiplier: MAX_MULTIPLIER,
                })?;
            check_certificate(cert).map_err(|reason| ProveError::CheckerRejected {
                goal: g.to_string(),
                reason,
            })?;
            if !entails(requires, &g) {
                return Err(ProveError::NotEntailed {
                    goal: g.to_string(),
                });
            }
            certificates.push(cert.clone());
        }
    }
    Ok(VerifiedTheorem {
        theorem: theorem.clone(),
        certificates,
    })
}

/// Prove one goal from a conjunction of premises. Equality goals yield two
/// certificates; every other goal yields one.
pub fn prove_goal(premises: &[Prop], goal: &Prop) -> Result<Vec<Certificate>, ProveError> {
    guard(premises, goal)?;
    let mut out = Vec::new();
    for g in split_goal(goal) {
        if !entails(premises, &g) {
            return Err(ProveError::NotEntailed {
                goal: g.to_string(),
            });
        }

        let multipliers =
            find_certificate(premises, &g)?.ok_or_else(|| ProveError::NoCertificate {
                goal: g.to_string(),
                max_multiplier: MAX_MULTIPLIER,
            })?;
        let cert = Certificate {
            format_version: CERT_FORMAT_VERSION,
            premises: premises.to_vec(),
            goal: g.clone(),
            multipliers,
        };
        check_certificate(&cert).map_err(|reason| ProveError::CheckerRejected {
            goal: g.to_string(),
            reason,
        })?;
        out.push(cert);
    }
    Ok(out)
}

/// Size guards for one obligation.
fn guard(premises: &[Prop], goal: &Prop) -> Result<(), ProveError> {
    if premises.len() > MAX_PREMISES {
        return Err(ProveError::TooLarge {
            what: "number of hypotheses",
            limit: MAX_PREMISES as u64,
            actual: premises.len() as u64,
        });
    }
    let mut vars: BTreeSet<String> = goal.variables();
    for p in premises {
        vars.extend(p.variables());
    }
    if vars.len() > MAX_VARIABLES {
        return Err(ProveError::TooLarge {
            what: "number of variables",
            limit: MAX_VARIABLES as u64,
            actual: vars.len() as u64,
        });
    }
    for p in premises.iter().chain(std::iter::once(goal)) {
        for e in [&p.lhs, &p.rhs] {
            let bound = coefficient_bound(e);
            if bound > u128::from(MAX_CONSTANT.unsigned_abs()) {
                return Err(ProveError::TooLarge {
                    what: "coefficient magnitude",
                    limit: MAX_CONSTANT.unsigned_abs(),
                    actual: u64::try_from(bound).unwrap_or(u64::MAX),
                });
            }
        }
    }
    Ok(())
}

/// An upper bound on the magnitude of any coefficient or constant the affine
/// form of `e` can produce. Sums add the bounds and products multiply them,
/// so nested scalings cannot overflow the solver's `i64` coefficients unnoticed.
/// Saturates rather than wrapping.
fn coefficient_bound(e: &Expr) -> u128 {
    match e {
        Expr::Var { .. } => 1,
        Expr::Int { value } => u128::from(value.unsigned_abs()),
        Expr::Add { lhs, rhs } | Expr::Sub { lhs, rhs } => {
            coefficient_bound(lhs).saturating_add(coefficient_bound(rhs))
        }
        Expr::Neg { arg } => coefficient_bound(arg),
        Expr::Scale { factor, arg } => {
            u128::from(factor.unsigned_abs()).saturating_mul(coefficient_bound(arg))
        }
    }
}

/// Search for Farkas multipliers for one inequality goal.
///
/// Two stages:
///
/// 1. Enumerate multipliers in `[-MAX_MULTIPLIER, MAX_MULTIPLIER]`, when that
///    search space is within [`MAX_SEARCH_STEPS`]. This yields the smallest
///    witness it can find.
/// 2. If the enumeration finds nothing, or the space is too large to enumerate,
///    solve for the multipliers exactly with the LP in [`crate::lp`]. This
///    reaches multipliers of any size (for example `5x <= 25` from `x <= 5`).
///
/// Returns `Ok(None)` if neither stage finds a witness. Every witness is
/// re-checked by [`check_certificate`] before it is accepted.
pub fn find_certificate(premises: &[Prop], goal: &Prop) -> Result<Option<Vec<i64>>, ProveError> {
    let mut rows: Vec<Row> = premises.iter().map(premise_row).collect();
    let neg = negated_goal_row(goal).ok_or_else(|| ProveError::Internal {
        goal: goal.to_string(),
    })?;
    rows.push(neg);

    // Each row's multiplier ranges over [lo, MAX_MULTIPLIER]; equality rows may be negative.
    let ranges: Vec<(i64, i64)> = rows
        .iter()
        .map(|r| {
            if r.is_eq {
                (-MAX_MULTIPLIER, MAX_MULTIPLIER)
            } else {
                (0, MAX_MULTIPLIER)
            }
        })
        .collect();
    let total: u64 = ranges
        .iter()
        .map(|(lo, hi)| (hi - lo + 1) as u64)
        .try_fold(1u64, |acc, n| acc.checked_mul(n))
        .unwrap_or(u64::MAX);

    if total <= MAX_SEARCH_STEPS {
        let mut m: Vec<i64> = ranges.iter().map(|(lo, _)| *lo).collect();
        loop {
            if is_witness(&rows, &m) {
                return Ok(Some(m));
            }
            // Odometer increment.
            let mut i = 0;
            loop {
                if i == m.len() {
                    return Ok(find_farkas_multipliers(&rows));
                }
                if m[i] < ranges[i].1 {
                    m[i] += 1;
                    break;
                }
                m[i] = ranges[i].0;
                i += 1;
            }
        }
    }

    Ok(find_farkas_multipliers(&rows))
}

/// True when `sum m_i rows_i` has no variables and a negative constant.
fn is_witness(rows: &[Row], m: &[i64]) -> bool {
    let mults: Vec<i128> = m.iter().map(|x| i128::from(*x)).collect();
    let (coeffs, constant) = crate::rows::weighted_sum(rows, &mults);
    coeffs.is_empty() && constant < 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use tpt_mathlib_core::Rel;

    fn v(n: &str) -> Expr {
        Expr::var(n)
    }

    #[test]
    fn coefficient_bound_adds_sums_and_multiplies_scales() {
        // |3| + |-9| = 12
        let e = Expr::sub(Expr::int(3), Expr::neg(Expr::int(-9)));
        assert_eq!(coefficient_bound(&e), 12);
        // 2^40 * 2^40 is past MAX_CONSTANT once multiplied out.
        let big = Expr::scale(1 << 40, Expr::scale(1 << 40, v("a")));
        assert!(coefficient_bound(&big) > u128::from(MAX_CONSTANT.unsigned_abs()));
    }

    #[test]
    fn spine_goal_has_unit_certificate() {
        let premises = vec![
            Prop::new(v("a"), Rel::Le, v("c")),
            Prop::new(v("b"), Rel::Le, v("d")),
        ];
        let goal = Prop::new(
            Expr::add(v("a"), v("b")),
            Rel::Le,
            Expr::add(v("c"), v("d")),
        );
        let m = find_certificate(&premises, &goal).unwrap().unwrap();
        assert_eq!(m, vec![1, 1, 1]);
    }
}

#[cfg(test)]
mod scale_tests {
    use super::*;
    use tpt_mathlib_core::Rel;

    fn v(n: &str) -> Expr {
        Expr::var(n)
    }

    #[test]
    fn scaled_goal_within_multiplier_bound_is_proven() {
        // 2a <= 2c follows from a <= c with multiplier 2.
        let premises = vec![Prop::new(v("a"), Rel::Le, v("c"))];
        let goal = Prop::new(Expr::scale(2, v("a")), Rel::Le, Expr::scale(2, v("c")));
        assert!(entails(&premises, &goal));
        let certs = prove_goal(&premises, &goal).expect("should be proven");
        assert_eq!(certs.len(), 1);
    }

    #[test]
    fn scaled_goal_needing_multiplier_four_is_proven() {
        // 4x <= 20 follows from x <= 5 with multiplier 4, the largest in the bound.
        let premises = vec![Prop::new(v("x"), Rel::Le, Expr::int(5))];
        let goal = Prop::new(Expr::scale(4, v("x")), Rel::Le, Expr::int(20));
        assert!(entails(&premises, &goal));
        assert!(prove_goal(&premises, &goal).is_ok());
    }

    #[test]
    fn scaled_goal_past_the_enumeration_bound_is_proven_by_lp() {
        // 5x <= 25 needs multiplier 5, past MAX_MULTIPLIER, so enumeration misses
        // it. The LP fallback finds it, and the checker re-verifies the result.
        let premises = vec![Prop::new(v("x"), Rel::Le, Expr::int(5))];
        let goal = Prop::new(Expr::scale(5, v("x")), Rel::Le, Expr::int(25));
        assert!(entails(&premises, &goal));
        let certs = prove_goal(&premises, &goal).expect("LP fallback should prove it");
        assert_eq!(certs[0].multipliers, vec![5, 1]);
        assert!(check_certificate(&certs[0]).is_ok());
    }

    #[test]
    fn unentailed_scaled_goal_still_has_no_certificate() {
        // 5x <= 24 does not follow from x <= 5 (x = 5 is a counterexample).
        let premises = vec![Prop::new(v("x"), Rel::Le, Expr::int(5))];
        let goal = Prop::new(Expr::scale(5, v("x")), Rel::Le, Expr::int(24));
        assert!(!entails(&premises, &goal));
        assert!(find_certificate(&premises, &goal).unwrap().is_none());
    }

    #[test]
    fn nested_scales_past_the_coefficient_bound_are_refused() {
        let premises = vec![Prop::new(v("a"), Rel::Le, v("c"))];
        let goal = Prop::new(
            Expr::scale(1 << 40, Expr::scale(1 << 40, v("a"))),
            Rel::Le,
            v("c"),
        );
        assert!(matches!(
            prove_goal(&premises, &goal),
            Err(ProveError::TooLarge { .. })
        ));
    }

    #[test]
    fn zero_scale_is_the_zero_form() {
        // 0 * a <= 1 is always true; the affine form must have no variable terms.
        let premises: Vec<Prop> = vec![];
        let goal = Prop::new(Expr::scale(0, v("a")), Rel::Le, Expr::int(1));
        assert!(entails(&premises, &goal));
    }
}
