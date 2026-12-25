//! Workflow contract: an assignment of a command substitution that stands before a command on the
//! same line hides the exit status of the substitution (the job then runs with empty data).

use std::{fs, path::Path};

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// Returns true when the line is `NAME=$(...)` (optionally quoted) followed by another word.
#[cfg(test)]
fn hides_status(line: &str) -> bool {
    let line = line.trim_start();
    let Some(eq) = line.find('=') else {
        return false;
    };
    let name = &line[..eq];
    let is_name = !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !is_name {
        return false;
    }
    let rest = line[eq + 1..].trim_start_matches('"');
    if !rest.starts_with("$(") {
        return false;
    }
    let mut depth = 0_u32;
    let mut end = None;
    for (index, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(index);
                    break;
                }
            }
            _ => {}
        }
    }
    let Some(end) = end else {
        return false;
    };
    rest[end + 1..]
        .trim_start_matches('"')
        .split_whitespace()
        .next()
        .is_some()
}

#[test]
fn command_substitution_is_never_an_assignment_before_a_command() {
    // Given the detector, when it reads a bad, a good and a plain line, then it tells them apart.
    assert!(hides_status(
        r#"HEP="$(cargo run --example x)" python -m unittest"#
    ));
    assert!(hides_status("  VALUE=$(make) make install"));
    assert!(!hides_status(r#"HEP="$(cargo run --example x)""#));
    assert!(!hides_status("python -m unittest discover"));
    assert!(!hides_status(r#"library="${{ matrix.prefix }}x""#));

    // Given the two wheel workflows, when read, then no line hides a command substitution status.
    for path in [
        ".github/workflows/wheels.yml",
        ".github/workflows/platform-wheels.yml",
    ] {
        for (number, line) in read(path).lines().enumerate() {
            assert!(
                !hides_status(line),
                "{path}:{} hides the status of a command substitution: {line}",
                number + 1
            );
        }
    }
}
