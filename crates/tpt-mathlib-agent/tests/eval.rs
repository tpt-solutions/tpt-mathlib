//! Runs the StaticAgent evaluation set in `eval/cases.json`.

use serde::Deserialize;
use std::path::Path;
use tpt_mathlib_agent::{parse_docstring, parse_latex};
use tpt_mathlib_core::Theorem;

#[derive(Deserialize)]
struct EvalSet {
    cases: Vec<Case>,
    rejected: Vec<Reject>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    format: String,
    input: String,
    expected: Theorem,
}

#[derive(Deserialize)]
struct Reject {
    id: String,
    format: String,
    input: String,
}

fn parse(format: &str, input: &str) -> Result<Vec<Theorem>, String> {
    match format {
        "latex" => parse_latex(input).map_err(|e| e.to_string()),
        "docstring" => parse_docstring(input)
            .map(|t| vec![t])
            .map_err(|e| e.to_string()),
        other => Err(format!("unknown format {other}")),
    }
}

#[test]
fn static_agent_matches_expected_ir_on_every_case() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("eval/cases.json");
    let set: EvalSet = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();

    let mut passed = 0;
    for case in &set.cases {
        match parse(&case.format, &case.input) {
            Ok(theorems) => {
                assert_eq!(theorems.len(), 1, "{}: expected one theorem", case.id);
                assert_eq!(theorems[0], case.expected, "{}: IR mismatch", case.id);
                passed += 1;
            }
            Err(e) => panic!("{}: failed to parse: {e}", case.id),
        }
    }
    println!(
        "static agent: {passed}/{} cases match expected IR",
        set.cases.len()
    );
    assert_eq!(passed, set.cases.len());
}

#[test]
fn static_agent_rejects_every_rejected_case() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("eval/cases.json");
    let set: EvalSet = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for r in &set.rejected {
        assert!(
            parse(&r.format, &r.input).is_err(),
            "{} should be rejected",
            r.id
        );
    }
}
