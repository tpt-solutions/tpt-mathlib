use proptest::prelude::*;
use tpt_mathlib_core::{
    parse_export, to_json_pretty, Contract, Definition, Export, Expr, ParseError, Prop, Rel,
    Theorem,
};

const SPINE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/integration/fixtures/spine.json"
);

fn spine_theorem() -> Theorem {
    let v = Expr::var;
    Theorem {
        name: "add_le_add".into(),
        statement: Some("a + b ≤ c + d".into()),
        tags: vec!["linear".into(), "spine".into()],
        depends_on: vec![],
        contract: Contract {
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
    }
}

#[test]
fn spine_fixture_parses_to_expected_ir() {
    let src = std::fs::read_to_string(SPINE).expect("fixture exists");
    let export = parse_export(&src).expect("fixture is valid");
    assert_eq!(export.schema_version, 1);
    assert_eq!(export.theorems, vec![spine_theorem()]);
    assert!(export.definitions.is_empty());
}

#[test]
fn export_round_trips_through_json() {
    let export = Export::new(
        vec![spine_theorem()],
        vec![Definition {
            name: "sum".into(),
            params: vec!["x".into(), "y".into()],
            body: Expr::add(Expr::var("x"), Expr::var("y")),
        }],
    );
    let json = to_json_pretty(&export).unwrap();
    assert_eq!(parse_export(&json).unwrap(), export);
}

#[test]
fn spine_fixture_round_trips() {
    let src = std::fs::read_to_string(SPINE).unwrap();
    let export = parse_export(&src).unwrap();
    let again = parse_export(&to_json_pretty(&export).unwrap()).unwrap();
    assert_eq!(export, again);
}

#[test]
fn rejects_unsupported_version() {
    let err = parse_export(r#"{"schema_version": 2, "theorems": []}"#).unwrap_err();
    assert_eq!(
        err,
        ParseError::UnsupportedVersion {
            found: 2,
            supported: 1
        }
    );
}

#[test]
fn rejects_missing_version() {
    let err = parse_export(r#"{"theorems": []}"#).unwrap_err();
    assert!(matches!(err, ParseError::Malformed { .. }), "{err:?}");
}

#[test]
fn reports_line_and_column_for_bad_json() {
    let err = parse_export("{\n  \"schema_version\": 1,\n  \"theorems\": [,]\n}").unwrap_err();
    match err {
        ParseError::Malformed { line, .. } => assert_eq!(line, 3),
        other => panic!("expected Malformed, got {other:?}"),
    }
}

#[test]
fn rejects_unknown_relation() {
    let src = r#"{"schema_version":1,"theorems":[{"name":"t","contract":{
        "ensures":[{"lhs":{"kind":"int","value":1},"rel":"ge","rhs":{"kind":"int","value":0}}]}}]}"#;
    assert!(matches!(
        parse_export(src),
        Err(ParseError::Malformed { .. })
    ));
}

#[test]
fn rejects_invalid_theorem_name() {
    let src = r#"{"schema_version":1,"theorems":[{"name":"1bad"}]}"#;
    assert!(matches!(
        parse_export(src),
        Err(ParseError::InvalidName { .. })
    ));
}

#[test]
fn rejects_duplicate_theorem_name() {
    let src = r#"{"schema_version":1,"theorems":[{"name":"t"},{"name":"t"}]}"#;
    assert_eq!(
        parse_export(src),
        Err(ParseError::DuplicateName {
            kind: "theorem",
            name: "t".into()
        })
    );
}

#[test]
fn rejects_unbound_variable_in_definition() {
    let src = r#"{"schema_version":1,"definitions":[{"name":"f","params":["x"],
        "body":{"kind":"add","lhs":{"kind":"var","name":"x"},"rhs":{"kind":"var","name":"y"}}}]}"#;
    assert_eq!(
        parse_export(src),
        Err(ParseError::UnboundVariable {
            definition: "f".into(),
            variable: "y".into()
        })
    );
}

