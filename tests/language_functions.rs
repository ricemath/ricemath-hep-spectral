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
fn the_check_passes_and_prints_one_summary_line() {
    let (ok, text) = run(None);
    assert!(ok, "{text}");
    assert!(
        text.starts_with("languages: good, ") && text.contains(" functions, 13 languages"),
        "{text}"
    );
}

#[test]
fn the_self_test_removes_a_function_and_the_check_names_it() {
    let (ok, text) = run(Some("--self-test"));
    assert!(ok, "{text}");
}

#[test]
fn each_chosen_function_has_a_simd_decision_and_reason() {
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/benchmarks.md"))
        .unwrap();
    for name in ["langaus_pdf_batch", "langaus_cdf_batch"] {
        let prefix = format!("| `{name}` | No | ");
        let row = page.lines().find(|line| line.starts_with(&prefix)).unwrap();
        assert_ne!(row.trim_start_matches(&prefix).trim_matches([' ', '|']), "");
    }
    assert!(page.contains("`exp`, `log`, `sin` and `cos`"));
    assert!(page.contains("They are whole-array algorithms"));
    assert!(page.contains("measured no speed of a batch call"));
}
