//! End-to-end pipeline tests: JSON fixture → core IR → solver → generated Rust,
//! plus the Lean export, the invalid-input corpus, and the CLI exit codes.

use std::path::{Path, PathBuf};
use std::process::Command;
use tpt_mathlib_core::{parse_export, Export};
use tpt_mathlib_ffi::{emit_stub, ContractChecks};
use tpt_mathlib_smt::verify_theorem;
use tpt_mathlib_tools::{check_all, check_all_sequential, synth, DepGraph, TheoremIndex};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/integration/fixtures")
}

fn load(name: &str) -> Export {
    let src = std::fs::read_to_string(fixtures().join(name)).expect("fixture exists");
    parse_export(&src).unwrap_or_else(|e| panic!("{name} should parse: {e}"))
}

#[test]
fn json_fixture_to_generated_rust() {
    // 1. JSON fixture → core IR
    let export = load("spine.json");
    // 2. search finds the theorem by statement words
    let hits = TheoremIndex::build(&export).search("addition le", 3);
    assert_eq!(hits.first().map(|h| h.name.as_str()), Some("add_le_add"));
    // 3. solver proves every ensures clause, with a checked certificate
    let reports = check_all(&export, 2).unwrap();
    assert!(reports.iter().all(|r| r.is_ok()), "{reports:?}");
    // 4. verified theorem → generated Rust
    let verified = verify_theorem(&export.theorems[0]).unwrap();
    let code = emit_stub(&verified, ContractChecks::FailClosed).unwrap();
    assert!(code.contains("pub fn add_le_add(a: i64, b: i64, c: i64, d: i64)"));
    assert!(code.contains("ContractViolation"));
}

#[test]
fn lean_export_matches_hand_written_fixture() {
    let hand = load("spine.json");
    let lean = load("spine_lean_export.json");
    let (h, l) = (&hand.theorems[0], &lean.theorems[0]);
    assert_eq!(h.name, l.name);
    assert_eq!(
        h.contract, l.contract,
        "Lean export contract differs from fixture"
    );
    assert_eq!(l.statement.as_deref(), Some("a + b ≤ c + d"));
    assert!(verify_theorem(l).is_ok());
}

#[test]
fn every_invalid_fixture_is_rejected_without_panicking() {
    let mut seen = 0;
    for entry in std::fs::read_dir(fixtures().join("invalid")).unwrap() {
        let path = entry.unwrap().path();
        let src = std::fs::read_to_string(&path).unwrap();
        assert!(
            parse_export(&src).is_err(),
            "{} should be rejected",
            path.display()
        );
        seen += 1;
    }
    assert!(seen >= 5, "expected the invalid corpus, found {seen} files");
}

#[test]
fn failing_theorem_is_reported_not_certified() {
    let export = load("failing/non_implied.json");
    let reports = check_all_sequential(&export);
    assert_eq!(reports.len(), 1);
    assert!(!reports[0].is_ok(), "non-implied goal must not verify");
}

#[test]
fn synthetic_chain_checks_in_parallel_and_sequentially_alike() {
    let export = synth::spine_chain(25);
    let seq = check_all_sequential(&export);
    let par = check_all(&export, 3).unwrap();
    assert_eq!(seq, par);
    assert!(seq.iter().all(|r| r.result == Ok(1)));

    let graph = DepGraph::build(&export).unwrap();
    assert!(graph.cycles().is_empty());
    let order = graph.build_order().unwrap();
    assert_eq!(order.first().map(String::as_str), Some("spine_0"));
    assert_eq!(order.last().map(String::as_str), Some("spine_24"));
    assert_eq!(graph.dependencies_of("spine_24").unwrap().len(), 24);
    assert_eq!(graph.dependents_of("spine_0").unwrap().len(), 24);
}

#[test]
fn dependency_cycle_is_detected() {
    let mut export = synth::spine_chain(2);
    export.theorems[0].depends_on = vec!["spine_1".into()];
    let graph = DepGraph::build(&export).unwrap();
    assert_eq!(
        graph.cycles(),
        vec![vec!["spine_0".to_string(), "spine_1".to_string()]]
    );
    assert!(graph.build_order().is_err());
}

#[test]
fn unknown_dependency_is_an_error() {
    let mut export = synth::spine_chain(1);
    export.theorems[0].depends_on = vec!["missing".into()];
    assert!(DepGraph::build(&export).is_err());
}

#[test]
fn dot_export_has_expected_edges() {
    let dot = DepGraph::build(&synth::spine_chain(2)).unwrap().to_dot();
    assert!(dot.starts_with("digraph theorems {"));
    assert!(dot.contains("\"spine_1\" -> \"spine_0\";"), "{dot}");
}

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_tpt-mathlib"))
}

#[test]
fn cli_check_exits_zero_on_good_fixture_and_one_on_failure() {
    let good = cli()
        .args(["check"])
        .arg(fixtures().join("spine.json"))
        .output()
        .unwrap();
    assert_eq!(
        good.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&good.stdout)
    );

    let bad = cli()
        .args(["check"])
        .arg(fixtures().join("failing/non_implied.json"))
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad.stdout).contains("FAIL  not_implied"));
}

#[test]
fn cli_usage_errors_exit_two() {
    let out = cli().args(["frobnicate"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn cli_codegen_emits_rust_for_a_verified_theorem() {
    let out = cli()
        .args(["codegen"])
        .arg(fixtures().join("spine.json"))
        .args(["add_le_add", "--fail-closed"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("pub fn add_le_add"), "{text}");
}

#[test]
fn cli_search_and_graph_commands_run() {
    let search = cli()
        .args(["search"])
        .arg(fixtures().join("spine.json"))
        .args(["spine", "--limit", "1"])
        .output()
        .unwrap();
    assert!(search.status.success());
    assert!(String::from_utf8_lossy(&search.stdout).contains("add_le_add"));

    let graph = cli()
        .args(["graph"])
        .arg(fixtures().join("spine.json"))
        .arg("--order")
        .output()
        .unwrap();
    assert!(graph.status.success());
    assert_eq!(String::from_utf8_lossy(&graph.stdout).trim(), "add_le_add");
}
