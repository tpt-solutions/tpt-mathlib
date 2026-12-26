//! Integer shortest paths.
//!
//! Edge weights are `i64`, so every distance is exact. The arithmetic is
//! checked: a sum that would overflow `i64` is reported as
//! [`PathError::Overflow`] and never wrapped. Negative weights are refused,
//! because Dijkstra's algorithm is only correct for non-negative weights.
//!
//! Nodes are `0..node_count`. Results are deterministic for a given graph.
//!
//! ```
//! use tpt_mathlib_graph::WeightedGraph;
//!
//! let mut g = WeightedGraph::new(3);
//! g.add_edge(0, 1, 4).unwrap();
//! g.add_edge(0, 2, 1).unwrap();
//! g.add_edge(2, 1, 2).unwrap();
//! assert_eq!(g.shortest_path(0, 1).unwrap(), Some((3, vec![0, 2, 1])));
//! ```

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fmt;

/// Why a graph operation was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PathError {
    /// A node index is not in `0..nodes`.
    NodeOutOfRange { node: usize, nodes: usize },
    /// An edge weight is negative, which Dijkstra cannot handle.
    NegativeWeight { from: usize, to: usize, weight: i64 },
    /// A path length does not fit in `i64`.
    Overflow,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PathError::NodeOutOfRange { node, nodes } => {
                write!(
                    f,
                    "node {node} is out of range for a graph with {nodes} nodes"
                )
            }
            PathError::NegativeWeight { from, to, weight } => {
                write!(f, "edge {from} -> {to} has negative weight {weight}")
            }
            PathError::Overflow => write!(f, "a path length overflows i64"),
        }
    }
}

impl std::error::Error for PathError {}

/// Distances and predecessors from one source (see `WeightedGraph::search`).
type Search = (Vec<Option<i64>>, Vec<Option<usize>>);

/// A directed graph with `i64` edge weights.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WeightedGraph {
    adj: Vec<Vec<(usize, i64)>>,
}

impl WeightedGraph {
    /// A graph with `nodes` nodes and no edges.
    pub fn new(nodes: usize) -> Self {
        WeightedGraph {
            adj: vec![Vec::new(); nodes],
        }
    }

    /// Number of nodes.
    pub fn node_count(&self) -> usize {
        self.adj.len()
    }

    /// Add a directed edge. Weights must be `>= 0`. Parallel edges are allowed.
    pub fn add_edge(&mut self, from: usize, to: usize, weight: i64) -> Result<(), PathError> {
        let nodes = self.node_count();
        for node in [from, to] {
            if node >= nodes {
                return Err(PathError::NodeOutOfRange { node, nodes });
            }
        }
        if weight < 0 {
            return Err(PathError::NegativeWeight { from, to, weight });
        }
        self.adj[from].push((to, weight));
        Ok(())
    }

    /// The shortest distance from `source` to every node. `None` marks an
    /// unreachable node.
    pub fn distances(&self, source: usize) -> Result<Vec<Option<i64>>, PathError> {
        let (dist, _) = self.search(source)?;
        Ok(dist)
    }

    /// Whether `dist` is a feasible potential for `source`: `dist[source] = 0`,
    /// and for every edge `u -> v` with weight `w` whose tail is reachable,
    /// `v` is reachable and `dist[v] <= dist[u] + w`.
    ///
    /// Any distance vector that passes this check is an upper bound on the
    /// true shortest distances. The contract in `contracts/shortest_path.json`
    /// is stated over exactly these conditions.
    pub fn is_feasible(&self, source: usize, dist: &[Option<i64>]) -> bool {
        if dist.len() != self.node_count() || source >= dist.len() {
            return false;
        }
        if dist[source] != Some(0) {
            return false;
        }
        self.adj.iter().enumerate().all(|(u, edges)| {
            let Some(du) = dist[u] else { return true };
            edges
                .iter()
                .all(|&(v, w)| match (dist[v], du.checked_add(w)) {
                    (Some(dv), Some(bound)) => dv <= bound,
                    _ => false,
                })
        })
    }

    /// The shortest distance from `source` to `target` and one shortest node
    /// sequence (both ends included). `None` if `target` is unreachable.
    pub fn shortest_path(
        &self,
        source: usize,
        target: usize,
    ) -> Result<Option<(i64, Vec<usize>)>, PathError> {
        let nodes = self.node_count();
        if target >= nodes {
            return Err(PathError::NodeOutOfRange {
                node: target,
                nodes,
            });
        }
        let (dist, prev) = self.search(source)?;
        let Some(total) = dist[target] else {
            return Ok(None);
        };
        let mut path = vec![target];
        let mut node = target;
        while let Some(p) = prev[node] {
            path.push(p);
            node = p;
        }
        path.reverse();
        Ok(Some((total, path)))
    }

