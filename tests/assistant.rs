//! Assistant descriptions, executable examples, search, and installed wheel data.

use std::process::Command;

#[test]
fn installed_assistant_catalog_and_checks() {
    // The unpacked crate has no python3 and no python/ folder: nothing to check there.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("python/check.py").is_file() {
        return;
    }
    let Ok(output) = Command::new("python3")
        .args(["-I", "python/check.py", "--assistant"])
        .current_dir(root)
        .output()
    else {
        return;
    };
    if output.status.code() == Some(127) {
        return;
    }
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("assistant: good"));
}
