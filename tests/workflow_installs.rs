//! Reads `.github/workflows/` and checks that each job installs what it calls.
//! The folder is absent in the unpacked crate file: the tests then print a note and pass.

use std::{fs, path::PathBuf};

#[cfg(test)]
fn workflows() -> Option<Vec<(String, String)>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("no .github/workflows folder here: skipped");
        return None;
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).expect("workflows folder is readable") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            out.push((
                name,
                fs::read_to_string(&path).expect("workflow is readable"),
            ));
        }
    }
    Some(out)
}

/// Splits a workflow into its jobs: (job name, text).
#[cfg(test)]
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
        } else if in_jobs && !line.starts_with(' ') && !line.trim().is_empty() {
            in_jobs = false;
        } else if in_jobs
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
        {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        }
        if in_jobs && let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

#[cfg(test)]
fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

#[test]
fn each_lib_name_that_is_used_is_defined() {
    // Given each workflow, when a $LIB_ name is used, then it is defined in an env block.
    let Some(all) = workflows() else { return };
    for (file, text) in all {
        let mut used = Vec::new();
        let mut defined = Vec::new();
        for line in text.lines().filter(|l| !is_comment(l)) {
            if let Some((key, _)) = line.trim_start().split_once(':')
                && key.starts_with("LIB_")
                && key
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b == b'_' || b.is_ascii_digit())
            {
                defined.push(key.to_string());
            }
            let mut rest = line;
            while let Some(i) = rest.find("LIB_") {
                let tail = &rest[i..];
                let end = tail
                    .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                    .unwrap_or(tail.len());
                used.push(tail[..end].to_string());
                rest = &tail[end..];
            }
        }
        for name in used {
            assert!(
                defined.contains(&name),
                "{file}: {name} is used and not defined"
            );
        }
    }
}

#[test]
fn each_job_installs_the_programs_it_calls() {
    // Given each job, when it calls cpanm, pytest, javac, java or mvn, then an earlier step installs it.
    let Some(all) = workflows() else { return };
    for (file, text) in all {
        for (job, body) in jobs(&text) {
            let code: String = body
                .lines()
                .filter(|l| !is_comment(l))
                .collect::<Vec<_>>()
                .join("\n");
            let calls = |word: &str, prefix: &str| {
                code.lines().any(|l| {
                    let t = l.trim_start().trim_start_matches("run:").trim_start();
                    t.starts_with(&format!("{prefix}{word} "))
                        || t.starts_with(&format!("{prefix}{word}\n"))
                })
            };
            if calls("cpanm", "") {
                let at = code.find("install -y cpanminus").unwrap_or(usize::MAX);
                assert!(
                    at < code.find("cpanm --").unwrap_or(0),
                    "{file}/{job}: cpanm is not installed first"
                );
                assert!(
                    code.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{file}/{job}: no PERL5LIB"
                );
            }
            if code.contains("-m pytest") || calls("pytest", "") {
                assert!(
                    code.contains("pip install pytest"),
                    "{file}/{job}: pytest is not installed"
                );
            }
            if calls("javac", "") || calls("java", "") || calls("mvn", "") {
                let setup = code
                    .find("actions/setup-java@")
                    .unwrap_or_else(|| panic!("{file}/{job}: no setup-java step"));
                let first = ["javac ", "java ", "mvn "]
                    .iter()
                    .filter_map(|w| code.find(w))
                    .min()
                    .unwrap_or(0);
                assert!(
                    setup < first,
                    "{file}/{job}: setup-java comes after the first use"
                );
            }
            assert!(
                !code.contains("JAVA_HOME_"),
                "{file}/{job}: names a machine Java"
            );
        }
    }
}
