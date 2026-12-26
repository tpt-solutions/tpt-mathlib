//! Proof certificates and their independent checker.
//!
//! A certificate proves `premises ⊢ goal` with a *Farkas* witness. Let every
//! premise be a row `P_i >= 0` (or `P_i == 0`), and let the negated goal be
//! a row `N >= 0`. If there are multipliers `λ_i` (with `λ_i >= 0` for
//! inequality rows, any sign for equality rows) such that
//!
//! ```text
//!     sum_i λ_i P_i + λ_N N  ==  c   (a constant, no variables)   with c < 0
//! ```
//!
//! then the premises and the negated goal cannot all hold, so the goal is
//! implied.
//!
//! Variables range over the rationals, so a strict row (`P_i > 0`) is not
//! tightened. If the combination reduces to the constant `0`, it is still a
//! refutation when some strict row has a positive multiplier: the sum is then
//! strictly positive, yet identically zero. See [`crate::rows::refutes`].
//!
//! [`check_certificate`] verifies this identity by direct arithmetic on the
//! core IR. It does not call the decision procedure, so it is a second, independent
//! check of anything the solver accepted.

use crate::rows::{negated_goal_row, premise_row, refutes, weighted_sum, Row};
use serde::{Deserialize, Serialize};
use tpt_mathlib_core::Prop;

/// Version of the certificate JSON format.
///
/// Version 2 is over the rationals (no integer tightening of strict rows).
/// Version 1 witnesses assumed tightening, so they are rejected.
pub const CERT_FORMAT_VERSION: u32 = 2;

/// Largest multiplier magnitude the checker accepts (2^40).
pub const MAX_CHECKED_MULTIPLIER: u64 = 1 << 40;

/// A checkable proof that `premises` imply `goal`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Certificate {
    pub format_version: u32,
    pub premises: Vec<Prop>,
    /// A single inequality (`Le` or `Lt`). Equality goals are split into two
    /// certificates before they reach this type.
    pub goal: Prop,
    /// One multiplier per premise, followed by one for the negated goal.
    pub multipliers: Vec<i64>,
}

/// Why a certificate was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckError {
    UnsupportedFormat { found: u32 },
    GoalNotInequality,
    WrongMultiplierCount { expected: usize, found: usize },
    NegativeMultiplier { index: usize },
    VariablesRemain { variables: Vec<String> },
    NotContradictory { constant: i128 },
    Overflow,
}

impl std::fmt::Display for CheckError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CheckError::UnsupportedFormat { found } => {
                write!(f, "unsupported certificate format {found}")
            }
            CheckError::GoalNotInequality => write!(f, "certificate goal must be <= or <"),
            CheckError::WrongMultiplierCount { expected, found } => {
                write!(f, "expected {expected} multipliers, found {found}")
            }
            CheckError::NegativeMultiplier { index } => {
                write!(f, "multiplier {index} is negative for an inequality row")
            }
            CheckError::VariablesRemain { variables } => {
                write!(f, "combination still mentions variables {variables:?}")
            }
            CheckError::NotContradictory { constant } => {
                write!(
                    f,
                    "combination reduces to {constant}, which is not negative"
                )
            }
            CheckError::Overflow => write!(f, "arithmetic overflow while checking"),
        }
    }
}

impl std::error::Error for CheckError {}

impl Certificate {
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(src: &str) -> Result<Certificate, serde_json::Error> {
        serde_json::from_str(src)
    }

    /// The rows this certificate's multipliers apply to: premises first,
    /// then the negated goal.
    pub(crate) fn rows(&self) -> Result<Vec<Row>, CheckError> {
        if self.format_version != CERT_FORMAT_VERSION {
            return Err(CheckError::UnsupportedFormat {
                found: self.format_version,
            });
        }
        let mut rows: Vec<Row> = self.premises.iter().map(premise_row).collect();
        let neg = negated_goal_row(&self.goal).ok_or(CheckError::GoalNotInequality)?;
        rows.push(neg);
        Ok(rows)
    }
}

/// Verify a certificate with direct arithmetic. Returns `Ok(())` only if the
/// Farkas identity holds.
pub fn check_certificate(cert: &Certificate) -> Result<(), CheckError> {
    let rows = cert.rows()?;
    if cert.multipliers.len() != rows.len() {
        return Err(CheckError::WrongMultiplierCount {
            expected: rows.len(),
            found: cert.multipliers.len(),
        });
    }
    for (i, (row, m)) in rows.iter().zip(&cert.multipliers).enumerate() {
        if !row.is_eq && *m < 0 {
            return Err(CheckError::NegativeMultiplier { index: i });
        }
    }

    // Bounding multipliers keeps every product in `weighted_sum` far inside
    // i128, whatever the certificate's source. Rows come from `i64` constants,
    // and coefficients count variable occurrences, so both are small.
    if cert
        .multipliers
        .iter()
        .any(|m| m.unsigned_abs() > MAX_CHECKED_MULTIPLIER)
    {
        return Err(CheckError::Overflow);
    }
    let multipliers: Vec<i128> = cert.multipliers.iter().map(|m| i128::from(*m)).collect();
    let (coeffs, constant) = weighted_sum(&rows, &multipliers);
    if !coeffs.is_empty() {
        return Err(CheckError::VariablesRemain {
            variables: coeffs.into_keys().collect(),
        });
    }
    if !refutes(&rows, &multipliers) {
        return Err(CheckError::NotContradictory { constant });
    }
    Ok(())
}
