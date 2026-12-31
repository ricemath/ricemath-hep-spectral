//! Given each complete example of docs/pages/examples.md, when its program runs, then its output is
//! the text that the page shows under it, and the page shows the program text.

use std::process::Command;

const PAGE: &str = include_str!("../docs/pages/examples.md");
const NAMES: [&str; 3] = ["daily_smear", "daily_pileup", "daily_tune"];

/// The text of the fenced block that follows `marker`, without its fence lines.
fn block_after<'a>(marker: &str, fence: &str) -> &'a str {
    let at = PAGE.find(marker).expect("marker on the page");
    let rest = &PAGE[at..];
    let open = rest.find(fence).expect("fence") + fence.len();
    let body = &rest[open..];
    &body[..body.find("```").expect("closing fence")]
}

#[test]
fn each_example_prints_what_the_page_shows() {
    for name in NAMES {
        let out = Command::new(env!("CARGO"))
            .args(["run", "--offline", "--locked", "--quiet", "--example", name])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("run the example");
        assert!(
            out.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let shown = block_after(&format!("<!-- example-output: {name} -->"), "```text\n");
        assert_eq!(String::from_utf8_lossy(&out.stdout), shown, "{name}");
    }
}

#[test]
fn the_page_shows_the_program_text_of_each_example() {
    for name in NAMES {
        let path = format!("{}/examples/{name}.rs", env!("CARGO_MANIFEST_DIR"));
        let src = std::fs::read_to_string(path).expect("example file");
        assert!(
            PAGE.contains(&src),
            "{name}: the page text differs from the file"
        );
    }
}

#[test]
fn the_page_has_at_least_three_examples_with_units() {
    assert!(PAGE.matches("<!-- example-output:").count() >= 3);
    assert!(PAGE.contains("GeV") && PAGE.contains("per turn"));
}
