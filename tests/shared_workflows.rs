//! Repository workflow contracts. The ignore check skips if git is absent.

use std::{fs, path::Path, process::Command};

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn build_and_test_jobs_call_shared_workflows_with_real_package_names() {
    // Given the package manifests, when callers are read, then their inputs match.
    let release = read(".github/workflows/release-ci.yml");
    let wheels = read(".github/workflows/wheels.yml");
    for (text, workflow, tag) in [
        (&release, "platform-tests", "tags: ['v*']"),
        (&wheels, "platform-wheels", "tags: ['py-v*']"),
    ] {
        assert!(text.contains(&format!("uses: ./.github/workflows/{workflow}.yml")));
        assert!(text.contains(tag));
        assert!(text.contains("workflow_dispatch:"));
    }
    // Given the release caller, when read, then it has no publish step.
    assert!(!release.contains("runs-on:"));
    assert!(!release.contains("publish:"));
    assert!(!release.contains("id-token:"));

    assert!(release.contains("c-library-package: ricemath-hep-spectral-capi"));
    assert!(release.contains("crate-name: ricemath-hep-spectral"));
    assert!(release.contains("wasm-package: ricemath-hep-spectral-wasm"));
    for input in [
        "python-package: pyrmathhepspectral",
        "package-kind: ctypes",
        "c-library-package: pyrmathhepspectral-native",
        "library-stem: pyrmathhepspectral_native",
        "c-library-dir: python/native",
        "replay-package: ricemath-hep-spectral",
        "replay-example: python-reference",
        "replay-results-variable: HEP_SPECTRAL_REFERENCE_BITS",
        "test-command: |",
        "set -euo pipefail",
        "export HEP_SPECTRAL_REFERENCE_BITS",
        "HEP_SPECTRAL_REFERENCE_BITS=",
        "cargo run --release --locked -j 2 -p ricemath-hep-spectral --example python-reference",
        "python -m unittest discover -s python/tests -v",
    ] {
        assert!(wheels.contains(input), "missing wheel input: {input}");
    }
    assert!(read("Cargo.toml").contains("name = \"ricemath-hep-spectral\""));
    assert!(read("capi/Cargo.toml").contains("name = \"ricemath-hep-spectral-capi\""));
    assert!(read("wasm/Cargo.toml").contains("name = \"ricemath-hep-spectral-wasm\""));
    assert!(read("python/pyproject.toml").contains("name = \"pyrmathhepspectral\""));
}

#[test]
fn text_checkout_uses_lf_and_native_artifacts_stay_binary() {
    // Given checkout attributes, when text is checked out, then LF is required.
    let attributes = read(".gitattributes");
    assert_eq!(attributes.lines().next(), Some("* text=auto eol=lf"));
    for extension in ["wasm", "whl", "so", "dylib", "dll", "a", "lib"] {
        assert!(
            attributes
                .lines()
                .any(|line| line == format!("*.{extension} binary"))
        );
    }
}

#[test]
fn all_workflow_calls_are_pinned_and_runners_are_current() {
    // Given each workflow, when its uses lines are read, then each pin is full.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(path).unwrap();
        assert!(!text.contains("macos-13"));
        assert!(!text.contains("macos-14"));
        for line in text.lines().filter(|line| line.contains("uses:")) {
            assert_uses_line_is_acceptable(line);
        }
    }
}

#[cfg(test)]
fn assert_uses_line_is_acceptable(line: &str) {
    let target = line.split_once("uses:").unwrap().1.trim();
    let target = target.split_whitespace().next().unwrap_or("");
    assert!(
        !target.contains("ricemath"),
        "names a ricemath repository: {line}"
    );
    if target.starts_with("./") {
        return;
    }
    let (_, pin) = target
        .split_once('@')
        .unwrap_or_else(|| panic!("no commit id: {line}"));
    assert_eq!(pin.len(), 40, "pin is not 40 characters: {line}");
    assert!(
        pin.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "pin is not hex: {line}"
    );
}

