//! Size guards. These bound the work done by the Fourier-Motzkin solver and
//! the certificate search. See `docs/solver-limits.md` for the rationale.

/// Maximum number of hypotheses (`requires` clauses) per proof obligation.
/// Fourier-Motzkin elimination can grow the constraint set doubly
/// exponentially in the number of variables, so inputs past this are refused.
pub const MAX_PREMISES: usize = 12;

/// Maximum number of distinct variables in one proof obligation.
pub const MAX_VARIABLES: usize = 16;

/// Largest absolute integer constant accepted. Keeps every intermediate
/// coefficient far inside the `i64` range used by the solver.
pub const MAX_CONSTANT: i64 = 1 << 40;

/// Largest absolute multiplier the certificate search will try.
pub const MAX_MULTIPLIER: i64 = 4;

/// Upper bound on candidate multiplier vectors the certificate search may
/// enumerate for one goal before giving up.
pub const MAX_SEARCH_STEPS: u64 = 2_000_000;
