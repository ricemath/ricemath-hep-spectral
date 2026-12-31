//! The tool check of the gate fails and names a missing tool; no gate script says SKIPPED for one.

#![cfg(unix)]

use std::fs;
use std::process::Command;

fn run(path: &str, tools: &str) -> (bool, String) {
    let script = format!(". tools/require_tools.sh; require_tools {tools}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .env("PATH", path)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("bash runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn missing_tool_fails_and_is_named() {
    let (ok, text) = run("/usr/bin:/bin", "no-such-tool-a bash no-such-tool-b");
    assert!(!ok);
    assert!(text.contains("MISSING TOOL: no-such-tool-a"), "{text}");
    assert!(text.contains("MISSING TOOL: no-such-tool-b"), "{text}");
    assert!(!text.contains("MISSING TOOL: bash"), "{text}");
}

#[test]
fn present_tools_pass() {
    let (ok, text) = run("/usr/bin:/bin", "bash");
    assert!(ok, "{text}");
}

#[test]
fn gate_scripts_do_not_skip_a_missing_tool() {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut files = vec![format!("{root}/tools/gate.sh")];
    for e in fs::read_dir(format!("{root}/tools/gate.d")).expect("gate.d") {
        files.push(e.expect("entry").path().display().to_string());
    }
    for f in files {
        let text = fs::read_to_string(&f).expect("read");
        let hit = text.lines().find(|l| l.contains("SKIPPED"));
        assert!(hit.is_none(), "{f}: {hit:?}");
    }
}
