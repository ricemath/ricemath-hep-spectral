//! Checks that the compiled packages carry NOTICE with the licence texts of their crates.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

#[test]
fn notice_has_the_libm_section_and_states_mit_only() {
    // Given NOTICE, when read, then it has the marked section and libm is MIT only, not MIT OR Apache-2.0.
    let notice = read("NOTICE");
    assert!(notice.contains("==== Licence texts of the code that compiled packages contain ===="));
    assert!(notice.contains("---- libm 0.2.16 (MIT) ----"));
    assert!(!notice.contains("libm 0.2.16 (MIT OR Apache-2.0)"));
    assert!(
        notice.contains("libm 0.2.16 (https://github.com/rust-lang/libm), licensed under MIT only")
    );
}

#[test]
fn gate_runs_the_notice_check() {
    // Given tools/gate.sh, when read, then it runs the notice tool with --check and ends green.
    let gate = read("tools/gate.sh");
    assert!(gate.contains("python3 -I tools/third_party_notices.py --check"));
    assert!(gate.trim_end().ends_with("printf '\\nGATE GREEN\\n'"));
}

#[test]
fn wheel_and_npm_package_ship_notice() {
    // Given the wheel backend, the npm build and its package file list, when read, then each names NOTICE.
    assert!(read("python/build_backend.py").contains("License-File: NOTICE"));
    assert!(read("python/build_backend.py").contains("\"LICENSE-APACHE\", \"NOTICE\""));
    assert!(read("wasm/build-npm.sh").contains("cp NOTICE LICENSE-MIT LICENSE-APACHE wasm/js/"));
    assert!(read("wasm/js/package.json").contains("\"NOTICE\"]"));
    for line in read(".github/workflows/platform-wheels.yml")
        .lines()
        .filter(|l| l.contains("cp LICENSE-MIT"))
    {
        assert!(line.contains("NOTICE python/"), "{line}");
    }
}

#[test]
fn c_archive_ships_notice() {
    // Given the C release workflow, when read, then the archive staging copies NOTICE.
    assert!(
        read(".github/workflows/c-release.yml")
            .contains("cp LICENSE-MIT LICENSE-APACHE NOTICE \"$package/\"")
    );
}

#[test]
fn copies_match_the_root_notice_when_present() {
    // Given the wheel and npm copies of NOTICE, when they exist, then each equals the root file.
    let root = read("NOTICE");
    for copy in [
        "python/NOTICE",
        "wasm/js/NOTICE",
        "python/LICENSE-MIT",
        "wasm/js/LICENSE-MIT",
        "python/LICENSE-APACHE",
        "wasm/js/LICENSE-APACHE",
    ] {
        let text = read(copy);
        if !text.is_empty() {
            let root_name = copy.rsplit('/').next().unwrap_or(copy);
            assert_eq!(text, read(root_name), "{copy}");
        }
    }
}
