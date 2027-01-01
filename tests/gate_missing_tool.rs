//! The tool check of the gate fails and names a missing tool; no gate script says SKIPPED for one.

#![cfg(unix)]

use std::fs;
use std::path::Path;
use std::process::Command;

#[cfg(test)]
fn repository_files_present() -> bool {
    let present = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/require_tools.sh")
        .is_file();
    assert!(
        present || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "repository gate tests require tools/require_tools.sh"
    );
    present
}

#[cfg(test)]
fn run(path: &str, tools: &str) -> (Option<i32>, String) {
    let script = format!(". tools/require_tools.sh; require_tools {tools}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .env("PATH", path)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("bash runs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn missing_tool_fails_and_is_named() {
    if !repository_files_present() {
        return;
    }
    let (code, text) = run("/usr/bin:/bin", "no-such-tool-a bash no-such-tool-b");
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("MISSING TOOL: no-such-tool-a"), "{text}");
    assert!(text.contains("MISSING TOOL: no-such-tool-b"), "{text}");
    assert!(!text.contains("MISSING TOOL: bash"), "{text}");
}

#[test]
fn present_tools_pass() {
    if !repository_files_present() {
        return;
    }
    let (code, text) = run("/usr/bin:/bin", "bash");
    assert_eq!(code, Some(0), "{text}");
}

#[test]
fn gate_scripts_do_not_skip_a_missing_tool() {
    if !repository_files_present() {
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let mut files = vec![format!("{root}/tools/gate.sh")];
    for e in fs::read_dir(format!("{root}/tools/gate.d")).expect("gate.d") {
        files.push(e.expect("entry").path().display().to_string());
    }
    for script in [
        "tools/require_tools.sh",
        "tools/lint.sh",
        "csharp/pack.sh",
        "kotlin/gate.sh",
        "php/gate.sh",
        "swift/gate.sh",
        "vb/gate.sh",
    ] {
        files.push(format!("{root}/{script}"));
    }
    for f in files {
        let text = fs::read_to_string(&f).expect("read");
        let hit = text.lines().find(|l| l.contains("SKIPPED"));
        assert!(hit.is_none(), "{f}: {hit:?}");
    }
}

#[test]
fn absent_path_tool_fails_and_is_named() {
    if !repository_files_present() {
        return;
    }
    let (code, text) = run("/no-gate-tools", "bash");
    assert_eq!(code, Some(1), "{text}");
    assert_eq!(text, "MISSING TOOL: bash\n");
}

#[test]
fn package_replay_preserves_msbuild_constants() {
    if !repository_files_present() {
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let script = fs::read_to_string(format!("{root}/csharp/pack.sh")).expect("pack script");
    // Given the replay template, when rendered, then MSBuild constants stay literal.
    let (_, replay) = script
        .split_once("\ncat > \"$out/pkgtest/PackageReplay.csproj\"")
        .expect("project generation");
    let (generation, _) = replay
        .split_once("\ndotnet restore ")
        .expect("package restore");
    let directory =
        std::env::temp_dir().join(format!("hepspectral-package-replay-{}", std::process::id()));
    let package_output = directory.join("package output");
    fs::create_dir_all(package_output.join("pkgtest")).expect("replay directory");
    let out = Command::new("/bin/bash")
        .args([
            "-c",
            &format!("set -eu\ncat > \"$out/pkgtest/PackageReplay.csproj\"{generation}\n"),
        ])
        .env("out", &package_output)
        .env("version", "1")
        .output()
        .expect("bash runs");
    let project = fs::read_to_string(package_output.join("pkgtest/PackageReplay.csproj"));
    fs::remove_dir_all(&directory).expect("remove replay directory");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = project.expect("generated project");
    assert!(text.contains("<DefineConstants>$(DefineConstants);FROM_PACKAGE</DefineConstants>"));
    assert!(text.contains(&format!(
        "<RestorePackagesPath>{}/pkgcache</RestorePackagesPath>",
        package_output.display()
    )));
    assert!(text.contains("Version=\"1\""));
    assert!(!text.contains("PKGCACHE_PATH"));
    assert!(!text.contains("PACKAGE_VERSION"));
}

#[test]
fn absent_module_target_and_toolchain_fail_and_are_named() {
    if !repository_files_present() {
        return;
    }
    let (code, text) = run(
        "/no-gate-tools",
        "perl-module:Absent::Module r-package:absent rust-target:absent rust-toolchain:1.85 ada-project:aunit",
    );
    assert_eq!(code, Some(1), "{text}");
    for name in ["Absent::Module", "absent", "Rust toolchain 1.85", "aunit"] {
        assert!(text.contains(&format!("MISSING TOOL: {name}\n")), "{text}");
    }
    assert_eq!(text.lines().count(), 5);
}

#[test]
fn lint_baseline_requires_ruff() {
    if !repository_files_present() {
        return;
    }
    let out = Command::new("python3")
        .args([
            "-I", "-c",
            "import pathlib, runpy, shutil; check = runpy.run_path('tools/lint/check_lints.py'); shutil.which = lambda name: None; check['ruff_pairs'](pathlib.Path('.'))",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&out.stderr), "MISSING TOOL: ruff\n");
}
