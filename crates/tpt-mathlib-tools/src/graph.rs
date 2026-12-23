//! Dependency-graph analysis over `Theorem::depends_on` (petgraph).
//!
//! An edge `A -> B` means "A depends on B".

use petgraph::algo::{tarjan_scc, toposort};
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::{Dfs, Reversed};
use std::collections::{BTreeSet, HashMap};
use std::fmt;
use tpt_mathlib_core::Export;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    /// A theorem lists a dependency that is not in the export.
    UnknownDependency { theorem: String, dependency: String },
    /// Topological order does not exist because the graph has a cycle.
    Cyclic,
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GraphError::UnknownDependency {
                theorem,
                dependency,
            } => write!(f, "{theorem:?} depends on unknown theorem {dependency:?}"),
            GraphError::Cyclic => write!(f, "the dependency graph contains a cycle"),
        }
    }
}

impl std::error::Error for GraphError {}

#[derive(Debug, Clone)]
pub struct DepGraph {
    graph: DiGraph<String, ()>,
    index: HashMap<String, NodeIndex>,
}

impl DepGraph {
    pub fn build(export: &Export) -> Result<DepGraph, GraphError> {
        let mut graph = DiGraph::new();
        let mut index = HashMap::new();
        for t in &export.theorems {
            index.insert(t.name.clone(), graph.add_node(t.name.clone()));
        }
        for t in &export.theorems {
            let from = index[&t.name];
            for dep in &t.depends_on {
                let to = *index
                    .get(dep)
                    .ok_or_else(|| GraphError::UnknownDependency {
                        theorem: t.name.clone(),
                        dependency: dep.clone(),
                    })?;
                graph.update_edge(from, to, ());
            }
        }
        Ok(DepGraph { graph, index })
    }

    pub fn len(&self) -> usize {
        self.graph.node_count()
    }

    pub fn is_empty(&self) -> bool {
        self.graph.node_count() == 0
    }

    /// Every cycle, as the list of theorem names in its strongly connected
    /// component. A self-dependency counts as a cycle of length one.
    pub fn cycles(&self) -> Vec<Vec<String>> {
        let mut out = Vec::new();
        for scc in tarjan_scc(&self.graph) {
            let is_cycle = scc.len() > 1
                || scc
                    .first()
                    .is_some_and(|n| self.graph.find_edge(*n, *n).is_some());
            if is_cycle {
                let mut names: Vec<String> = scc.iter().map(|n| self.graph[*n].clone()).collect();
                names.sort();
                out.push(names);
            }
        }
        out.sort();
        out
    }

    /// All theorems that `name` depends on, directly or transitively. Returns
    /// `None` if `name` is not in the graph.
    pub fn dependencies_of(&self, name: &str) -> Option<BTreeSet<String>> {
        let start = *self.index.get(name)?;
        let mut dfs = Dfs::new(&self.graph, start);
        let mut out = BTreeSet::new();
        while let Some(n) = dfs.next(&self.graph) {
            if n != start {
                out.insert(self.graph[n].clone());
            }
        }
        Some(out)
    }

    /// All theorems that depend on `name`, directly or transitively.
    pub fn dependents_of(&self, name: &str) -> Option<BTreeSet<String>> {
        let start = *self.index.get(name)?;
        let reversed = Reversed(&self.graph);
        let mut dfs = Dfs::new(reversed, start);
        let mut out = BTreeSet::new();
        while let Some(n) = dfs.next(reversed) {
            if n != start {
                out.insert(self.graph[n].clone());
            }
        }
        Some(out)
    }

    /// Theorem names ordered so that every theorem comes after its
    /// dependencies. Fails with [`GraphError::Cyclic`] if none exists.
    pub fn build_order(&self) -> Result<Vec<String>, GraphError> {
        let mut order = toposort(&self.graph, None).map_err(|_| GraphError::Cyclic)?;
        // toposort puts dependents first; reverse it for dependencies first.
        order.reverse();
        Ok(order.into_iter().map(|n| self.graph[n].clone()).collect())
    }

    /// Graphviz DOT.
    pub fn to_dot(&self) -> String {
        let mut s = String::from("digraph theorems {\n");
        let mut nodes: Vec<NodeIndex> = self.graph.node_indices().collect();
        nodes.sort_by_key(|n| self.graph[*n].clone());
        for n in &nodes {
            s.push_str(&format!("    {};\n", dot_quote(&self.graph[*n])));
        }
        for (a, b) in self.sorted_edges() {
            s.push_str(&format!("    {} -> {};\n", dot_quote(&a), dot_quote(&b)));
        }
        s.push_str("}\n");
        s
    }

    /// JSON with `nodes` (names) and `edges` (`{from, to}`, where `from` depends on `to`).
    pub fn to_json(&self) -> serde_json::Value {
        let mut nodes: Vec<String> = self.graph.node_weights().cloned().collect();
        nodes.sort();
        serde_json::json!({
            "nodes": nodes,
            "edges": self
                .sorted_edges()
                .into_iter()
                .map(|(from, to)| serde_json::json!({"from": from, "to": to}))
                .collect::<Vec<_>>(),
        })
    }

    /// `(dependent, dependency)` pairs by name, sorted.
    pub fn sorted_edges(&self) -> Vec<(String, String)> {
        let mut edges: Vec<(String, String)> = self
            .graph
            .raw_edges()
            .iter()
            .map(|e| {
                (
                    self.graph[e.source()].clone(),
                    self.graph[e.target()].clone(),
                )
            })
            .collect();
        edges.sort();
        edges
    }
}

fn dot_quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}
