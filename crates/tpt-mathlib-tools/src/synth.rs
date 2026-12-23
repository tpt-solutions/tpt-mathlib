//! Synthetic theorem sets for benchmarks and scale tests.

use tpt_mathlib_core::{Contract, Export, Expr, Prop, Rel, Theorem};

/// `n` copies of the spine theorem, each with its own variables. Theorem
/// `spine_i` depends on `spine_{i-1}`, so the graph is a single chain.
pub fn spine_chain(n: usize) -> Export {
    let theorems = (0..n)
        .map(|i| {
            let (a, b, c, d) = (
                format!("a{i}"),
                format!("b{i}"),
                format!("c{i}"),
                format!("d{i}"),
            );
            let v = Expr::var;
            let mut t = Theorem::new(
                format!("spine_{i}"),
                Contract {
                    requires: vec![
                        Prop::new(v(&a), Rel::Le, v(&c)),
                        Prop::new(v(&b), Rel::Le, v(&d)),
                    ],
                    ensures: vec![Prop::new(
                        Expr::add(v(&a), v(&b)),
                        Rel::Le,
                        Expr::add(v(&c), v(&d)),
                    )],
                },
            );
            t.statement = Some(format!("{a} + {b} ≤ {c} + {d}"));
            t.tags = vec!["linear".into(), "synthetic".into()];
            if i > 0 {
                t.depends_on = vec![format!("spine_{}", i - 1)];
            }
            t
        })
        .collect();
    Export::new(theorems, vec![])
}
