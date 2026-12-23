//! Lowering tests: what maps, what is refused, and whether the mapped
//! propositions agree with the source clause.

use std::collections::BTreeMap;
use tpt_mathlib_core::{Expr, Prop, Rel};
use tpt_mathlib_ml::lower::{lower_clause, parse, Ast, Unmapped};
use tpt_mathlib_ml::tptc;

fn one(src: &str) -> Prop {
    let l = lower_clause(src);
    assert!(
        l.unmapped.is_empty(),
        "{src}: unexpectedly unmapped {:?}",
        l.unmapped
    );
    assert_eq!(l.mapped.len(), 1, "{src}");
    l.mapped.into_iter().next().unwrap()
}

fn reason(src: &str) -> Unmapped {
    let l = lower_clause(src);
    assert!(
        l.mapped.is_empty(),
        "{src}: should not map, got {:?}",
        l.mapped
    );
    l.unmapped.into_iter().next().expect("a reason")
}

#[test]
fn linear_comparisons_map_to_core_relations() {
    let v = Expr::var;
    assert_eq!(
        one("a + b <= c + d"),
        Prop::new(
            Expr::add(v("a"), v("b")),
            Rel::Le,
            Expr::add(v("c"), v("d"))
        )
    );
    assert_eq!(one("a < 3"), Prop::new(v("a"), Rel::Lt, Expr::int(3)));
    assert_eq!(one("a == 2"), Prop::new(v("a"), Rel::Eq, Expr::int(2)));
    // >= and > are flipped, as in the core IR.
    assert_eq!(one("a >= 1"), Prop::new(Expr::int(1), Rel::Le, v("a")));
    assert_eq!(one("a > 1"), Prop::new(Expr::int(1), Rel::Lt, v("a")));
}

#[test]
fn dotted_names_become_identifiers() {
    assert_eq!(
        one("X.rows >= 1"),
        Prop::new(Expr::int(1), Rel::Le, Expr::var("X_rows"))
    );
}

#[test]
fn small_constant_products_are_linear() {
    let p = one("2 * x <= y");
    assert_eq!(p.lhs, Expr::add(Expr::var("x"), Expr::var("x")));
}

#[test]
fn top_level_conjunction_splits() {
    let l = lower_clause("a < 1 && b >= 2");
    assert_eq!(l.mapped.len(), 2);
    assert!(l.unmapped.is_empty());
}

#[test]
fn non_linear_and_unsupported_forms_are_refused_with_reasons() {
    assert_eq!(reason("x * y <= 1"), Unmapped::NonLinearProduct);
    assert_eq!(reason("sum / rows >= 0"), Unmapped::DivisionByVariable);
    assert_eq!(reason("x / 2 <= 3"), Unmapped::RationalCoefficient);
    assert_eq!(
        reason("0.5 * x <= 1"),
        Unmapped::NonIntegerConstant("0.5".into())
    );
    assert_eq!(reason("f(x) <= 1"), Unmapped::UninterpretedCall("f".into()));
    assert_eq!(reason("a == 1 || b == 2"), Unmapped::Disjunction);
    assert_eq!(reason("a == 1 => b == 2"), Unmapped::Implication);
    assert_eq!(reason("!(a == 1)"), Unmapped::Negation);
    assert_eq!(reason("a != 1"), Unmapped::NotEqual);
    assert_eq!(reason("c * 17 <= 0"), Unmapped::LargeCoefficient(17));
    assert_eq!(reason("a"), Unmapped::NotAProposition);
}

#[test]
fn malformed_clauses_are_syntax_errors_not_panics() {
    for bad in ["", "a +", "a <= ", "(a <= b", "a b", "f(a,", "a @ b"] {
        let l = lower_clause(bad);
        assert!(
            matches!(l.unmapped.first(), Some(Unmapped::Syntax(_))),
            "{bad:?}: {:?}",
            l
        );
    }
}

#[test]
fn partially_mappable_conjunction_keeps_the_mapped_part() {
    let l = lower_clause("x >= 0 && f(x) <= 1");
    assert_eq!(l.mapped.len(), 1);
    assert_eq!(l.unmapped, vec![Unmapped::UninterpretedCall("f".into())]);
}

// --- Faithfulness: an evaluator written directly over the parsed clause ---

fn eval_term(a: &Ast, env: &BTreeMap<&str, i64>) -> Option<i64> {
    Some(match a {
        Ast::Num(s) => s.parse().ok()?,
        Ast::Var(n) => *env.get(n.as_str())?,
        Ast::Neg(x) => -eval_term(x, env)?,
        Ast::Bin('+', l, r) => eval_term(l, env)? + eval_term(r, env)?,
        Ast::Bin('-', l, r) => eval_term(l, env)? - eval_term(r, env)?,
        Ast::Bin('*', l, r) => eval_term(l, env)? * eval_term(r, env)?,
        _ => return None,
    })
}

fn eval_bool(a: &Ast, env: &BTreeMap<&str, i64>) -> Option<bool> {
    match a {
        Ast::Cmp(op, l, r) => {
            let (l, r) = (eval_term(l, env)?, eval_term(r, env)?);
            Some(match *op {
                "==" => l == r,
                "!=" => l != r,
                "<=" => l <= r,
                "<" => l < r,
                ">=" => l >= r,
                ">" => l > r,
                _ => return None,
            })
        }
        Ast::And(a, b) => Some(eval_bool(a, env)? && eval_bool(b, env)?),
        _ => None,
    }
}

#[test]
fn mapped_propositions_agree_with_the_source_clause_on_a_grid() {
    let clauses = [
        "a + b <= c",
        "2 * a - b < 3 && b >= -1",
        "a - -b == 2 * c",
        "a > b && b > c",
        "3 * (a - b) >= 0",
    ];
    for src in clauses {
        let ast = parse(src).expect("parses");
        let lowered = lower_clause(src);
        assert!(lowered.unmapped.is_empty(), "{src}");
        for a in -3i64..=3 {
            for b in -3i64..=3 {
                for c in -3i64..=3 {
                    let env: BTreeMap<&str, i64> = [("a", a), ("b", b), ("c", c)].into();
                    let source = eval_bool(&ast, &env).expect("source evaluates");
                    let mapped = lowered
                        .mapped
                        .iter()
                        .all(|p| p.eval(&|n| env.get(n).copied()) == Some(true));
                    assert_eq!(source, mapped, "{src} at a={a} b={b} c={c}");
                }
            }
        }
    }
}

#[test]
fn tptc_parser_reads_directives_and_rejects_bad_files() {
    let good =
        "# comment\ncontract demo\nsource a/b.rs\nrequires[r1]: x >= 0\nensures[e1]: x >= 0\n";
    let c = tptc::parse("demo.tptc", good).unwrap();
    assert_eq!(c.name, "demo");
    assert_eq!(c.source.as_deref(), Some("a/b.rs"));
    assert_eq!(c.clauses.len(), 2);

    assert!(
        tptc::parse("x", "requires[r]: a >= 0\n").is_err(),
        "missing contract"
    );
    assert!(tptc::parse("x", "contract c\nwhat is this\n").is_err());
    assert!(
        tptc::parse("x", "contract c\nrequires[r]: a\nrequires[r]: b\n").is_err(),
        "duplicate id"
    );
    assert!(
        tptc::parse("x", "contract c\nensures[e]:\n").is_err(),
        "empty text"
    );
}
