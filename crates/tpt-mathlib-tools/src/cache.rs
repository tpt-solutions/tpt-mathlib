//! Content-addressed cache of proof certificates for `check --cache DIR`.
//!
//! An entry is keyed by the theorem's canonical JSON. A hit is never trusted
//! on its own. Each stored certificate must have the theorem's own premises
//! and one of the theorem's split goals, and it must pass the independent
//! checker. A corrupt, swapped or hand-edited entry therefore costs a
//! re-proof. It can never produce a verdict the checker would not give.
//!
//! Failed proofs are not cached. They are cheap to recompute, and caching them
//! would make a fixed solver or a relaxed limit look like the old answer.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use tpt_mathlib_core::Theorem;
use tpt_mathlib_smt::certificate::{check_certificate, Certificate};
use tpt_mathlib_smt::rows::split_goal;
use tpt_mathlib_smt::verify_theorem;

use crate::check::CheckReport;

/// 64-bit FNV-1a. Used only to name cache files. A collision is harmless,
/// because a lookup re-checks the entry against the theorem.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Whether `certs` is a complete, checker-accepted proof of `theorem`.
fn certificates_prove(theorem: &Theorem, certs: &[Certificate]) -> bool {
    let goals: Vec<_> = theorem
        .contract
        .ensures
        .iter()
        .flat_map(split_goal)
        .collect();
    if certs.len() != goals.len() {
        return false;
    }
    certs.iter().zip(goals).all(|(cert, goal)| {
        cert.premises == theorem.contract.requires
            && cert.goal == goal
            && check_certificate(cert).is_ok()
    })
}

/// A directory of certificate files, one per theorem.
#[derive(Debug, Clone)]
pub struct ProofCache {
    dir: PathBuf,
}

impl ProofCache {
    /// Open (and create, if needed) the cache directory.
    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(ProofCache { dir })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path_for(&self, theorem: &Theorem) -> io::Result<PathBuf> {
        let canonical = serde_json::to_vec(theorem)?;
        Ok(self.dir.join(format!("{:016x}.json", fnv1a(&canonical))))
    }

    /// The certificates for `theorem`, if the cache holds a proof that the
    /// checker accepts for this exact theorem. Anything else is a miss.
    pub fn lookup(&self, theorem: &Theorem) -> Option<Vec<Certificate>> {
        let path = self.path_for(theorem).ok()?;
        let text = fs::read_to_string(path).ok()?;
        let certs: Vec<Certificate> = serde_json::from_str(&text).ok()?;
        certificates_prove(theorem, &certs).then_some(certs)
    }

    /// Store the certificates for a theorem that has just been proven.
    pub fn store(&self, theorem: &Theorem, certs: &[Certificate]) -> io::Result<()> {
        let path = self.path_for(theorem)?;
        let text = serde_json::to_string_pretty(certs)?;
        fs::write(path, format!("{text}\n"))
    }
}

/// Check every theorem, using the cache where it holds a verified proof.
/// Sequential, because the cache is the speed-up here.
pub fn check_cached(export: &tpt_mathlib_core::Export, cache: &ProofCache) -> Vec<CheckReport> {
    export
        .theorems
        .iter()
        .map(|t| {
            if let Some(certs) = cache.lookup(t) {
                return CheckReport {
                    name: t.name.clone(),
                    result: Ok(certs.len()),
                };
            }
            match verify_theorem(t) {
                Ok(verified) => {
                    if let Err(e) = cache.store(t, verified.certificates()) {
                        eprintln!("warning: cannot cache {}: {e}", t.name);
                    }
                    CheckReport {
                        name: t.name.clone(),
                        result: Ok(verified.certificates().len()),
                    }
                }
                Err(e) => CheckReport {
                    name: t.name.clone(),
                    result: Err(e.to_string()),
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_matches_reference_value() {
        // Reference: FNV-1a 64 of "a".
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    }
}
