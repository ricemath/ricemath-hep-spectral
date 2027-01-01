//! Checks of the native Blood package declarations and source rules.

use std::fs;

fn read(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&full).unwrap_or_default()
}

#[test]
fn declarations_match_the_spec() {
    let ws = read("blood/workspace.blood");
    assert!(ws.contains(r#"members: ["hep_spectral", "check"]"#));
    assert!(ws.contains(r#"toolchain: "0.0.25""#));
    let lib = read("blood/hep_spectral/package.blood");
    assert!(lib.contains(r#"name: "ricemath_hep_spectral""#));
    assert!(lib.contains(r#"version: "0.1.0""#));
    assert!(lib.contains("caps: []"));
    assert!(!lib.contains("deps") && !lib.contains("ffi"));
    let chk = read("blood/check/package.blood");
    assert!(chk.contains(r#"entry: "check.main""#));
    assert!(chk.contains(r#"Dep { name: "ricemath_hep_spectral" }"#));
    assert!(chk.contains("caps: [.Env, .Fs, .Stdio]"));
    assert!(!chk.contains("ffi"));
}

#[test]
fn sources_keep_the_boundaries() {
    for f in ["error.blood", "error_tests.blood"] {
        let s = read(&format!("blood/hep_spectral/{f}"));
        assert!(s.starts_with("namespace ricemath_hep_spectral"));
        assert!(!s.contains("extern") && !s.contains("std.sys.") && !s.contains("ffi"));
    }
    let ig = read(".gitignore");
    assert!(ig.contains("blood/.blood/") && ig.contains("blood/*/.blood/"));
}

#[test]
fn bug_report_has_no_user_page_mark() {
    let s = read("blood/COMPILER-BUGS.md");
    assert!(s.starts_with("# ") && !s.contains("<!-- user-page -->"));
}
