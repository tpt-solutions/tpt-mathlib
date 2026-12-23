//! `tpt-mathlib-ml`: maps tpt-ml-proven contracts onto the core IR.
//!
//! * [`tptc`] reads `.tptc` files.
//! * [`lower`] lowers clause text to core IR propositions, recording what cannot be mapped.
//! * [`verify`] proves mapped `ensures` from mapped `requires` with the solver, and checks linkage.
//! * [`report`] renders the markdown report.
//!
//! Only linear integer arithmetic is in scope. Non-linear clauses are reported,
//! not guessed at. See `docs/ml-mapping-report.md`.

pub mod lower;
pub mod report;
pub mod tptc;
pub mod verify;

pub use lower::{lower_clause, Unmapped};
pub use verify::{analyse, ClauseReport, Verdict};
