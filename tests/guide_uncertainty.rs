//! Given the guide on numbers with an uncertainty, when its Rust example runs, then its output is
//! the text block on the page and the code on the page is the code of the example.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// The text of the page, or `None` in the packaged crate, which holds no `docs/guide/` folder.
/// When the folder is there and the page is absent, the test fails.
fn page() -> Option<String> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    if !folder.is_dir() {
        eprintln!("no docs/guide folder here (unpacked crate): test skipped");
        return None;
    }
    Some(
        fs::read_to_string(folder.join("numbers-with-an-uncertainty.md"))
            .expect("page numbers-with-an-uncertainty.md in docs/guide"),
    )
}

/// The text of the fenced block that starts with `fence`, and the one after it.
fn block<'a>(text: &'a str, fence: &str) -> &'a str {
    let start = text.find(fence).expect("block on the page") + fence.len();
    let rest = &text[start..];
    &rest[..rest.find("```").expect("end of block")]
}

#[test]
fn rust_example_prints_the_page_output() {
    let Some(text) = page() else { return };
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let run = Command::new(cargo)
        .args([
            "run",
            "--offline",
            "--locked",
            "-q",
            "--example",
            "uncertainty_guide",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("example runs");
    assert!(run.status.success());
    let after = &text[text.find("```rust\n").expect("rust block")..];
    let output = block(after, "```text\n");
    assert_eq!(String::from_utf8_lossy(&run.stdout), output);
}

#[test]
fn rust_code_on_the_page_is_the_example() {
    let Some(text) = page() else { return };
    let code = block(&text, "```rust\n");
    let source = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/uncertainty_guide.rs"),
    )
    .expect("example source");
    let body = source.split_once("\n\n").expect("header").1;
    assert_eq!(code.trim_end(), body.trim_end());
}

#[test]
fn first_two_sections_explain_the_terms() {
    let Some(text) = page() else { return };
    assert!(text.contains("## A plain call"));
    assert!(text.contains("## Without uncertainty nothing changes"));
    assert!(text.contains("A `std_dev` of 0 is an exact number"));
}
