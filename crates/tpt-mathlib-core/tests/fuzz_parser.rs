//! Fuzz-style property tests for the JSON parser and the IR deserialiser.
//!
//! These run on stable Rust with proptest, so they run in CI. They replace the
//! deferred cargo-fuzz target. The property is simple: parsing untrusted input
//! returns `Ok` or `Err` and never panics, and valid input round-trips.

use proptest::prelude::*;
use tpt_mathlib_core::{parse_export, to_json_pretty, Contract, Export, Expr, Prop, Rel, Theorem};

const SPINE: &str = include_str!("../../../tests/integration/fixtures/spine.json");

/// Random linear expressions over a few names, including constant scaling.
fn expr() -> impl Strategy<Value = Expr> {
    let leaf = prop_oneof![
        prop::sample::select(vec!["a", "b", "c", "x_1"]).prop_map(Expr::var),
        (-1000i64..1000).prop_map(Expr::int),
    ];
    leaf.prop_recursive(4, 32, 2, |inner| {
        prop_oneof![
            (inner.clone(), inner.clone()).prop_map(|(l, r)| Expr::add(l, r)),
            (inner.clone(), inner.clone()).prop_map(|(l, r)| Expr::sub(l, r)),
            inner.clone().prop_map(Expr::neg),
            (-50i64..50, inner).prop_map(|(k, e)| Expr::scale(k, e)),
        ]
    })
}

fn export_with(e: Expr) -> Export {
    Export::new(
        vec![Theorem::new(
            "generated",
            Contract {
                requires: vec![],
                ensures: vec![Prop::new(e, Rel::Le, Expr::int(0))],
            },
        )],
        vec![],
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1500))]

    /// Arbitrary text, including non-JSON, never panics the parser.
    #[test]
    fn arbitrary_text_never_panics(s in ".*") {
        let _ = parse_export(&s);
    }

    /// JSON-shaped text, which gets much deeper into the parser, never panics.
    #[test]
    fn json_shaped_text_never_panics(s in r#"[\{\}\[\]:,"a-z0-9 .\-]{0,300}"#) {
        let _ = parse_export(&s);
    }

    /// Single-byte mutations of a valid export never panic. Some are still
    /// valid and some are rejected, but neither may crash.
    #[test]
    fn mutated_valid_export_never_panics(index in 0usize..SPINE.len(), byte in any::<u8>()) {
        let mut bytes = SPINE.as_bytes().to_vec();
        bytes[index] = byte;
        if let Ok(text) = String::from_utf8(bytes) {
            let _ = parse_export(&text);
        }
    }

    /// Every generated expression survives export, then parse, unchanged.
    #[test]
    fn generated_expressions_round_trip(e in expr()) {
        let export = export_with(e);
        let json = to_json_pretty(&export).unwrap();
        let back = parse_export(&json).expect("valid output must parse");
        prop_assert_eq!(back, export);
    }
}

#[test]
fn deeply_nested_input_is_rejected_not_overflowed() {
    // 100k nested negations. The JSON parser's own depth limit stops this
    // before the IR's depth check, and either way the result is an error.
    let depth = 100_000;
    let mut text = String::from(
        r#"{"schema_version":1,"theorems":[{"name":"deep","contract":{"requires":[],"ensures":[{"lhs":"#,
    );
    for _ in 0..depth {
        text.push_str(r#"{"kind":"neg","arg":"#);
    }
    text.push_str(r#"{"kind":"int","value":0}"#);
    for _ in 0..depth {
        text.push('}');
    }
    text.push_str(r#","rel":"le","rhs":{"kind":"int","value":0}}]}}],"definitions":[]}"#);
    assert!(parse_export(&text).is_err());
}
