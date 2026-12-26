# tpt-mathlib-graph

Integer shortest paths for graph code whose correctness is stated as a
contract. Edge weights are `i64`, so every distance is exact. Arithmetic is
checked: a path length that would overflow `i64` is reported as
`PathError::Overflow` and never wrapped.

The crate is a worked example of the workflow. The routine is written here,
its contract is written as tpt-mathlib theorems, the solver proves the
contract, and the tests check the routine against the same graph.

## Example

```rust
use tpt_mathlib_graph::WeightedGraph;

let mut g = WeightedGraph::new(3);
g.add_edge(0, 1, 4).unwrap();
g.add_edge(0, 2, 1).unwrap();
g.add_edge(2, 1, 2).unwrap();

// Distance 3, through node 2.
assert_eq!(g.shortest_path(0, 1).unwrap(), Some((3, vec![0, 2, 1])));
```

## API

| Item | Purpose |
| --- | --- |
| `WeightedGraph::new(nodes)` | An empty graph on nodes `0..nodes` |
| `add_edge(from, to, weight)` | Adds a directed edge. Refuses out-of-range nodes and negative weights |
| `node_count()` | The number of nodes |
| `distances(source)` | Shortest distance from `source` to every node (`None` if unreachable) |
| `shortest_path(source, target)` | The distance and one shortest node sequence, or `None` |
| `is_feasible(source, dist)` | Checks a distance vector against the shortest-path conditions, without running Dijkstra |
| `PathError` | `NodeOutOfRange`, `NegativeWeight`, `Overflow` |

Negative weights are refused, because Dijkstra's algorithm is only correct for
non-negative weights. Results are deterministic for a given graph.

### Why `is_feasible` exists

A distance vector is correct when it has `dist[source] = 0` and, for every edge
`u -> v` with weight `w`, `dist[v] <= dist[u] + w`. Any vector that passes this
check is an upper bound on the true distances. That is the property the
contract states, and `is_feasible` tests it directly.

## Contract

`contracts/shortest_path.json` is an export with one theorem,
`shortest_path_bounds`. For the graph 0→1 (4), 0→2 (1), 2→1 (2), it states
that the distances from node 0 to nodes 1 and 2 are at most 3 and 1.

`tests/contract.rs` checks two things:

* The solver proves the theorem (`verify_theorem`).
* The routine's real output on the same graph satisfies the theorem's
  requirements.

## Dependencies

* `tpt-mathlib-core` and `tpt-mathlib-smt`, as dev-dependencies only. The
  library itself has no dependencies.

## Testing

```sh
cargo test -p tpt-mathlib-graph
```

## Changes

See [CHANGELOG.md](CHANGELOG.md).

## Licence

Dual-licensed under [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE), at your option.
