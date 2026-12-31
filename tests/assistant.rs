//! Assistant descriptions, executable examples, search, and installed wheel data.

use std::process::Command;

#[test]
fn installed_assistant_catalog_and_checks() {
    let output = Command::new("python3")
        .args(["-I", "python/check.py", "--assistant"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the installed Python assistant checks");
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("assistant: good"));
}
