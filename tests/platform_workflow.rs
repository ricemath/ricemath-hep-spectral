//! Checks `.github/workflows/platform-tests.yml`: the Alpine job finds the one `.crate` file
//! with globbing on, and the emulated job registers the emulators before its tests.

#![cfg(test)]

const WORKFLOW: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/.github/workflows/platform-tests.yml"
);
const CRATE_NAME: &str = "ricemath-hep-spectral";

/// Reads the workflow file as text; a missing file is a test failure.
#[cfg(test)]
fn workflow_lines() -> Vec<String> {
    let text = std::fs::read_to_string(WORKFLOW).expect("platform-tests.yml is readable");
    text.lines().map(str::to_owned).collect()
}

/// Returns the Alpine lines from the package-root assignment to the first `.crate` count check.
#[cfg(test)]
fn alpine_find_block(lines: &[String]) -> Vec<String> {
    let start = lines
        .iter()
        .position(|l| l.trim_start().starts_with("package_root="))
        .expect("the Alpine job assigns package_root");
    let end = lines[start..]
        .iter()
        .position(|l| l.contains("if [ \"$#\" -ne 1 ]"))
        .map(|offset| start + offset)
        .expect("the Alpine job checks the .crate count");
    lines[start..=end].to_vec()
}

/// Makes a fresh scratch folder with the given number of `.crate` files under target/package.
#[cfg(test)]
fn scratch_with_crates(name: &str, count: usize) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("platform-workflow-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("target").join("package");
    std::fs::create_dir_all(&package).expect("scratch package folder");
    for i in 0..count {
        std::fs::write(package.join(format!("{CRATE_NAME}-0.1.{i}.crate")), b"x")
            .expect("crate file");
    }
    dir
}

/// Runs the Alpine find-package lines with sh, globbing off on entry as in the job, and returns the exit code.
#[cfg(test)]
fn run_find_block(dir: &std::path::Path) -> i32 {
    let block = alpine_find_block(&workflow_lines());
    let script = format!("set -f\n{}\nexit 0\n", block.join("\n"));
    let status = std::process::Command::new("sh")
        .args(["-eu", "-c", &script])
        .current_dir(dir)
        .env("CRATE_NAME", CRATE_NAME)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .expect("sh runs");
    status.status.code().expect("exit code")
}

#[test]
fn alpine_finds_one_crate_with_globbing_on() {
    let dir = scratch_with_crates("one", 1);
    let code = run_find_block(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, 0, "one .crate file must pass the Alpine find step");
}

#[test]
fn alpine_rejects_no_crate_file() {
    let dir = scratch_with_crates("none", 0);
    let code = run_find_block(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, 1, "no .crate file must fail the Alpine find step");
}

#[test]
fn alpine_rejects_two_crate_files() {
    let dir = scratch_with_crates("two", 2);
    let code = run_find_block(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, 1, "two .crate files must fail the Alpine find step");
}

#[test]
fn emulator_step_comes_before_the_cross_test_step() {
    let lines = workflow_lines();
    let install = lines
        .iter()
        .position(|l| l.contains("tonistiigi/binfmt --install all"))
        .expect("the emulated job registers the emulators");
    let version = lines
        .iter()
        .position(|l| l.contains("tonistiigi/binfmt --version"))
        .expect("the emulated job reads the binfmt version");
    let test = lines
        .iter()
        .position(|l| l.contains("name: Test root package under cross and QEMU"))
        .expect("the emulated test step exists");
    assert!(
        install < version,
        "install must come before the version check"
    );
    assert!(
        version < test,
        "the version check must come before the test step"
    );
}
