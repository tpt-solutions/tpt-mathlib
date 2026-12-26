//! `tpt-mathlib-ffi`: generates Rust from theorems that have been verified.
//!
//! The generators accept only a [`VerifiedTheorem`](tpt_mathlib_smt::VerifiedTheorem),
//! which the solver pipeline is the only source of. Unproven theorems cannot
//! reach the code generator. See `docs/trust-boundary.md`.

pub mod emit;

pub use emit::{
    emit_checked_wrapper, emit_exact_checked_wrapper, emit_f64_checked_wrapper, emit_stub,
    ContractChecks, EmitError, WrapperTarget,
};
