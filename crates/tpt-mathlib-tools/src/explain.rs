//! Human-readable derivations of proofs, for `tpt-mathlib explain`.
//!
//! The derivation is rendered from the same rows and multipliers the
//! independent checker uses, so the text describes the proof that was checked.
//! Each goal is shown as a contradiction: the hypotheses, weighted, plus the
//! negated goal, sum to a constant below zero.

use tpt_mathlib_core::{Prop, Theorem};
use tpt_mathlib_smt::certificate::Certificate;
use tpt_mathlib_smt::prove::{verify_theorem, ProveError};
use tpt_mathlib_smt::rows::{negated_goal_row, premise_row, refutes, weighted_sum, Row};

/// A linear row as text, e.g. `c - a ≥ 0` or `c - a > 0` when strict. Positive terms come first, then
/// negative ones, then the constant, so the row reads the way it is usually
/// written.
pub fn render_row(row: &Row) -> String {
    // (is_negative, body) for each term, in the order they are printed.
    let mut terms: Vec<(bool, String)> = row
        .coeffs
        .iter()
        .filter(|(_, c)| **c != 0)
        .map(|(var, c)| {
            let body = if c.abs() == 1 {
                var.clone()
            } else {
                format!("{}·{var}", c.abs())
            };
            (*c < 0, body)
        })
        .collect();
    terms.sort_by_key(|(negative, _)| *negative);
    if row.constant != 0 || terms.is_empty() {
        terms.push((row.constant < 0, row.constant.abs().to_string()));
    }

    let mut text = String::new();
    for (i, (negative, body)) in terms.iter().enumerate() {
        match (i, negative) {
            (0, false) => {}
            (0, true) => text.push('-'),
            (_, false) => text.push_str(" + "),
            (_, true) => text.push_str(" - "),
        }
        text.push_str(body);
    }
    text.push_str(if row.is_eq {
        " = 0"
    } else if row.strict {
        " > 0"
    } else {
        " ≥ 0"
    });
    text
}

/// The derivation of one certificate.
fn explain_certificate(cert: &Certificate) -> String {
    let goal: &Prop = &cert.goal;
    let mut rows: Vec<Row> = cert.premises.iter().map(premise_row).collect();
    let negated = negated_goal_row(goal).expect("certificate goals are inequalities");
    rows.push(negated.clone());

    let multipliers: Vec<i128> = cert.multipliers.iter().map(|m| i128::from(*m)).collect();
    let (coeffs, constant) = weighted_sum(&rows, &multipliers);

    let mut out = String::new();
    out.push_str(&format!("Why {goal} holds:\n"));
    out.push_str(&format!(
        "  Assume the opposite, that {goal} is false. That is the single fact\n  \
         {}  (a quantity that must be {}).\n",
        render_row(&negated),
        if negated.strict {
            "greater than zero"
        } else {
            "zero or more"
        }
    ));
    out.push_str("  Multiply each fact by its weight and add the results together:\n");
    let labels = cert
        .premises
        .iter()
        .map(|p| format!("the hypothesis {p}"))
        .chain(std::iter::once("the assumed-false goal".to_string()));
    let mut any = false;
    for ((label, row), m) in labels.zip(&rows).zip(&multipliers) {
        if *m == 0 {
            continue;
        }
        any = true;
        out.push_str(&format!(
            "    weight {m}:  {}   (from {label})\n",
            render_row(row)
        ));
    }
    if !any {
        out.push_str("    (no weights: the hypotheses contradict each other on their own)\n");
    }
    let variables_cancel = coeffs.values().all(|c| *c == 0);
    let refuted = refutes(&rows, &multipliers);
    if variables_cancel && refuted && constant < 0 {
        out.push_str(&format!(
            "  Every letter cancels out, and what is left is the number {constant}.\n"
        ));
        out.push_str(
            "  A sum of quantities that are each zero or more cannot be negative,\n  \
             so the assumption is impossible. Therefore the goal holds.\n",
        );
    } else if variables_cancel && refuted {
        out.push_str(
            "  Every letter cancels out, and what is left is the number 0.\n  \
             A quantity that must be greater than zero has a positive weight, so the\n  \
             sum is greater than zero, yet it equals zero. The assumption is impossible.\n  \
             Therefore the goal holds.\n",
        );
    } else if variables_cancel {
        out.push_str(&format!(
            "  Every letter cancels out, and the result is {constant}. That does not\n  \
             contradict the assumption, so these weights do not prove the goal.\n"
        ));
    } else {
        out.push_str(
            "  Some letters are left over, so these weights do not prove the goal.\n  \
             (the independent checker rejects this certificate)\n",
        );
    }
    out
}

/// A derivation for every goal of `theorem`, or the solver error that stops it.
pub fn explain(theorem: &Theorem) -> Result<String, ProveError> {
    let verified = verify_theorem(theorem)?;
    let mut out = format!("Theorem `{}`\n", theorem.name);
    for (i, cert) in verified.certificates().iter().enumerate() {
        out.push_str(&format!(
            "\nGoal {} of {}\n",
            i + 1,
            verified.certificates().len()
        ));
        out.push_str(&explain_certificate(cert));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use tpt_mathlib_core::{Contract, Expr, Rel};

    #[test]
    fn spine_derivation_names_the_weights_and_the_contradiction() {
        let v = Expr::var;
        let t = Theorem::new(
            "add_le_add",
            Contract {
                requires: vec![
                    Prop::new(v("a"), Rel::Le, v("c")),
                    Prop::new(v("b"), Rel::Le, v("d")),
                ],
                ensures: vec![Prop::new(
                    Expr::add(v("a"), v("b")),
                    Rel::Le,
                    Expr::add(v("c"), v("d")),
                )],
            },
        );
        let text = explain(&t).expect("proven");
        assert!(text.contains("the hypothesis a ≤ c"), "{text}");
        assert!(text.contains("the hypothesis b ≤ d"), "{text}");
        assert!(text.contains("the assumed-false goal"), "{text}");
        assert!(text.contains("the number 0"), "{text}");
        assert!(text.contains("greater than zero"), "{text}");
        assert!(text.contains("Therefore the goal holds"), "{text}");
    }

    #[test]
    fn render_row_formats_signs_and_constants() {
        let mut coeffs = BTreeMap::new();
        coeffs.insert("a".to_string(), -1);
        coeffs.insert("c".to_string(), 1);
        let row = Row {
            coeffs,
            constant: -1,
            is_eq: false,
            strict: false,
        };
        assert_eq!(render_row(&row), "c - a - 1 ≥ 0");
        let strict = Row {
            strict: true,
            ..row.clone()
        };
        assert_eq!(render_row(&strict), "c - a - 1 > 0");
        let zero = Row {
            coeffs: BTreeMap::new(),
            constant: 0,
            is_eq: true,
            strict: false,
        };
        assert_eq!(render_row(&zero), "0 = 0");
    }
}
