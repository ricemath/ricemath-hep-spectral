//! Each function with a section in `docs/pages/functions.md` is in the validation report
//! or in `NOT_IN_REPORT` with a reason.

/// Documented functions with no reference rows, with the reason. A name here is not in the report.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    ("smear_scratch_len", "helper: a length, no reference rows"),
    (
        "smear_kernel_scratch_len",
        "helper: a length, no reference rows",
    ),
    (
        "smear_kernel",
        "checked by properties and by smear, no own rows",
    ),
    (
        "langaus_mode",
        "no reference rows: checked by the peak property",
    ),
    (
        "compound_poisson_scratch_len",
        "helper: a length, no reference rows",
    ),
    (
        "apply_filter",
        "no reference rows: checked by recovery of a known amplitude and time",
    ),
    (
        "event_isotropy_work_len",
        "helper: a length, no reference rows",
    ),
];

const REPORT: &str = include_str!("../docs/validation-report.json");
const PAGE: &str = include_str!("../docs/pages/functions.md");

fn documented() -> Vec<&'static str> {
    PAGE.lines()
        .filter_map(|l| l.strip_prefix("### "))
        .filter(|n| {
            !n.is_empty()
                && n.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
        .collect()
}

fn in_report(name: &str) -> bool {
    REPORT.contains(&format!("\"name\":\"{name}\""))
}

fn listed(name: &str) -> Option<&'static str> {
    NOT_IN_REPORT.iter().find(|e| e.0 == name).map(|e| e.1)
}

#[test]
fn each_documented_function_is_in_the_report_or_listed_with_a_reason() {
    let names = documented();
    assert!(names.len() > 10, "the page has few sections");
    for name in names {
        // A `_u` function propagates uncertainty: no reference rows, checked by differences.
        let ok =
            in_report(name) || name.ends_with("_u") || listed(name).is_some_and(|r| !r.is_empty());
        assert!(ok, "{name} is neither in the report nor in NOT_IN_REPORT");
    }
}

#[test]
fn a_listed_name_is_not_in_the_report() {
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.is_empty(), "{name} has no reason");
        assert!(!in_report(name), "{name} is in the report and in the list");
    }
}
