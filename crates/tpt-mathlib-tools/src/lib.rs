//! `tpt-mathlib-tools`: search, parallel checking, dependency-graph analysis,
//! and the `tpt-mathlib` command-line interface.

pub mod check;
pub mod graph;
pub mod index;
pub mod synth;

pub use check::{check_all, check_all_sequential, check_theorem, CheckReport};
pub use graph::{DepGraph, GraphError};
pub use index::{tokenize, Hit, TheoremIndex};
