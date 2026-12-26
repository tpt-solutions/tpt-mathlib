//! `tpt-mathlib-smt`: the QF_LRA constraint bridge.
//!
//! * [`prove_goal`] / [`verify_theorem`] decide contracts. The decision is
//!   exact entailment over the rationals ([`decide::entails`]), done in-crate
//!   with no external solver; each success is backed by a [`Certificate`]
//!   that [`check_certificate`] re-verifies without the solver.
//! * [`VerifiedTheorem`] is the only input the code generator accepts.
//! * [`limits`] documents the size guards. See `docs/solver-limits.md`.

pub mod certificate;
pub mod decide;
pub mod limits;
pub mod lp;
pub mod prove;
pub mod rows;

pub use certificate::{check_certificate, Certificate, CheckError, CERT_FORMAT_VERSION};
pub use decide::entails;
pub use prove::{
    find_certificate, prove_goal, verify_theorem, verify_with_certificates, ProveError,
    VerifiedTheorem,
};
