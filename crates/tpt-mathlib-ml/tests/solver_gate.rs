//! The mapper must not claim a proof it cannot make.

use std::path::Path;
use tpt_mathlib_ml::{analyse, tptc, Verdict};

#[test]
fn false_ensures_is_reported_not_proven() {
    let src = "contract toy\nrequires[r]: x >= 0\nensures[e]: x >= 1\n";
    let c = tptc::parse("toy.tptc", src).unwrap();
    let rs = analyse(&c, Path::new("."));
    match &rs[1].verdict {
        Verdict::NotProven { reason } => assert!(reason.contains("x"), "{reason}"),
        other => panic!("expected NotProven, got {other:?}"),
    }
    assert_eq!(
        rs[1].linked, None,
        "no source line, so linkage is not checked"
    );
}

#[test]
fn dropped_hypotheses_cannot_create_a_proof() {
    // `f(x)` is unmapped, so the only hypothesis left is `x >= 0`. The goal
    // `x >= 1` must still fail, even though the dropped clause would not help
    // here either: weakening the hypotheses must never turn a failure into a proof.
    let src = "contract toy\nrequires[r1]: x >= 0\nrequires[r2]: f(x) >= 0\nensures[e]: x >= 1\n";
    let c = tptc::parse("toy.tptc", src).unwrap();
    let rs = analyse(&c, Path::new("."));
    assert!(matches!(rs[2].verdict, Verdict::NotProven { .. }));
}

#[test]
fn proof_uses_only_the_contracts_own_hypotheses() {
    let a = "contract a\nrequires[r]: x >= 1\nensures[e]: x >= 1\n";
    let b = "contract b\nensures[e]: x >= 1\n";
    let ca = tptc::parse("a.tptc", a).unwrap();
    let cb = tptc::parse("b.tptc", b).unwrap();
    assert!(matches!(
        analyse(&ca, Path::new("."))[1].verdict,
        Verdict::Proven { .. }
    ));
    assert!(matches!(
        analyse(&cb, Path::new("."))[0].verdict,
        Verdict::NotProven { .. }
    ));
}
