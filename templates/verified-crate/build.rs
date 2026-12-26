// Proves every theorem in contracts/export.json. If one is not proven the
// build fails and lists the failures. Otherwise one checked stub per theorem
// is written to OUT_DIR.
fn main() {
    if let Err(e) = tpt_mathlib_build::generate("contracts/export.json") {
        panic!("contract check failed:\n{e}");
    }
}
