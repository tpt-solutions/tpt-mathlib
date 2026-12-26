use proptest::prelude::*;
use tpt_mathlib_core::{parse_export, Contract, Expr, Prop, Rel, Theorem};
use tpt_mathlib_smt::{
    check_certificate, prove_goal, verify_theorem, Certificate, CheckError, ProveError,
    CERT_FORMAT_VERSION,
};

const SPINE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/integration/fixtures/spine.json"
);

fn v(n: &str) -> Expr {
    Expr::var(n)
}

fn spine_premises() -> Vec<Prop> {
    vec![
        Prop::new(v("a"), Rel::Le, v("c")),
        Prop::new(v("b"), Rel::Le, v("d")),
    ]
}

fn spine_goal() -> Prop {
    Prop::new(
        Expr::add(v("a"), v("b")),
        Rel::Le,
        Expr::add(v("c"), v("d")),
    )
}

#[test]
fn spine_example_is_proved_and_certified() {
    let certs = prove_goal(&spine_premises(), &spine_goal()).expect("spine is provable");
    assert_eq!(certs.len(), 1);
    assert_eq!(certs[0].multipliers, vec![1, 1, 1]);
    check_certificate(&certs[0]).expect("certificate verifies");
}

#[test]
fn spine_fixture_verifies_end_to_end() {
    let src = std::fs::read_to_string(SPINE).unwrap();
    let export = parse_export(&src).unwrap();
    let verified = verify_theorem(&export.theorems[0]).expect("fixture verifies");
    assert_eq!(verified.certificates().len(), 1);
    assert_eq!(verified.theorem().name, "add_le_add");
}

#[test]
fn non_implied_goal_yields_no_certificate() {
    // a + b <= c does not follow from a <= c and b <= d.
    let goal = Prop::new(Expr::add(v("a"), v("b")), Rel::Le, v("c"));
    let err = prove_goal(&spine_premises(), &goal).unwrap_err();
    assert!(matches!(err, ProveError::NotEntailed { .. }), "{err:?}");
}

#[test]
fn verify_theorem_fails_when_a_postcondition_does_not_follow() {
    let t = Theorem::new(
        "bad",
        Contract {
            requires: spine_premises(),
            ensures: vec![Prop::new(v("a"), Rel::Le, v("b"))],
        },
    );
    assert!(verify_theorem(&t).is_err());
}

#[test]
fn strict_goal_follows_from_strict_hypothesis() {
    // a < c  and  c <= d  imply  a < d
    let premises = vec![
        Prop::new(v("a"), Rel::Lt, v("c")),
        Prop::new(v("c"), Rel::Le, v("d")),
    ];
    let goal = Prop::new(v("a"), Rel::Lt, v("d"));
    let certs = prove_goal(&premises, &goal).unwrap();
    for c in &certs {
        check_certificate(c).unwrap();
    }
}

#[test]
fn equality_goal_is_split_into_two_certificates() {
    // x = y + 1 and y = 2 imply x = 3.
    let premises = vec![
        Prop::new(v("x"), Rel::Eq, Expr::add(v("y"), Expr::int(1))),
        Prop::new(v("y"), Rel::Eq, Expr::int(2)),
    ];
    let goal = Prop::new(v("x"), Rel::Eq, Expr::int(3));
    let certs = prove_goal(&premises, &goal).expect("provable");
    assert_eq!(certs.len(), 2);
    for c in &certs {
        check_certificate(c).unwrap();
    }
}

#[test]
fn strict_hypothesis_does_not_give_one_over_the_rationals() {
    // 0 < x does not imply 1 <= x over the rationals (x = 1/2 is a counterexample).
    let premises = vec![Prop::new(Expr::int(0), Rel::Lt, v("x"))];
    let goal = Prop::new(Expr::int(1), Rel::Le, v("x"));
    assert!(matches!(
        prove_goal(&premises, &goal),
        Err(ProveError::NotEntailed { .. })
    ));
}

#[test]
fn strict_hypothesis_gives_non_strict_over_the_rationals() {
    // 0 < x implies 0 <= x, and the witness uses the strict row.
    let premises = vec![Prop::new(Expr::int(0), Rel::Lt, v("x"))];
    let goal = Prop::new(Expr::int(0), Rel::Le, v("x"));
    let certs = prove_goal(&premises, &goal).expect("provable");
    assert!(check_certificate(&certs[0]).is_ok());
}

#[test]
fn oversized_obligation_is_refused() {
    let premises: Vec<Prop> = (0..13)
        .map(|i| Prop::new(v(&format!("x{i}")), Rel::Le, Expr::int(i)))
        .collect();
    let err = prove_goal(&premises, &spine_goal()).unwrap_err();
    assert!(matches!(err, ProveError::TooLarge { .. }), "{err:?}");
}

#[test]
fn huge_constants_are_refused() {
    let premises = vec![Prop::new(v("a"), Rel::Le, Expr::int(i64::MAX))];
    let goal = Prop::new(v("a"), Rel::Le, Expr::int(i64::MAX));
    assert!(matches!(
        prove_goal(&premises, &goal),
        Err(ProveError::TooLarge { .. })
    ));
}

fn good_certificate() -> Certificate {
    prove_goal(&spine_premises(), &spine_goal())
        .unwrap()
        .remove(0)
}

#[test]
fn certificate_survives_json_round_trip() {
    let cert = good_certificate();
    let json = cert.to_json().unwrap();
    let back = Certificate::from_json(&json).unwrap();
    assert_eq!(cert, back);
    check_certificate(&back).unwrap();
}

#[test]
fn checker_rejects_wrong_multiplier() {
    let mut cert = good_certificate();
    cert.multipliers[0] = 0; // now c - a is not used and variables remain
    assert!(matches!(
        check_certificate(&cert),
        Err(CheckError::VariablesRemain { .. })
    ));
}