#[test]
fn rejects_overly_deep_expression() {
    let mut e = Expr::int(0);
    for _ in 0..80 {
        e = Expr::neg(e);
    }
    let export = Export::new(
        vec![Theorem::new(
            "deep",
            Contract {
                requires: vec![],
                ensures: vec![Prop::new(e, Rel::Eq, Expr::int(0))],
            },
        )],
        vec![],
    );
    let json = to_json_pretty(&export).unwrap();
    assert!(matches!(
        parse_export(&json),
        Err(ParseError::TooDeep { .. })
    ));
}

#[test]
fn expr_eval_respects_bindings_and_overflow() {
    let e = Expr::add(Expr::var("x"), Expr::int(1));
    assert_eq!(e.eval(&|n| (n == "x").then_some(41)), Some(42));
    assert_eq!(e.eval(&|_| None), None);
    let big = Expr::add(Expr::int(i64::MAX), Expr::int(1));
    assert_eq!(big.eval(&|_| None), None);
}

fn arb_expr() -> impl Strategy<Value = Expr> {
    let leaf = prop_oneof![
        "[a-d]".prop_map(Expr::var),
        (-50i64..50).prop_map(Expr::int),
    ];
    leaf.prop_recursive(4, 32, 2, |inner| {
        prop_oneof![
            (inner.clone(), inner.clone()).prop_map(|(a, b)| Expr::add(a, b)),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| Expr::sub(a, b)),
            inner.prop_map(Expr::neg),
        ]
    })
}

proptest! {
    #[test]
    fn expr_json_round_trip(e in arb_expr()) {
        let s = serde_json::to_string(&e).unwrap();
        let back: Expr = serde_json::from_str(&s).unwrap();
        prop_assert_eq!(e, back);
    }

    #[test]
    fn parser_never_panics_on_arbitrary_text(s in ".*") {
        let _ = parse_export(&s);
    }

    #[test]
    fn parser_never_panics_on_arbitrary_json_shapes(
        name in ".{0,40}",
        n in any::<i64>(),
    ) {
        let doc = serde_json::json!({
            "schema_version": 1,
            "theorems": [{
                "name": name,
                "contract": {"ensures": [{
                    "lhs": {"kind": "int", "value": n},
                    "rel": "eq",
                    "rhs": {"kind": "var", "name": name}
                }]}
            }]
        });
        let _ = parse_export(&doc.to_string());
    }
}

#[test]
fn scale_expression_parses_and_round_trips() {
    let src = r#"{
      "schema_version": 1,
      "theorems": [{
        "name": "double_le",
        "contract": {
          "requires": [{"lhs": {"kind": "var", "name": "a"}, "rel": "le", "rhs": {"kind": "var", "name": "c"}}],
          "ensures": [{
            "lhs": {"kind": "scale", "factor": 2, "arg": {"kind": "var", "name": "a"}},
            "rel": "le",
            "rhs": {"kind": "scale", "factor": 2, "arg": {"kind": "var", "name": "c"}}
          }]
        }
      }],
      "definitions": []
    }"#;
    let export = tpt_mathlib_core::parse_export(src).expect("scale must be accepted");
    let lhs = &export.theorems[0].contract.ensures[0].lhs;
    assert_eq!(
        lhs,
        &tpt_mathlib_core::Expr::scale(2, tpt_mathlib_core::Expr::var("a"))
    );
    let json = tpt_mathlib_core::to_json_pretty(&export).unwrap();
    assert_eq!(tpt_mathlib_core::parse_export(&json).unwrap(), export);
}

#[test]
fn scale_factor_must_be_an_integer() {
    let src = r#"{"schema_version":1,"theorems":[{"name":"t","contract":{"requires":[],
      "ensures":[{"lhs":{"kind":"scale","factor":1.5,"arg":{"kind":"var","name":"a"}},
      "rel":"le","rhs":{"kind":"int","value":0}}]}}],"definitions":[]}"#;
    assert!(tpt_mathlib_core::parse_export(src).is_err());
}
