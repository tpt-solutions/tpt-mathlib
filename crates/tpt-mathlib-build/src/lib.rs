//! `tpt-mathlib-build`: prove contracts from a `build.rs` script.
//!
//! Call [`generate`] from `build.rs` with the path to an export. Every theorem
//! is proven by the same solver and checker as `tpt-mathlib check`. If any
//! theorem is not proven, the build fails and lists every failure. Otherwise a
//! contract-checked Rust stub for each theorem is written to `OUT_DIR`, as
//! `<theorem>.rs`. Include it with `include!`.
//!
//! ```ignore
//! // build.rs
//! fn main() {
//!     tpt_mathlib_build::generate("contracts/export.json").unwrap();
//! }
//! ```

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use tpt_mathlib_core::parse_export;
use tpt_mathlib_ffi::{emit_stub, ContractChecks};
use tpt_mathlib_smt::verify_theorem;

/// One generated file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    pub theorem: String,
    pub path: PathBuf,
}

#[derive(Debug)]
pub enum BuildError {
    /// The export could not be read.
    Read { path: PathBuf, message: String },
    /// The export is not valid tpt-mathlib JSON.
    Parse { path: PathBuf, message: String },
    /// One or more theorems are not proven. Lists all of them.
    NotProven { failures: Vec<(String, String)> },
    /// Code generation or writing the output failed.
    Output { theorem: String, message: String },
    /// `OUT_DIR` is not set. Call [`generate`] only from a build script.
    NoOutDir,
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::Read { path, message } => {
                write!(f, "cannot read {}: {message}", path.display())
            }
            BuildError::Parse { path, message } => {
                write!(f, "{}: {message}", path.display())
            }
            BuildError::NotProven { failures } => {
                writeln!(f, "{} theorem(s) not proven:", failures.len())?;
                for (name, reason) in failures {
                    writeln!(f, "  {name}: {reason}")?;
                }
                Ok(())
            }
            BuildError::Output { theorem, message } => {
                write!(f, "cannot generate {theorem}: {message}")
            }
            BuildError::NoOutDir => write!(f, "OUT_DIR is not set; call from build.rs"),
        }
    }
}

impl std::error::Error for BuildError {}

/// Prove every theorem in `export_path` and write checked stubs into `out_dir`.
///
/// Nothing is written unless every theorem is proven, so a failed build leaves
/// no partial output behind. Contract checks fail closed (they return `Err`
/// instead of panicking).
pub fn generate_into(
    export_path: &Path,
    out_dir: &Path,
    checks: ContractChecks,
) -> Result<Vec<Generated>, BuildError> {
    let src = fs::read_to_string(export_path).map_err(|e| BuildError::Read {
        path: export_path.to_path_buf(),
        message: e.to_string(),
    })?;
    let export = parse_export(&src).map_err(|e| BuildError::Parse {
        path: export_path.to_path_buf(),
        message: e.to_string(),
    })?;

    // Prove everything first, so a failure writes nothing.
    let mut verified = Vec::new();
    let mut failures = Vec::new();
    for theorem in &export.theorems {
        match verify_theorem(theorem) {
            Ok(v) => verified.push(v),
            Err(e) => failures.push((theorem.name.clone(), e.to_string())),
        }
    }
    if !failures.is_empty() {
        return Err(BuildError::NotProven { failures });
    }

    fs::create_dir_all(out_dir).map_err(|e| BuildError::Output {
        theorem: String::new(),
        message: e.to_string(),
    })?;
    let mut generated = Vec::new();
    for v in &verified {
        let name = v.theorem().name.clone();
        let code = emit_stub(v, checks).map_err(|e| BuildError::Output {
            theorem: name.clone(),
            message: e.to_string(),
        })?;
        let path = out_dir.join(format!("{name}.rs"));
        fs::write(&path, code).map_err(|e| BuildError::Output {
            theorem: name.clone(),
            message: e.to_string(),
        })?;
        generated.push(Generated {
            theorem: name,
            path,
        });
    }
    Ok(generated)
}

/// Build-script entry point: reads `OUT_DIR`, emits `cargo:rerun-if-changed`
/// for the export, and generates fail-closed stubs.
pub fn generate(export_path: impl AsRef<Path>) -> Result<Vec<Generated>, BuildError> {
    let export_path = export_path.as_ref();
    let out_dir = std::env::var_os("OUT_DIR").ok_or(BuildError::NoOutDir)?;
    println!("cargo:rerun-if-changed={}", export_path.display());
    generate_into(export_path, Path::new(&out_dir), ContractChecks::FailClosed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "tpt-mathlib-build-test-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn repo(path: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path)
    }

    #[test]
    fn proven_export_generates_one_checked_stub_per_theorem() {
        let out = scratch("ok");
        let gen = generate_into(
            &repo("tests/integration/fixtures/spine.json"),
            &out,
            ContractChecks::FailClosed,
        )
        .expect("spine is proven");
        assert_eq!(gen.len(), 1);
        let code = fs::read_to_string(&gen[0].path).unwrap();
        assert!(code.contains("pub fn add_le_add"), "{code}");
    }

    #[test]
    fn unproven_theorem_fails_the_build_and_writes_nothing() {
        let out = scratch("bad");
        let err = generate_into(
            &repo("examples/04-not-implied-latex/export.json"),
            &out,
            ContractChecks::FailClosed,
        )
        .unwrap_err();
        match err {
            BuildError::NotProven { failures } => {
                assert_eq!(failures.len(), 1);
                assert_eq!(failures[0].0, "not_implied");
            }
            other => panic!("expected NotProven, got {other}"),
        }
        assert!(!out.exists(), "a failed build must not create output");
    }

    #[test]
    fn missing_export_is_a_read_error() {
        let err = generate_into(
            Path::new("no/such/export.json"),
            &scratch("missing"),
            ContractChecks::FailClosed,
        )
        .unwrap_err();
        assert!(matches!(err, BuildError::Read { .. }));
    }
}
