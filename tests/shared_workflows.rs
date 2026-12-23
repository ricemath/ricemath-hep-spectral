//! Repository workflow contracts. The ignore check skips if git is absent.

use std::{fs, path::Path};

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn build_and_test_jobs_call_shared_workflows_with_real_package_names() {
    // Given the package manifests, when callers are read, then their inputs match.
    let release = read(".github/workflows/release-ci.yml");
    let wheels = read(".github/workflows/wheels.yml");
    let revision = "cf8d8115f098bbce09c3b430c688cb653932723a";
    for (text, workflow) in [(&release, "platform-tests"), (&wheels, "platform-wheels")] {
        assert!(text.contains(&format!(
            "uses: ricemath/ricemath-beams/.github/workflows/{workflow}.yml@{revision}"
        )));
        assert!(text.contains("tags: ['v*']"));
        assert!(text.contains("workflow_dispatch:"));
        assert!(!text.contains("runs-on:"));
        assert!(!text.contains("publish:"));
        assert!(!text.contains("id-token:"));
    }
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
        "test-command: >-",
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
            let (_, rest) = line.split_once('@').unwrap();
            let pin = rest.split_whitespace().next().unwrap();
            assert_eq!(pin.len(), 40);
            assert!(pin.bytes().all(|byte| byte.is_ascii_hexdigit()));
        }
    }
}

#[test]
fn generated_python_build_output_is_ignored() {
    // Given generated Python files, when git checks them, then checkout rules ignore them.
    let output = match std::process::Command::new("git")
        .args(["check-ignore", "--no-index", "python/build/generated.whl"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("SKIPPED: git is not installed; cannot check generated file rules");
            return;
        }
        Err(error) => panic!("cannot run git: {error}"),
    };
    assert!(
        output.status.success(),
        "generated Python output must be ignored"
    );
    assert_eq!(output.stdout, b"python/build/generated.whl\n");
}
