//! Benchmark: index build, search, and proof checking (sequential vs rayon)
//! on a generated chain of spine theorems.
//!
//! Run with: `cargo run --release -p tpt-mathlib-tools --example bench -- 200`

use std::time::{Duration, Instant};
use tpt_mathlib_tools::{check_all, check_all_sequential, synth, DepGraph, TheoremIndex};

fn time<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let t0 = Instant::now();
    let out = f();
    (out, t0.elapsed())
}

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    let export = synth::spine_chain(n);
    println!("theorems: {n}");

    let (graph, t_graph) = time(|| DepGraph::build(&export).expect("chain is acyclic"));
    let (order, t_order) = time(|| graph.build_order().expect("chain is acyclic"));
    assert_eq!(order.first().map(String::as_str), Some("spine_0"));

    let (index, t_index) = time(|| TheoremIndex::build(&export));
    let queries = [
        "spine addition le",
        "linear synthetic",
        "a0 + b0",
        "theorem 7",
    ];
    let reps = 200;
    let (_, t_search) = time(|| {
        for i in 0..reps {
            let _ = index.search(queries[i % queries.len()], 10);
        }
    });

    let (seq, t_seq) = time(|| check_all_sequential(&export));
    let (par, t_par) = time(|| check_all(&export, 0).expect("pool builds"));
    assert_eq!(seq, par, "parallel and sequential results must agree");
    assert!(
        seq.iter().all(|r| r.is_ok()),
        "every synthetic theorem should verify"
    );

    let per = |d: Duration, k: usize| d.as_secs_f64() * 1e3 / k as f64;
    println!(
        "graph build            {:>10.3} ms",
        t_graph.as_secs_f64() * 1e3
    );
    println!(
        "topological order      {:>10.3} ms",
        t_order.as_secs_f64() * 1e3
    );
    println!(
        "index build            {:>10.3} ms",
        t_index.as_secs_f64() * 1e3
    );
    println!(
        "search ({reps} queries)     {:>10.3} ms total, {:.4} ms/query",
        t_search.as_secs_f64() * 1e3,
        per(t_search, reps)
    );
    println!(
        "check, sequential      {:>10.3} ms total, {:.3} ms/theorem",
        t_seq.as_secs_f64() * 1e3,
        per(t_seq, n)
    );
    println!(
        "check, rayon (default) {:>10.3} ms total, {:.3} ms/theorem",
        t_par.as_secs_f64() * 1e3,
        per(t_par, n)
    );
    println!(
        "speedup (seq / par)    {:>10.2}x on {} threads",
        t_seq.as_secs_f64() / t_par.as_secs_f64(),
        rayon::current_num_threads()
    );
}
