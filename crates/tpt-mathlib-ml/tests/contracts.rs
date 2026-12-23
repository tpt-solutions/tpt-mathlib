//! Runs the mapper over the real tpt-ml-proven contracts.

use std::path::{Path, PathBuf};
use tpt_mathlib_ml::{analyse, tptc, ClauseReport, Verdict};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tpt-ml-proven")
}

fn all_reports() -> Vec<ClauseReport> {
    let dir = root().join("docs/contracts");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("tpt-ml-proven checkout missing at {}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "tptc"))
        .collect();
    files.sort();
    let mut out = Vec::new();
    for p in files {
        let name = p.file_name().unwrap().to_str().unwrap().to_string();
        let c = tptc::parse(&name, &std::fs::read_to_string(&p).unwrap()).unwrap();
        out.extend(analyse(&c, &root()));
    }
    out
}

fn find<'a>(rs: &'a [ClauseReport], contract: &str, id: &str) -> &'a ClauseReport {
    rs.iter()
        .find(|r| r.contract == contract && r.id == id)
        .unwrap_or_else(|| panic!("no clause {contract}.{id}"))
}

#[test]
fn all_contract_files_parse() {
    assert!(all_reports().len() > 50, "expected the full contract set");
}

#[test]
fn exactly_the_linear_ensures_are_proven() {
    let rs = all_reports();
    let proven: Vec<String> = rs
        .iter()
        .filter(|r| matches!(r.verdict, Verdict::Proven { .. }))
        .map(|r| format!("{}.{}", r.contract, r.id))
        .collect();
    assert_eq!(
        proven,
        vec![
            "elasticnet.l1_ratio_within_unit",
            "kmeans.k_within_rows",
            "pca.components_within_rows",
            "svd.components_within_cols",
        ]
    );
}

#[test]
fn no_mapped_clause_fails_to_prove() {
    for r in all_reports() {
        assert!(
            !matches!(r.verdict, Verdict::NotProven { .. }),
            "{}.{} should prove or be unmapped: {:?}",
            r.contract,
            r.id,
            r.verdict
        );
    }
}

#[test]
fn every_clause_has_its_runtime_check() {
    for r in all_reports() {
        assert_eq!(
            r.linked,
            Some(true),
            "{}.{} lacks its runtime check",
            r.contract,
            r.id
        );
    }
}

#[test]
fn stationarity_of_gradient_methods_is_unmapped() {
    let rs = all_reports();
    for c in ["logistic", "multiclass_logistic"] {
        let r = find(&rs, c, "stationary");
        assert_eq!(r.verdict, Verdict::Unmapped);
        assert!(r.unmapped[0].to_string().contains("gradient_norm"));
    }
}

#[test]
fn kkt_and_normal_equations_stay_runtime_checked() {
    let rs = all_reports();
    assert_eq!(find(&rs, "elasticnet", "kkt").verdict, Verdict::Unmapped);
    assert_eq!(find(&rs, "lasso", "kkt").verdict, Verdict::Unmapped);
    assert_eq!(
        find(&rs, "ridge", "normal_equations").verdict,
        Verdict::Unmapped
    );
}
