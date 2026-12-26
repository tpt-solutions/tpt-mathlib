//! The proof cache must never change a verdict. A warm run agrees with a cold
//! one, and a tampered entry is re-proven, not trusted.

use std::path::{Path, PathBuf};
use tpt_mathlib_core::{Contract, Export, Expr, Prop, Rel, Theorem};
use tpt_mathlib_tools::{check_cached, ProofCache};

/// A fresh, empty directory unique to this test.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "tpt-mathlib-cache-test-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn spine() -> Theorem {
    let v = Expr::var;
    Theorem::new(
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
    )
}

fn export_of(theorems: Vec<Theorem>) -> Export {
    Export::new(theorems, vec![])
}

/// The one cache file that `spine()` maps to.
fn only_entry(dir: &Path) -> PathBuf {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(files.len(), 1, "expected one cache entry, got {files:?}");
    files.remove(0)
}

#[test]
fn warm_run_agrees_with_cold_run_and_writes_an_entry() {
    let dir = scratch("warm");
    let cache = ProofCache::open(&dir).unwrap();
    let export = export_of(vec![spine()]);

    let cold = check_cached(&export, &cache);
    assert_eq!(cold[0].result, Ok(1));
    let _ = only_entry(&dir);

    let warm = check_cached(&export, &cache);
    assert_eq!(warm, cold);
}

#[test]
fn swapped_certificate_from_another_theorem_is_not_trusted() {
    // A valid proof of a different theorem, stored under spine's file name.
    let other = Theorem::new(
        "other",
        Contract {
            requires: vec![Prop::new(Expr::var("x"), Rel::Le, Expr::int(1))],
            ensures: vec![Prop::new(Expr::var("x"), Rel::Le, Expr::int(2))],
        },
    );
    let donor = ProofCache::open(scratch("donor")).unwrap();
    cache_proof_of(&donor, &other);
    let donor_text = std::fs::read_to_string(only_entry(donor.dir())).unwrap();

    let dir = scratch("swapped");
    let cache = ProofCache::open(&dir).unwrap();
    check_cached(&export_of(vec![spine()]), &cache);
    std::fs::write(only_entry(&dir), donor_text).unwrap();

    assert!(cache.lookup(&spine()).is_none(), "swapped entry must miss");
    let reports = check_cached(&export_of(vec![spine()]), &cache);
    assert_eq!(
        reports[0].result,
        Ok(1),
        "spine is still proven, by re-proof"
    );
}

#[test]
fn corrupt_entry_is_a_miss_and_gets_repaired() {
    let dir = scratch("corrupt");
    let cache = ProofCache::open(&dir).unwrap();
    let export = export_of(vec![spine()]);
    check_cached(&export, &cache);

    std::fs::write(only_entry(&dir), "{ not json").unwrap();
    assert!(cache.lookup(&spine()).is_none());
    let reports = check_cached(&export, &cache);
    assert_eq!(reports[0].result, Ok(1));
    assert!(
        cache.lookup(&spine()).is_some(),
        "entry rewritten after re-proof"
    );
}

#[test]
fn bad_multipliers_in_an_entry_are_rejected_by_the_checker() {
    let dir = scratch("badmult");
    let cache = ProofCache::open(&dir).unwrap();
    let export = export_of(vec![spine()]);
    check_cached(&export, &cache);

    let path = only_entry(&dir);
    let text = std::fs::read_to_string(&path).unwrap();
    // Zero the multipliers: well-formed JSON, the right shape, but no longer a proof.
    let mut certs: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
    for c in &mut certs {
        let n = c["multipliers"].as_array().unwrap().len();
        c["multipliers"] = serde_json::json!(vec![0; n]);
    }
    std::fs::write(&path, serde_json::to_string(&certs).unwrap()).unwrap();

    assert!(cache.lookup(&spine()).is_none());
    assert_eq!(check_cached(&export, &cache)[0].result, Ok(1));
}

/// Prove `theorem` and store its certificates in `cache`.
fn cache_proof_of(cache: &ProofCache, theorem: &Theorem) {
    let verified = tpt_mathlib_smt::verify_theorem(theorem).unwrap();
    cache.store(theorem, verified.certificates()).unwrap();
}
