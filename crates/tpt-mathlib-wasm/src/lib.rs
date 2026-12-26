//! WebAssembly entry points for the browser playground.
//!
//! The ABI is deliberately plain, so no JavaScript glue generator is needed:
//!
//! * `alloc(len) -> ptr` and `dealloc(ptr, len)` manage memory the host writes
//!   its input into.
//! * `run(kind, ptr, len) -> packed` formalises and checks the input. `kind` is
//!   0 for LaTeX and 1 for docstring text. The result is a JSON document, and
//!   `packed` holds `ptr << 32 | len` for it. The host reads it and then calls
//!   `dealloc` on it.
//!
//! The output JSON has `ok`, `error`, `export` (the formalised export, or null)
//! and `report` (per-theorem results, in the same shape as
//! `tpt-mathlib check --format json`).

use tpt_mathlib_agent::{parse_docstring, parse_latex, static_agent::to_export};
use tpt_mathlib_core::{to_json_pretty, Export};
use tpt_mathlib_smt::verify_theorem;
use tpt_mathlib_tools::counterexample;

/// Allocate `len` bytes the host can write into.
#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Free memory from [`alloc`] or from a result of [`run`].
///
/// # Safety
/// `ptr` and `len` must come from one earlier call to `alloc` or `run`, and
/// must not be freed twice.
#[no_mangle]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    // SAFETY: the caller passes back exactly what alloc/run returned.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len) });
}

/// Formalise and check the text at `ptr..ptr+len`. Returns the JSON result,
/// packed as `ptr << 32 | len`.
///
/// # Safety
/// `ptr..ptr+len` must be memory previously returned by `alloc` and written by
/// the host, and the bytes must be valid UTF-8 (invalid UTF-8 is reported as an
/// error, not a panic).
#[no_mangle]
pub unsafe extern "C" fn run(kind: u32, ptr: *const u8, len: usize) -> u64 {
    // SAFETY: the caller guarantees the range is valid for reads.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let text = std::str::from_utf8(bytes)
        .map_err(|e| e.to_string())
        .map(|s| run_text(kind, s));
    let json = match text {
        Ok(v) => v.to_string(),
        Err(e) => serde_json::json!({ "ok": false, "error": e, "export": null, "report": null })
            .to_string(),
    };
    pack(json.into_bytes())
}

fn pack(bytes: Vec<u8>) -> u64 {
    let boxed = bytes.into_boxed_slice();
    let len = boxed.len() as u64;
    let ptr = Box::into_raw(boxed) as *mut u8 as u64;
    (ptr << 32) | len
}

/// The formalise-and-check pipeline on UTF-8 text.
pub fn run_text(kind: u32, text: &str) -> serde_json::Value {
    let export: Result<Export, String> = match kind {
        0 => parse_latex(text).map(to_export).map_err(|e| e.to_string()),
        1 => parse_docstring(text)
            .map(|t| to_export(vec![t]))
            .map_err(|e| e.to_string()),
        other => Err(format!(
            "unknown input kind {other}; use 0 (LaTeX) or 1 (docstring)"
        )),
    };
    let export = match export {
        Ok(e) => e,
        Err(error) => {
            return serde_json::json!({ "ok": false, "error": error, "export": null, "report": null })
        }
    };
    let theorems: Vec<serde_json::Value> = export
        .theorems
        .iter()
        .map(|t| match verify_theorem(t) {
            Ok(v) => serde_json::json!({
                "name": t.name,
                "ok": true,
                "certificates": v.certificates().len(),
                "error": null,
                "counterexample": null,
            }),
            Err(e) => serde_json::json!({
                "name": t.name,
                "ok": false,
                "certificates": 0,
                "error": e.to_string(),
                "counterexample": counterexample::describe(t),
            }),
        })
        .collect();
    let failed = theorems.iter().filter(|t| t["ok"] == false).count();
    let export_json: serde_json::Value =
        serde_json::from_str(&to_json_pretty(&export).unwrap_or_else(|_| "null".into()))
            .unwrap_or(serde_json::Value::Null);
    serde_json::json!({
        "ok": failed == 0,
        "error": null,
        "export": export_json,
        "report": { "checked": theorems.len(), "failed": failed, "theorems": theorems },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proven_latex_reports_ok() {
        let src = "\\begin{theorem}[add_le_add]\n  \\assume{a \\le c}\n  \\assume{b \\le d}\n  \\show{a + b \\le c + d}\n\\end{theorem}";
        let v = run_text(0, src);
        assert_eq!(v["ok"], true);
        assert_eq!(v["report"]["theorems"][0]["name"], "add_le_add");
    }

    #[test]
    fn false_claim_reports_a_counterexample() {
        let src =
            "\\begin{theorem}[gap]\n  \\assume{a \\le c}\n  \\show{a + b \\le c}\n\\end{theorem}";
        let v = run_text(0, src);
        assert_eq!(v["ok"], false);
        assert!(v["report"]["theorems"][0]["counterexample"].is_string());
    }

    #[test]
    fn syntax_errors_come_back_as_data() {
        let v = run_text(0, "\\begin{theorem}\n\\show{a \\le}\n\\end{theorem}");
        assert_eq!(v["ok"], false);
        assert!(v["error"].is_string());
    }

    #[test]
    fn unknown_kind_is_an_error_not_a_panic() {
        assert_eq!(run_text(9, "x")["ok"], false);
    }
}
