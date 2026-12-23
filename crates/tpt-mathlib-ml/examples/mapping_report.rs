//! Prints the mapping report for a tpt-ml-proven checkout.
//!
//! Usage: `cargo run -p tpt-mathlib-ml --example mapping_report -- [ROOT]`
//! where ROOT defaults to `../tpt-ml-proven`, relative to the workspace root.

use std::path::{Path, PathBuf};
use tpt_mathlib_ml::{analyse, report, tptc};

fn main() {
    let root: PathBuf = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("../tpt-ml-proven"));
    let dir = root.join("docs/contracts");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|e| e.expect("readable entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "tptc"))
        .collect();
    files.sort();

    let mut reports = Vec::new();
    for path in &files {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
        let src = std::fs::read_to_string(path).expect("readable contract");
        let contract = tptc::parse(name, &src).unwrap_or_else(|e| panic!("{name}: {e}"));
        reports.extend(analyse(&contract, Path::new(&root)));
    }
    print!("{}", report::render(&reports));
}
