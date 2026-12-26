//! Snapshot tests for the generator. Set `UPDATE_SNAPSHOTS=1` to rewrite the
//! files under `tests/snapshots/` after an intentional change.

use std::path::PathBuf;
use tpt_mathlib_core::parse_export;
use tpt_mathlib_ffi::{
    emit_checked_wrapper, emit_exact_checked_wrapper, emit_f64_checked_wrapper, emit_stub,
    ContractChecks, WrapperTarget,
};
use tpt_mathlib_smt::verify_theorem;

const SPINE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/integration/fixtures/spine.json"
);

fn verified_spine() -> tpt_mathlib_smt::VerifiedTheorem {
    let export = parse_export(&std::fs::read_to_string(SPINE).unwrap()).unwrap();
    verify_theorem(&export.theorems[0]).unwrap()
}

fn snapshot_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("snapshots")
        .join(name)
}

fn check_snapshot(name: &str, actual: &str) {
    let path = snapshot_path(name);
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() || !path.exists() {
        std::fs::write(&path, actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        expected.replace("\r\n", "\n"),
        actual.replace("\r\n", "\n"),
        "snapshot {name} differs; rerun with UPDATE_SNAPSHOTS=1 if intended"
    );
}

#[test]
fn stub_debug_assert_snapshot() {
    let out = emit_stub(&verified_spine(), ContractChecks::DebugAssert).unwrap();
    check_snapshot("add_le_add_stub_debug.rs", &out);
}

#[test]
fn stub_fail_closed_snapshot() {
    let out = emit_stub(&verified_spine(), ContractChecks::FailClosed).unwrap();
    check_snapshot("add_le_add_stub_fail_closed.rs", &out);
}

#[test]
fn checked_wrapper_snapshot() {
    let target = WrapperTarget {
        path: "super::target::sum_ab".into(),
        return_type: Some("i64".into()),
    };
    let out = emit_checked_wrapper(&verified_spine(), &target, ContractChecks::FailClosed).unwrap();
    check_snapshot("add_le_add_checked.rs", &out);
}

#[test]
fn exact_checked_wrapper_snapshot() {
    let target = WrapperTarget {
        path: "super::exact_target::sum_ab".into(),
        return_type: Some("::tpt_math_exact::BigRational".into()),
    };
    let out =
        emit_exact_checked_wrapper(&verified_spine(), &target, ContractChecks::FailClosed).unwrap();
    check_snapshot("add_le_add_exact_checked.rs", &out);
}

#[test]
fn debug_checked_wrapper_snapshot() {
    let target = WrapperTarget {
        path: "super::target::sum_ab".into(),
        return_type: Some("i64".into()),
    };
    let out =
        emit_checked_wrapper(&verified_spine(), &target, ContractChecks::DebugAssert).unwrap();
    check_snapshot("add_le_add_debug_checked.rs", &out);
}

#[test]
fn f64_checked_wrapper_snapshot() {
    let target = WrapperTarget {
        path: "super::f64_target::sum_ab".into(),
        return_type: Some("f64".into()),
    };
    let out =
        emit_f64_checked_wrapper(&verified_spine(), &target, ContractChecks::FailClosed).unwrap();
    check_snapshot("add_le_add_f64_checked.rs", &out);
}

#[test]
fn f64_wrapper_rejects_debug_assert_checks() {
    let target = WrapperTarget {
        path: "super::f64_target::sum_ab".into(),
        return_type: Some("f64".into()),
    };
    assert!(
        emit_f64_checked_wrapper(&verified_spine(), &target, ContractChecks::DebugAssert).is_err()
    );
}

#[test]
fn generated_code_contains_no_unsafe() {
    let v = verified_spine();
    let target = WrapperTarget {
        path: "super::target::sum_ab".into(),
        return_type: Some("i64".into()),
    };
    for out in [
        emit_stub(&v, ContractChecks::DebugAssert).unwrap(),
        emit_stub(&v, ContractChecks::FailClosed).unwrap(),
        emit_checked_wrapper(&v, &target, ContractChecks::FailClosed).unwrap(),
        emit_f64_checked_wrapper(&v, &target, ContractChecks::FailClosed).unwrap(),
    ] {
        assert!(
            !out.contains("unsafe"),
            "generated code mentions unsafe:\n{out}"
        );
    }
}

#[test]
fn rejects_bad_target_path() {
    let target = WrapperTarget {
        path: "not a path!".into(),
        return_type: None,
    };
    assert!(emit_checked_wrapper(&verified_spine(), &target, ContractChecks::DebugAssert).is_err());
}
