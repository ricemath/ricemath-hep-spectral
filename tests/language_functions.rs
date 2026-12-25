//! Runs `tools/check_language_functions.py`: each language folder has each function of the C header.

#[cfg(test)]
fn run(arg: Option<&str>) -> (bool, String) {
    let mut cmd = std::process::Command::new("python3");
    cmd.arg("-I")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tools/check_language_functions.py"
        ))
        .current_dir(env!("CARGO_MANIFEST_DIR"));
    if let Some(a) = arg {
        cmd.arg(a);
    }
    match cmd.output() {
        Ok(out) => (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        ),
        Err(_) => (false, String::new()),
    }
}

#[test]
fn the_check_passes_and_prints_one_line_for_each_language() {
    let (ok, text) = run(None);
    assert!(ok, "{text}");
    for lang in [
        "go:",
        "python:",
        "wasm:",
        "r:",
        "perl:",
        "java:",
        "csharp:",
        "ada:",
        "fortran:",
        "matlab:",
        "excel:",
        "excel-xll:",
        "cobol:",
    ] {
        assert!(
            text.lines()
                .any(|l| l.starts_with(lang) && l.contains(" functions")),
            "{lang} {text}"
        );
    }
}

#[test]
fn the_self_test_removes_a_function_and_the_check_names_it() {
    let (ok, text) = run(Some("--self-test"));
    assert!(ok, "{text}");
}
