//! Runs `tools/gate_scope.py --self-test`: the review gate leaves out only the steps of the languages that did not change.

#[test]
fn the_gate_scope_self_test_passes() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/gate_scope.py");
    let required = std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1");
    if !std::path::Path::new(script).exists() {
        assert!(!required, "repository tests require tools/gate_scope.py");
        eprintln!(
            "gate_scope: tools/gate_scope.py is not here (the crate package has no tools/): skipped"
        );
        return;
    }
    let Ok(out) = std::process::Command::new("python3")
        .args(["-I", script, "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    else {
        assert!(!required, "MISSING TOOL: python3");
        eprintln!("gate_scope: python3 is not installed: skipped");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "self-test failed: {text}");
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output: {text}"
    );
}
