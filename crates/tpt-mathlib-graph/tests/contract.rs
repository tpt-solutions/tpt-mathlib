//! The shortest-path contract: proven by the solver, and checked against the
//! routine's real output on the same graph.

use tpt_mathlib_core::{parse_export, Export};
use tpt_mathlib_graph::WeightedGraph;
use tpt_mathlib_smt::verify_theorem;

fn export() -> Export {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/contracts/shortest_path.json");
    let src = std::fs::read_to_string(path).expect("contract file");
    parse_export(&src).expect("contract parses")
}

/// The graph the contract describes: 0→1 (4), 0→2 (1), 2→1 (2).
fn example_graph() -> WeightedGraph {
    let mut g = WeightedGraph::new(3);
    g.add_edge(0, 1, 4).unwrap();
    g.add_edge(0, 2, 1).unwrap();
    g.add_edge(2, 1, 2).unwrap();
    g
}

#[test]
fn contract_is_proven_by_the_solver() {
    for theorem in &export().theorems {
        verify_theorem(theorem).unwrap_or_else(|e| panic!("{}: {e}", theorem.name));
    }
}

#[test]
fn routine_output_meets_the_contract() {
    let dist = example_graph().distances(0).unwrap();
    assert_eq!(dist, vec![Some(0), Some(3), Some(1)]);
    // d0, d1, d2 are the distances to nodes 0, 1, 2.
    let env = |name: &str| match name {
        "d0" => dist[0],
        "d1" => dist[1],
        "d2" => dist[2],
        _ => None,
    };
    for theorem in &export().theorems {
        for r in &theorem.contract.requires {
            assert_eq!(r.eval(&env), Some(true), "requires {r:?}");
        }
        for e in &theorem.contract.ensures {
            assert_eq!(e.eval(&env), Some(true), "ensures {e:?}");
        }
    }
}
