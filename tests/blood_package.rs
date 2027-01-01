//! Checks of the native Blood package declarations and source rules.

use std::{fs, path::Path};

#[cfg(test)]
fn repository_available() -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if root.join("blood").is_dir() {
        return true;
    }
    assert!(
        std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "repository tests require blood/"
    );
    // Cargo creates this file only in its package archive. A broken checkout must fail.
    assert!(root.join("Cargo.toml.orig").is_file(), "missing blood/");
    eprintln!("blood_package: the Rust crate package has no blood/: skipped");
    false
}

#[cfg(test)]
fn read(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&full).expect("repository file must be readable")
}

#[test]
fn declarations_match_the_spec() {
    if !repository_available() {
        return;
    }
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
    if !repository_available() {
        return;
    }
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
    if !repository_available() {
        return;
    }
    let s = read("blood/COMPILER-BUGS.md");
    assert!(s.starts_with("# ") && !s.contains("<!-- user-page -->"));
}
