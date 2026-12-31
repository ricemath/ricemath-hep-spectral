//! Given each task guide of `docs/guide/`, when its examples run, then each output is the text
//! block under the code, and the Rust code on the page is the code of its example program.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const GUIDES: [&str; 4] = [
    "blur-a-curve",
    "energy-loss-shape",
    "pile-up-energy",
    "event-shape",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The page text, or `None` in the unpacked crate, which has no `docs/guide/` folder.
/// When the folder is there and the page is absent, the test fails.
fn page(name: &str) -> Option<String> {
    let folder = root().join("docs/guide");
    if !folder.is_dir() {
        eprintln!("no docs/guide folder here (unpacked crate): test skipped");
        return None;
    }
    Some(fs::read_to_string(folder.join(format!("{name}.md"))).expect("guide page"))
}

/// The code and the output of the first block pair `fence` + text on the page.
fn pair<'a>(text: &'a str, fence: &str) -> (&'a str, &'a str) {
    let start = text.find(fence).expect("code block") + fence.len();
    let rest = &text[start..];
    let end = rest.find("```\n").expect("end of code");
    let after = &rest[end..];
    let out_start = after.find("```text\n").expect("output block") + "```text\n".len();
    let out = &after[out_start..];
    (
        &rest[..end],
        &out[..out.find("```").expect("end of output")],
    )
}

#[test]
fn rust_example_prints_the_page_output() {
    for name in GUIDES {
        let Some(text) = page(name) else { return };
        let (code, expected) = pair(&text, "```rust\n");
        let path = root().join(format!("examples/guide_{name}.rs"));
        let source = fs::read_to_string(&path).expect("example source");
        let body = source.split_once("\n\n").expect("header").1;
        assert_eq!(code.trim_end(), body.trim_end(), "{name}: code differs");
        let run = Command::new(env!("CARGO"))
            .args(["run", "--offline", "--locked", "-q", "--example"])
            .arg(format!("guide_{name}"))
            .current_dir(root())
            .output()
            .expect("example runs");
        assert!(run.status.success(), "{name}: example failed");
        assert_eq!(String::from_utf8_lossy(&run.stdout), expected, "{name}");
    }
}

#[test]
fn python_example_prints_the_same_output() {
    for name in GUIDES {
        let Some(text) = page(name) else { return };
        let (code, expected) = pair(&text, "```python\n");
        let (_, rust_out) = pair(&text, "```rust\n");
        assert_eq!(expected, rust_out, "{name}: Python and Rust outputs differ");
        let probe = Command::new("python3")
            .args(["-I", "-c", "import pyrmathhepspectral"])
            .env("PYTHONPATH", root().join("python"))
            .output();
        if !probe.is_ok_and(|o| o.status.success()) {
            eprintln!("{name}: pyrmathhepspectral not importable: Python run skipped");
            continue;
        }
        let run = Command::new("python3")
            .args(["-I", "-c", code])
            .env("PYTHONPATH", root().join("python"))
            .output()
            .expect("python runs");
        assert!(run.status.success(), "{name}: python failed");
        assert_eq!(String::from_utf8_lossy(&run.stdout), expected, "{name}");
    }
}

#[test]
fn each_guide_has_the_parts_and_the_index_links_it() {
    let Some(index) = page("index") else { return };
    for name in GUIDES {
        assert!(
            index.contains(&format!("({name}.md)")),
            "{name} not in index"
        );
        let text = page(name).expect("page");
        for part in ["## Inputs", "## Errors", "## Pitfalls", "## Related"] {
            assert!(text.contains(part), "{name}: no {part}");
        }
    }
    assert!(index.contains("## Which function do I need?"));
    assert!(index.contains("(numbers-with-an-uncertainty.md)"));
}
