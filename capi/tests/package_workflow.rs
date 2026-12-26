//! The platform workflow tests the unpacked crate package in each of its three jobs.

use std::{fs, path::Path};

#[cfg(test)]
fn workflow() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/platform-tests.yml");
    fs::read_to_string(path).unwrap()
}

#[cfg(test)]
fn job<'a>(text: &'a str, name: &str, next: Option<&str>) -> &'a str {
    let start = text.find(&format!("\n  {name}:\n")).unwrap();
    let rest = &text[start..];
    match next {
        Some(n) => &rest[..rest.find(&format!("\n  {n}:\n")).unwrap()],
        None => rest,
    }
}

#[test]
fn each_job_tests_the_unpacked_package() {
    // Given the workflow, when each job is read, then it unpacks the .crate file and tests it there.
    let text = workflow();
    for (name, next) in [
        ("native", Some("musl")),
        ("musl", Some("emulated")),
        ("emulated", None),
    ] {
        let body = job(&text, name, next);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("unpacked"), "{name}");
    }
    assert!(job(&text, "emulated", None).contains("CROSS_CONFIG"));
}

#[test]
fn native_and_alpine_jobs_check_for_exactly_one_crate_file() {
    // Given the workflow, when the native and Alpine jobs are read, then they check the .crate count.
    let text = workflow();
    for (name, next) in [("native", "musl"), ("musl", "emulated")] {
        assert!(
            job(&text, name, Some(next)).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    // Given the native job, when read, then the Windows folder is converted with cygpath.
    let text = workflow();
    assert!(job(&text, "native", Some("musl")).contains("cygpath -u"));
}

#[test]
fn cross_config_has_the_native_runner_for_s390x_and_powerpc() {
    // Given cross.toml, when read, then the two big targets use the native runner.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/cross.toml");
    let text = fs::read_to_string(path).unwrap();
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = text.find(&format!("[target.{target}]")).unwrap();
        let table = text[at..]
            .lines()
            .skip(1)
            .take_while(|l| !l.starts_with('['))
            .collect::<String>();
        assert!(table.contains("runner = \"native\""), "{target}");
    }
}