    /// Dijkstra from `source`. Returns each node's distance and predecessor.
    fn search(&self, source: usize) -> Result<Search, PathError> {
        let nodes = self.node_count();
        if source >= nodes {
            return Err(PathError::NodeOutOfRange {
                node: source,
                nodes,
            });
        }
        let mut dist: Vec<Option<i64>> = vec![None; nodes];
        let mut prev: Vec<Option<usize>> = vec![None; nodes];
        dist[source] = Some(0);
        let mut heap = BinaryHeap::new();
        heap.push(Reverse((0_i64, source)));
        while let Some(Reverse((d, u))) = heap.pop() {
            // Skip stale heap entries: u was already settled at a smaller distance.
            if dist[u] != Some(d) {
                continue;
            }
            for &(v, w) in &self.adj[u] {
                let candidate = d.checked_add(w).ok_or(PathError::Overflow)?;
                if dist[v].is_none_or(|old| candidate < old) {
                    dist[v] = Some(candidate);
                    prev[v] = Some(u);
                    heap.push(Reverse((candidate, v)));
                }
            }
        }
        Ok((dist, prev))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_shortest_path_not_the_fewest_edges() {
        let mut g = WeightedGraph::new(3);
        g.add_edge(0, 1, 4).unwrap();
        g.add_edge(0, 2, 1).unwrap();
        g.add_edge(2, 1, 2).unwrap();
        assert_eq!(g.shortest_path(0, 1).unwrap(), Some((3, vec![0, 2, 1])));
    }

    #[test]
    fn unreachable_target_is_none() {
        let mut g = WeightedGraph::new(3);
        g.add_edge(0, 1, 1).unwrap();
        assert_eq!(g.shortest_path(0, 2).unwrap(), None);
        assert_eq!(g.distances(0).unwrap(), vec![Some(0), Some(1), None]);
    }

    #[test]
    fn source_as_target_is_zero() {
        let g = WeightedGraph::new(2);
        assert_eq!(g.shortest_path(1, 1).unwrap(), Some((0, vec![1])));
    }

    #[test]
    fn negative_weight_is_refused() {
        let mut g = WeightedGraph::new(2);
        assert_eq!(
            g.add_edge(0, 1, -1),
            Err(PathError::NegativeWeight {
                from: 0,
                to: 1,
                weight: -1
            })
        );
    }

    #[test]
    fn out_of_range_nodes_are_refused() {
        let mut g = WeightedGraph::new(2);
        assert_eq!(
            g.add_edge(0, 5, 1),
            Err(PathError::NodeOutOfRange { node: 5, nodes: 2 })
        );
        assert_eq!(
            g.shortest_path(0, 9),
            Err(PathError::NodeOutOfRange { node: 9, nodes: 2 })
        );
        assert_eq!(
            g.distances(7),
            Err(PathError::NodeOutOfRange { node: 7, nodes: 2 })
        );
    }

    #[test]
    fn overflow_is_reported_not_wrapped() {
        let mut g = WeightedGraph::new(3);
        g.add_edge(0, 1, i64::MAX).unwrap();
        g.add_edge(1, 2, 1).unwrap();
        assert_eq!(g.distances(0), Err(PathError::Overflow));
    }

    #[test]
    fn distances_are_exact_beyond_f64_precision() {
        // 2^53 + 1 is not representable as f64, so an f64 Dijkstra would
        // return 2^53. The integer routine returns the exact sum.
        let big = 1_i64 << 53;
        let mut g = WeightedGraph::new(3);
        g.add_edge(0, 1, big).unwrap();
        g.add_edge(1, 2, 1).unwrap();
        assert_eq!(g.distances(0).unwrap()[2], Some(big + 1));
    }

    #[test]
    fn routine_output_is_a_feasible_potential() {
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = move |bound: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % bound
        };
        for _ in 0..200 {
            let n = 1 + next(9) as usize;
            let mut g = WeightedGraph::new(n);
            for _ in 0..next(25) {
                let u = next(n as u64) as usize;
                let v = next(n as u64) as usize;
                g.add_edge(u, v, next(50) as i64).unwrap();
            }
            let source = next(n as u64) as usize;
            let dist = g.distances(source).unwrap();
            assert!(g.is_feasible(source, &dist), "{dist:?} from {source}");
        }
    }

    #[test]
    fn is_feasible_rejects_violations() {
        let mut g = WeightedGraph::new(2);
        g.add_edge(0, 1, 5).unwrap();
        // dist[1] = 6 exceeds dist[0] + 5.
        assert!(!g.is_feasible(0, &[Some(0), Some(6)]));
        // Unreachable head of a reachable edge.
        assert!(!g.is_feasible(0, &[Some(0), None]));
        // Source must be at distance zero.
        assert!(!g.is_feasible(0, &[Some(1), Some(5)]));
        assert!(g.is_feasible(0, &[Some(0), Some(5)]));
    }

    /// Reference: Bellman-Ford over the same edges.
    fn bellman_ford(n: usize, edges: &[(usize, usize, i64)], source: usize) -> Vec<Option<i64>> {
        let mut dist = vec![None; n];
        dist[source] = Some(0_i64);
        for _ in 0..n {
            for &(u, v, w) in edges {
                if let Some(du) = dist[u] {
                    let c = du + w;
                    if dist[v].is_none_or(|old| c < old) {
                        dist[v] = Some(c);
                    }
                }
            }
        }
        dist
    }

    #[test]
    fn agrees_with_bellman_ford_on_random_graphs() {
        // Deterministic linear congruential generator, so no dependencies.
        let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
        let mut next = move |bound: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % bound
        };
        for _ in 0..300 {
            let n = 1 + next(9) as usize;
            let m = next(25) as usize;
            let mut g = WeightedGraph::new(n);
            let mut edges = Vec::new();
            for _ in 0..m {
                let u = next(n as u64) as usize;
                let v = next(n as u64) as usize;
                let w = next(50) as i64;
                g.add_edge(u, v, w).unwrap();
                edges.push((u, v, w));
            }
            let source = next(n as u64) as usize;
            assert_eq!(
                g.distances(source).unwrap(),
                bellman_ford(n, &edges, source),
                "graph {edges:?} from {source}"
            );
        }
    }
}
