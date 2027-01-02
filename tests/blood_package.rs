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
    // Given the declarations, when read, then all required fields agree.
    let ws = read("blood/workspace.blood");
    assert!(ws.contains(r#"members: ["hep_spectral", "check", "example", "bench"]"#));
    assert!(ws.contains(r#"toolchain: "0.0.25""#));
    let lib = read("blood/hep_spectral/package.blood");
    assert!(lib.contains(r#"name: "ricemath_hep_spectral""#));
    assert!(lib.contains(r#"version: "0.1.0""#));
    assert!(read("Cargo.toml").contains(r#"version = "0.1.0""#));
    assert!(lib.contains("caps: []"));
    assert!(!lib.contains("deps") && !lib.contains("ffi"));
    let chk = read("blood/check/package.blood");
    assert!(chk.contains(r#"entry: "check.main""#));
    assert!(chk.contains(r#"Dep { name: "ricemath_hep_spectral" }"#));
    assert!(chk.contains("caps: [.Env, .Fs, .Stdio]"));
    assert!(!chk.contains("ffi"));
    // Given the bench package, when read, then it has one dependency, no caps and no ffi.
    let bench = read("blood/bench/package.blood");
    assert!(bench.contains(r#"name: "bench""#));
    assert!(bench.contains(r#"Dep { name: "ricemath_hep_spectral" }"#));
    assert!(bench.contains("caps: []") && !bench.contains("ffi"));
    let source = read("blood/bench/bench.blood");
    assert!(!source.contains("extern"));
    assert!(source.matches("pub fn bench_").count() <= 40);
}

#[test]
fn sources_keep_the_boundaries() {
    if !repository_available() {
        return;
    }
    // Given native source, when inspected, then it keeps the package boundaries.
    for f in ["error.blood", "error_tests.blood"] {
        let s = read(&format!("blood/hep_spectral/{f}"));
        assert!(s.starts_with("namespace ricemath_hep_spectral"));
        assert!(!s.contains("extern") && !s.contains("std.sys.") && !s.contains("ffi"));
        for name in [
            "exp", "exp2", "expm1", "ln", "log1p", "log2", "log10", "pow", "sin", "cos", "sin_cos",
            "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "cbrt", "hypot", "erf",
            "erfc",
        ] {
            assert!(
                !s.contains(&format!("{name}(")),
                "{f}: prohibited call {name}"
            );
        }
    }
    let ig = read(".gitignore");
    assert!(ig.contains("blood/.blood/") && ig.contains("blood/*/.blood/"));
}

#[test]
fn bug_report_has_no_user_page_mark() {
    if !repository_available() {
        return;
    }
    // Given the report, when read, then its purpose and reproduction checklist exist.
    let s = read("blood/COMPILER-BUGS.md");
    assert!(s.starts_with("# ") && !s.contains("<!-- user-page -->"));
    assert!(s.contains("This file records compiler faults found by this port.\n"));
    assert!(s.contains("It gives Blood developers the steps to repeat each fault.\n"));
    for part in [
        "Smallest complete reproducer in a code block",
        "`package.blood`",
        "Exact commands",
        "`blood --version`",
        "Operating system and version",
        "processor architecture",
        "Expected output",
        "Full actual messages",
        "Workaround",
        "sizes tried",
    ] {
        assert!(s.contains(part), "missing report part: {part}");
    }
}
