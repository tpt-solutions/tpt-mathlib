//! Constant multiplication in the LaTeX and docstring front ends.

use tpt_mathlib_agent::{parse_docstring, parse_latex};
use tpt_mathlib_core::{Expr, Prop, Rel};

fn latex_goal(src: &str) -> Prop {
    let theorems = parse_latex(src).expect("should parse");
    theorems[0].contract.ensures[0].clone()
}

fn latex(assume: &str, show: &str) -> String {
    format!("\\begin{{theorem}}\n  \\assume{{{assume}}}\n  \\show{{{show}}}\n\\end{{theorem}}")
}

#[test]
fn juxtaposed_integer_scales_a_variable() {
    let goal = latex_goal(&latex("a \\le c", "2a \\le 2c"));
    assert_eq!(
        goal,
        Prop::new(
            Expr::scale(2, Expr::var("a")),
            Rel::Le,
            Expr::scale(2, Expr::var("c"))
        )
    );
}

#[test]
fn explicit_star_and_cdot_are_the_same_product() {
    let star = latex_goal(&latex("a \\le c", "2*a \\le 2*c"));
    let cdot = latex_goal(&latex("a \\le c", "2 \\cdot a \\le 2 \\cdot c"));
    let times = latex_goal(&latex("a \\le c", "2 \\times a \\le 2 \\times c"));
    assert_eq!(star, cdot);
    assert_eq!(star, times);
}

#[test]
fn variable_then_constant_is_a_product_too() {
    let goal = latex_goal(&latex("a \\le c", "a * 3 \\le c * 3"));
    assert_eq!(
        goal.lhs,
        Expr::scale(3, Expr::var("a")),
        "a * 3 should scale the variable"
    );
}

#[test]
fn constant_scales_a_parenthesised_sum() {
    let goal = latex_goal(&latex("a \\le c", "2 (a + 1) \\le 2 c"));
    assert_eq!(
        goal.lhs,
        Expr::scale(2, Expr::add(Expr::var("a"), Expr::int(1)))
    );
}

#[test]
fn scaling_binds_tighter_than_addition() {
    // 2a + b is (2a) + b, not 2(a + b).
    let goal = latex_goal(&latex("a \\le c", "2a + b \\le c"));
    assert_eq!(
        goal.lhs,
        Expr::add(Expr::scale(2, Expr::var("a")), Expr::var("b"))
    );
}

#[test]
fn variable_times_variable_is_rejected() {
    let src = latex("a \\le c", "a * b \\le c");
    assert!(parse_latex(&src).is_err());
}

#[test]
fn docstring_accepts_scaled_terms() {
    let src = "\"\"\"\nname: scaled\nrequires: x <= 5\nensures: 3x <= 15\n\"\"\"\n";
    let t = parse_docstring(src).expect("should parse");
    assert_eq!(t.contract.ensures[0].lhs, Expr::scale(3, Expr::var("x")));
}