#[test]
fn uses_check_rejects_ricemath_repositories_and_short_pins() {
    // Given bad uses lines, when checked, then each one fails.
    let bad = [
        "    uses: ricemath/ricemath-beams/.github/workflows/x.yml@cf8d8115f098bbce09c3b430c688cb653932723a",
        "      - uses: actions/checkout@v4",
        "      - uses: actions/checkout",
    ];
    for line in bad {
        assert!(
            std::panic::catch_unwind(|| assert_uses_line_is_acceptable(line)).is_err(),
            "{line}"
        );
    }
    assert_uses_line_is_acceptable("    uses: ./.github/workflows/platform-tests.yml");
}

#[test]
fn generated_python_build_output_is_ignored() {
    // Given generated Python files, when git checks them, then checkout rules ignore them.
    let output = match Command::new("git")
        .args(["check-ignore", "--no-index", "python/build/generated.whl"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            panic!("MISSING TOOL: git");
        }
        Err(error) => panic!("cannot run git: {error}"),
    };
    assert!(
        output.status.success(),
        "generated Python output must be ignored"
    );
    assert_eq!(output.stdout, b"python/build/generated.whl\n");
}

#[test]
fn version_is_0_1_0_and_the_crate_can_be_published() {
    // Given the manifests, when read, then the version is 0.1.0 and publish = false is gone.
    let root = read("Cargo.toml");
    assert!(root.contains("version = \"0.1.0\""));
    assert!(!root.contains("publish = false"));
    assert!(root.contains("include = [\"/src/**\""));
    for path in [
        "capi/Cargo.toml",
        "wasm/Cargo.toml",
        "python/native/Cargo.toml",
    ] {
        assert!(read(path).contains("version = \"0.1.0\""), "{path}");
    }
    let shown = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&shown.stdout).contains("## 0.1.0 - 2026-12-24"));
}

#[test]
fn wheels_publish_job_runs_on_py_tags_only() {
    let wheels = read(".github/workflows/wheels.yml");
    // Given the wheels caller, when read, then only the publish job runs on a py-v tag with the pypi environment.
    assert!(!wheels.contains("tags: ['v*']"));
    let publish = wheels.split("\n  publish:").nth(1).unwrap_or("");
    assert!(publish.contains("needs: wheels"));
    assert!(publish.contains("if: startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(publish.contains("environment: pypi"));
    assert!(publish.contains("id-token: write"));
    assert_eq!(wheels.matches("id-token:").count(), 1);
}

// D3.28 (F7): no public call takes a writer, so `Error::Write` is a reserved variant. The reason
// is written in its doc comment, and the C header and the Go module name its code.
#[test]
fn error_write_is_a_documented_reserved_variant() {
    let e = std::fs::read_to_string("src/error.rs").unwrap();
    assert!(e.contains("reserved for a later writer API"));
    let h = std::fs::read_to_string("capi/include/ricemath_hep_spectral.h").unwrap();
    assert!(h.contains("Write") || h.contains("WRITE"));
    assert!(
        std::fs::read_to_string("go/errors.go")
            .unwrap()
            .contains("ErrWrite")
    );
}

// D1.16 (F8): the root manifest has no `publish = false` (the release rows publish it), so
// PLAN.md:3 must not claim it for the root crate.
#[test]
fn root_manifest_and_plan_agree_on_publish() {
    let t = std::fs::read_to_string("Cargo.toml").unwrap();
    assert!(!t.contains("publish = false"));
    let plan = std::fs::read_to_string("PLAN.md").unwrap();
    let line3 = plan.lines().nth(2).unwrap();
    assert!(line3.contains("Nothing is published yet"));
    assert!(line3.contains("no `publish = false`"));
}

// Given the verification report, when a finding is repaired or deferred, then its
// follow-up names evidence or a specific limit for every skipped or failed statement.
#[test]
fn verification_followups_cover_every_open_statement() {
    let report = std::fs::read_to_string("docs/sverif/report.md").unwrap();
    let followups = std::fs::read_to_string("docs/sverif/followups.md").unwrap();
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        let columns: Vec<_> = line.split('|').map(str::trim).collect();
        if columns[2] == "SKIPPED" || columns[2] == "no" {
            assert!(followups.contains(columns[1]), "missing {}", columns[1]);
        }
    }
    for finding in ["F4", "F7", "F8"] {
        assert!(followups.contains(&format!("{finding} repaired")));
    }
    assert!(!followups.contains("cannot do offline"));
}

