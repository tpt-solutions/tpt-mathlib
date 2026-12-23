//! Proof checking, one theorem per task. [`check_all`] runs the tasks on a
//! rayon pool; [`check_all_sequential`] is the single-threaded baseline used
//! by the benchmark.

use rayon::prelude::*;
use tpt_mathlib_core::{Export, Theorem};
use tpt_mathlib_smt::verify_theorem;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckReport {
    pub name: String,
    /// Number of certificates produced, or the reason the proof failed.
    pub result: Result<usize, String>,
}

impl CheckReport {
    pub fn is_ok(&self) -> bool {
        self.result.is_ok()
    }
}

pub fn check_theorem(t: &Theorem) -> CheckReport {
    CheckReport {
        name: t.name.clone(),
        result: verify_theorem(t)
            .map(|v| v.certificates().len())
            .map_err(|e| e.to_string()),
    }
}

/// Check every theorem in parallel. `threads = 0` uses rayon's default.
pub fn check_all(export: &Export, threads: usize) -> Result<Vec<CheckReport>, String> {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(pool.install(|| {
        export
            .theorems
            .par_iter()
            .map(check_theorem)
            .collect::<Vec<_>>()
    }))
}

pub fn check_all_sequential(export: &Export) -> Vec<CheckReport> {
    export.theorems.iter().map(check_theorem).collect()
}
