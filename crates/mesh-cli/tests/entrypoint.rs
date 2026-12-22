#![cfg(all(target_os = "linux", target_arch = "x86_64"))]
use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::TempDir;
fn invoke(args: &[&str], cut: Option<&str>) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_mesh-net"));
    c.args(args).env_remove("MESH_TEST_CUT");
    if let Some(f) = cut {
        c.env("MESH_TEST_CUT", f);
    }
    c.output().unwrap()
}
fn ok(args: &[&str]) -> Output {
    let r = invoke(args, None);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    r
}
fn val(args: &[&str]) -> Value {
    serde_json::from_slice(&ok(args).stdout).unwrap()
}
fn state() -> (TempDir, String) {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("state").to_str().unwrap().to_owned();
    val(&["init", &p]);
    (t, p)
}
fn run(p: &str, id: &str) -> Value {
    val(&["fixture", p, id, "--allow-synthetic-fixture"])
}
#[test]
fn consent_required_and_scope_is_fixed() {
    let (_t, p) = state();
    for args in [
        vec!["fixture", &p, "x"],
        vec!["fixture", &p, "../bad", "--allow-synthetic-fixture"],
        vec!["listen", "0.0.0.0:8000"],
    ] {
        assert!(!invoke(&args, None).status.success());
    }
    val(&["pause", &p]);
    assert!(
        !invoke(&["fixture", &p, "job", "--allow-synthetic-fixture"], None)
            .status
            .success()
    );
    val(&["resume", &p]);
    assert_eq!(run(&p, "job")["phase"], "PUBLISHED");
}
#[test]
fn publishes_exact_fixture_once_through_independent_reader() {
    let (_t, p) = state();
    let a = run(&p, "order");
    assert_eq!(a["root"], mesh_core::FIXTURE_SHA);
    assert_eq!(a["events"].as_array().unwrap().len(), 3);
    assert_eq!(run(&p, "order")["events"], a["events"]);
    assert_eq!(val(&["cancel", &p, "order"])["phase"], "PUBLISHED");
    let bytes = ok(&["get", &p, "order"]).stdout;
    mesh_core::validate_fixture(&bytes).unwrap();
    let mut shuffled = bytes.clone();
    for i in 0..4 {
        shuffled.swap(i + 4, i + 12)
    }
    assert!(mesh_core::validate_fixture(&shuffled).is_err());
    let encrypted = fs::read(Path::new(&p).join("objects/order.enc")).unwrap();
    assert_ne!(encrypted, &bytes[..]);
}
#[test]
fn lost_pin_never_becomes_readable_or_recomputed() {
    let (_t, p) = state();
    run(&p, "pin");
    fs::remove_file(Path::new(&p).join("objects/pin.enc")).unwrap();
    let s = val(&["status", &p, "pin"]);
    assert_eq!(s["phase"], "PUBLISHED");
    assert_eq!(s["reader_health"], "unreadable-now");
    assert!(!invoke(&["get", &p, "pin"], None).status.success());
    assert_eq!(run(&p, "pin")["reader_health"], "unreadable-now");
}
#[test]
fn cross_job_ciphertext_substitution_fails() {
    let (_t, p) = state();
    run(&p, "a");
    run(&p, "b");
    let d = Path::new(&p).join("objects");
    fs::copy(d.join("a.enc"), d.join("b.enc")).unwrap();
    assert!(!invoke(&["get", &p, "b"], None).status.success());
}
#[test]
fn missing_key_never_regenerates_or_publishes() {
    let (_t, p) = state();
    run(&p, "a");
    let key = Path::new(&p).join("owner.key");
    fs::remove_file(&key).unwrap();
    assert!(!invoke(&["get", &p, "a"], None).status.success());
    assert!(
        !invoke(&["fixture", &p, "b", "--allow-synthetic-fixture"], None)
            .status
            .success()
    );
    assert!(!key.exists());
    assert!(!invoke(&["init", &p], None).status.success());
}
#[test]
fn oversize_and_ambiguous_control_rejected() {
    let t = tempfile::tempdir().unwrap();
    let q = t.path().join("plan.json");
    for s in [
        "{}".repeat(33_000),
        r#"{"gpus":0,"gpus":1}"#.into(),
        r#"{"not_in_schema":true}"#.into(),
    ] {
        fs::write(&q, s).unwrap();
        assert!(
            !invoke(&["plan", "--file", q.to_str().unwrap()], None)
                .status
                .success()
        );
    }
}
#[test]
fn planner_full_audit_is_not_a_speedup() {
    let a = val(&["plan", "full"]);
    assert_eq!(a["selected"]["path"], "trusted-direct");
    assert_eq!(a["selected"]["total_s"], 5000.);
    let b = val(&["plan", "mandatory"]);
    assert!(b["selected"].is_null());
}
#[cfg(feature = "fault-injection")]
#[test]
fn durable_cut_points_do_not_duplicate_publication() {
    for cut in ["grant", "claim", "sealed", "staged", "published"] {
        let (_t, p) = state();
        let r = invoke(
            &["fixture", &p, "x", "--allow-synthetic-fixture"],
            Some(cut),
        );
        assert_eq!(r.status.code(), Some(77), "{cut}");
        let got = run(&p, "x");
        let want = if ["staged", "published"].contains(&cut) {
            "PUBLISHED"
        } else {
            "UNKNOWN"
        };
        assert_eq!(got["phase"], want, "{cut}");
        assert!(
            got["events"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|e| e["phase"] == "PUBLISHED")
                .count()
                <= 1
        );
        if want == "UNKNOWN" {
            assert!(!invoke(&["get", &p, "x"], None).status.success());
        }
        if cut == "claim" {
            assert!(
                !invoke(&["fixture", &p, "y", "--allow-synthetic-fixture"], None)
                    .status
                    .success()
            )
        }
    }
}
#[cfg(feature = "fault-injection")]
#[test]
fn cancel_fences_a_staged_candidate() {
    let (_t, p) = state();
    assert_eq!(
        invoke(
            &["fixture", &p, "x", "--allow-synthetic-fixture"],
            Some("staged")
        )
        .status
        .code(),
        Some(77)
    );
    assert_eq!(val(&["cancel", &p, "x"])["phase"], "CANCELLED");
    assert_eq!(run(&p, "x")["phase"], "CANCELLED");
    assert!(!invoke(&["get", &p, "x"], None).status.success());
}
#[cfg(feature = "fault-injection")]
#[test]
fn missing_pin_before_publication_blocks_commit() {
    let (_t, p) = state();
    assert_eq!(
        invoke(
            &["fixture", &p, "x", "--allow-synthetic-fixture"],
            Some("staged")
        )
        .status
        .code(),
        Some(77)
    );
    fs::remove_file(Path::new(&p).join("objects/x.enc")).unwrap();
    assert!(
        !invoke(&["fixture", &p, "x", "--allow-synthetic-fixture"], None)
            .status
            .success()
    );
    assert_eq!(val(&["status", &p, "x"])["phase"], "FAILED");
}
