//! The program `fixture_results` prints one line for each fixture row.
#[cfg(test)]
#[path = "../examples/fixture_results.rs"]
mod program;

#[cfg(test)]
const ROWS: &str = include_str!("../../tests/fixtures/values.tsv");

#[cfg(test)]
fn fixture_rows() -> usize {
    ROWS.lines()
        .skip(2)
        .filter(|line| line.split('\t').nth(2) == Some(""))
        .count()
}

#[cfg(test)]
fn lines() -> Vec<String> {
    let report = program::render();
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    report.text.lines().map(str::to_owned).collect()
}

#[cfg(test)]
fn count_r(all: &[String]) -> usize {
    all.iter().filter(|l| l.starts_with("R\t")).count()
}

#[test]
fn the_lines_and_the_exceptions_cover_the_value_fixture_rows() {
    let all = lines();
    assert_eq!(count_r(&all) + program::EXCEPTIONS.len(), fixture_rows());
}

#[test]
fn the_end_line_has_the_count() {
    let all = lines();
    let want = format!("END {}", count_r(&all));
    assert_eq!(all.last(), Some(&want));
}

#[test]
fn each_line_has_eight_fields_and_a_known_shape() {
    let all = lines();
    for line in all.iter().filter(|l| l.starts_with("R\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "{line}");
        assert!(["f64", "f32", "text"].contains(&f[1]), "{line}");
        assert!(f[2].parse::<usize>().is_ok(), "{line}");
        assert!(f[3].contains(':'), "{line}");
        assert!(f[6].parse::<i32>().is_ok(), "{line}");
        assert!(f[4] == "-" || !f[4].is_empty(), "{line}");
        assert!(f[5] == "-" || !f[5].is_empty(), "{line}");
        assert!(f[7] == "-" || !f[7].is_empty(), "{line}");
    }
}

#[test]
fn two_runs_give_equal_text() {
    assert_eq!(program::render().text, program::render().text);
}

#[test]
fn the_program_entry_exists() {
    let entry: fn() -> std::process::ExitCode = program::main;
    core::hint::black_box(entry);
}
