//! Every cookbook example under `examples/` must parse, and its expected
//! verdict must hold. If an example stops matching its README, this test fails.

use std::path::PathBuf;
use tpt_mathlib_agent::{parse_docstring, parse_latex};
use tpt_mathlib_tools::check_theorem;

fn example(path: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Parse the example's source and check every theorem it contains.
fn verdicts(path: &str) -> Vec<(String, bool)> {
    let src = example(path);
    let theorems = if path.ends_with(".tex") {
        parse_latex(&src).expect("LaTeX example must parse")
    } else {
        vec![parse_docstring(&src).expect("docstring example must parse")]
    };
    theorems
        .iter()
        .map(|t| (t.name.clone(), check_theorem(t).is_ok()))
        .collect()
}

#[test]
fn spine_latex_is_proven() {
    assert_eq!(
        verdicts("01-spine-latex/spine.tex"),
        vec![("add_le_add".to_string(), true)]
    );
}

#[test]
fn budget_docstring_is_proven() {
    assert_eq!(
        verdicts("02-budget-docstring/budget.py"),
        vec![("budget_total".to_string(), true)]
    );
}

#[test]
fn transitivity_latex_is_proven() {
    assert_eq!(
        verdicts("03-transitivity-latex/trans.tex"),
        vec![("le_trans_linear".to_string(), true)]
    );
}

#[test]
fn not_implied_latex_is_rejected() {
    // This example is meant to fail: the checker must not accept it.
    assert_eq!(
        verdicts("04-not-implied-latex/not_implied.tex"),
        vec![("not_implied".to_string(), false)]
    );
}

#[test]
fn lean_export_with_scale_node_is_proven() {
    // The fixture is the real output of `lake exe tpt-export Scaled scaled_le`.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/integration/fixtures/scaled_lean_export.json");
    let src = std::fs::read_to_string(&path).expect("fixture present");
    let export = tpt_mathlib_core::parse_export(&src).expect("fixture parses");
    let t = &export.theorems[0];
    assert_eq!(
        check_theorem(t).result,
        Ok(1),
        "2 * a <= 2 * c from a <= c must be proven"
    );
}

#[test]
fn scaled_bound_latex_is_proven() {
    assert_eq!(
        verdicts("05-scaled-bound-latex/scaled.tex"),
        vec![("scaled_bound".to_string(), true)]
    );
}

#[test]
fn learning_rate_docstring_is_proven() {
    assert_eq!(
        verdicts("06-learning-rate-docstring/learning_rate.py"),
        vec![("doubled_rate_bounded".to_string(), true)]
    );
}

#[test]
fn verified_crate_template_contract_is_proven() {
    // The template's contract must stay provable, or a new user's first build fails.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../templates/verified-crate/contracts/export.json");
    let src = std::fs::read_to_string(&path).expect("template contract present");
    let export = tpt_mathlib_core::parse_export(&src).expect("template contract parses");
    for t in &export.theorems {
        assert!(
            check_theorem(t).is_ok(),
            "template theorem {} must be proven",
            t.name
        );
    }
}