#[test]
fn checker_rejects_negative_inequality_multiplier() {
    let mut cert = good_certificate();
    cert.multipliers[1] = -1;
    assert_eq!(
        check_certificate(&cert),
        Err(CheckError::NegativeMultiplier { index: 1 })
    );
}

#[test]
fn checker_rejects_wrong_length() {
    let mut cert = good_certificate();
    cert.multipliers.pop();
    assert!(matches!(
        check_certificate(&cert),
        Err(CheckError::WrongMultiplierCount { .. })
    ));
}

#[test]
fn checker_rejects_unknown_format() {
    let mut cert = good_certificate();
    cert.format_version = CERT_FORMAT_VERSION + 1;
    assert!(matches!(
        check_certificate(&cert),
        Err(CheckError::UnsupportedFormat { .. })
    ));
}

#[test]
fn checker_rejects_huge_multiplier_without_panicking() {
    let mut cert = good_certificate();
    cert.multipliers[0] = i64::MAX;
    assert_eq!(check_certificate(&cert), Err(CheckError::Overflow));
}

#[test]
fn checker_rejects_non_contradictory_combination() {
    // Zero multipliers everywhere combine to the constant 0, which is not negative.
    let mut cert = good_certificate();
    cert.multipliers = vec![0, 0, 0];
    assert!(matches!(
        check_certificate(&cert),
        Err(CheckError::NotContradictory { .. })
    ));
}

fn small_expr() -> impl Strategy<Value = Expr> {
    // Linear expressions over a, b with small coefficients and constants.
    (-2i64..=2, -2i64..=2, -4i64..=4).prop_map(|(ca, cb, k)| {
        let mut e = Expr::int(k);
        for (name, c) in [("a", ca), ("b", cb)] {
            for _ in 0..c.unsigned_abs() {
                e = if c > 0 {
                    Expr::add(e, v(name))
                } else {
                    Expr::sub(e, v(name))
                };
            }
        }
        e
    })
}

fn small_prop() -> impl Strategy<Value = Prop> {
    (
        small_expr(),
        prop_oneof![Just(Rel::Le), Just(Rel::Lt), Just(Rel::Eq)],
        small_expr(),
    )
        .prop_map(|(l, r, rhs)| Prop::new(l, r, rhs))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// Soundness: whenever a proof is produced, every integer point in a box
    /// that satisfies the premises also satisfies the goal, and the certificate
    /// passes the independent checker.
    #[test]
    fn proved_goals_hold_on_a_grid(
        premises in prop::collection::vec(small_prop(), 0..4),
        goal in small_prop(),
    ) {
        if let Ok(certs) = prove_goal(&premises, &goal) {
            for c in &certs {
                prop_assert!(check_certificate(c).is_ok());
            }
            for a in -6i64..=6 {
                for b in -6i64..=6 {
                    let env = |n: &str| match n {
                        "a" => Some(a),
                        "b" => Some(b),
                        _ => None,
                    };
                    let hyps_hold = premises.iter().all(|p| p.eval(&env) == Some(true));
                    if hyps_hold {
                        prop_assert_eq!(goal.eval(&env), Some(true));
                    }
                }
            }
        }
    }

    /// The checker must never panic, whatever multipliers it is given.
    #[test]
    fn checker_is_total(m in prop::collection::vec(any::<i64>(), 3)) {
        let mut cert = good_certificate();
        cert.multipliers = m;
        let _ = check_certificate(&cert);
    }
}

#[test]
fn verify_with_certificates_accepts_a_valid_external_witness() {
    use tpt_mathlib_smt::verify_with_certificates;
    let t = tpt_mathlib_core::Theorem::new(
        "spine",
        Contract {
            requires: spine_premises(),
            ensures: vec![spine_goal()],
        },
    );
    let verified = verify_with_certificates(&t, &[good_certificate()]).unwrap();
    assert_eq!(verified.certificates().len(), 1);
}

#[test]
fn verify_with_certificates_rejects_a_forged_witness() {
    use tpt_mathlib_smt::verify_with_certificates;
    let t = tpt_mathlib_core::Theorem::new(
        "forged",
        Contract {
            requires: spine_premises(),
            ensures: vec![Prop::new(Expr::add(v("a"), v("b")), Rel::Le, v("c"))],
        },
    );
    // Same multipliers as the real spine witness, attached to a false goal.
    let mut forged = good_certificate();
    forged.goal = Prop::new(Expr::add(v("a"), v("b")), Rel::Le, v("c"));
    assert!(verify_with_certificates(&t, &[forged]).is_err());
}

#[test]
fn verify_with_certificates_requires_a_certificate_for_every_goal() {
    use tpt_mathlib_smt::verify_with_certificates;
    let t = tpt_mathlib_core::Theorem::new(
        "missing",
        Contract {
            requires: spine_premises(),
            ensures: vec![spine_goal()],
        },
    );
    assert!(matches!(
        verify_with_certificates(&t, &[]),
        Err(ProveError::NoCertificate { .. })
    ));
}

#[test]
fn zero_sum_without_a_strict_row_is_not_a_refutation() {
    // 0 < 0 is false, but a zero sum of non-strict rows proves nothing: the
    // checker must reject it, because no strict row carries weight.
    let cert = Certificate {
        format_version: CERT_FORMAT_VERSION,
        premises: vec![Prop::new(Expr::int(0), Rel::Le, Expr::int(0))],
        goal: Prop::new(Expr::int(0), Rel::Lt, Expr::int(0)),
        multipliers: vec![1, 1],
    };
    assert!(matches!(
        check_certificate(&cert),
        Err(CheckError::NotContradictory { .. })
    ));
}
