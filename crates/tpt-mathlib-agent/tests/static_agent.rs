use tpt_mathlib_agent::syntax::parse_prop;
use tpt_mathlib_agent::{parse_docstring, parse_latex, AgentError};
use tpt_mathlib_core::{Expr, Prop, Rel};

#[test]
fn parses_all_relations_and_flips_greater_than() {
    let v = Expr::var;
    assert_eq!(
        parse_prop("a \\le b").unwrap(),
        Prop::new(v("a"), Rel::Le, v("b"))
    );
    assert_eq!(
        parse_prop("a <= b").unwrap(),
        Prop::new(v("a"), Rel::Le, v("b"))
    );
    assert_eq!(
        parse_prop("a ≤ b").unwrap(),
        Prop::new(v("a"), Rel::Le, v("b"))
    );
    assert_eq!(
        parse_prop("a \\lt b").unwrap(),
        Prop::new(v("a"), Rel::Lt, v("b"))
    );
    assert_eq!(
        parse_prop("a = b").unwrap(),
        Prop::new(v("a"), Rel::Eq, v("b"))
    );
    assert_eq!(
        parse_prop("a > b").unwrap(),
        Prop::new(v("b"), Rel::Lt, v("a"))
    );
    assert_eq!(
        parse_prop("a \\geq b").unwrap(),
        Prop::new(v("b"), Rel::Le, v("a"))
    );
}

#[test]
fn operator_precedence_is_left_associative() {
    // a - b + c  ==  (a - b) + c
    let p = parse_prop("a - b + c <= 0").unwrap();
    let expected = Expr::add(Expr::sub(Expr::var("a"), Expr::var("b")), Expr::var("c"));
    assert_eq!(p.lhs, expected);
}

#[test]
fn rejects_malformed_propositions_without_panicking() {
    for bad in [
        "",
        "a +",
        "a <=",
        "(a <= b",
        "a b",
        "a * b <= c",
        "3 ~ 4",
        "a \\cdot b \\le c",
        "99999999999999999999 <= 1",
    ] {
        assert!(parse_prop(bad).is_err(), "{bad:?} should be rejected");
    }
}

#[test]
fn latex_block_requires_closing_tag() {
    let err = parse_latex("\\begin{theorem}\\show{a <= b}").unwrap_err();
    assert!(matches!(err, AgentError::Parse { .. }));
}

#[test]
fn latex_without_theorem_is_an_error() {
    assert!(parse_latex("just prose").is_err());
}

#[test]
fn latex_theorem_without_conclusion_is_an_error() {
    let err = parse_latex("\\begin{theorem}[t]\\assume{a <= b}\\end{theorem}").unwrap_err();
    assert!(matches!(err, AgentError::Parse { .. }), "{err:?}");
}

#[test]
fn latex_multiple_theorems_in_one_document() {
    let src = "\\begin{theorem}[one]\\show{a <= a}\\end{theorem}\n\
               prose\n\
               \\begin{theorem}[two]\\show{b <= b}\\end{theorem}";
    let ts = parse_latex(src).unwrap();
    assert_eq!(
        ts.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        ["one", "two"]
    );
}

#[test]
fn docstring_without_def_uses_default_name() {
    let t = parse_docstring("ensures: a <= a").unwrap();
    assert_eq!(t.name, "unnamed");
}

#[test]
fn latex_rejects_unknown_command() {
    let err = parse_latex("\\begin{theorem}\\show{a \\sqrt b <= c}\\end{theorem}").unwrap_err();
    assert!(matches!(err, AgentError::Unsupported { .. }), "{err:?}");
}
