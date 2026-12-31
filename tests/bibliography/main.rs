//! `tools/bibliography.py --check` fails, with the name, on each fault of a small sample register.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
fn tools_available() -> bool {
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !tools.is_dir() {
        println!("bibliography tests skipped: tools/ folder is absent");
        return false;
    }
    assert!(
        tools.join("bibliography.py").is_file(),
        "tools/ exists but tools/bibliography.py is absent"
    );
    true
}

#[cfg(test)]
fn write(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A sample tree. `extra` replaces the function register and `gaps` the gap list.
#[cfg(test)]
fn sample(tag: &str, funcs: &str, gaps: &str, first: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bibtest-{}-{tag}", std::process::id()));
    drop(fs::remove_dir_all(&root));
    write(
        &root,
        "src/lib.rs",
        "/// Adds.\npub fn plain(x: f64) -> f64 {\n    x\n}\n\n/// Adds, in bulk.\npub fn plain_u(x: f64) -> f64 {\n    x\n}\n",
    );
    write(
        &root,
        "docs/methods/m.md",
        "# Methods\n\n## plain\n\nDefinition: x.\n\n## other\n\nWhat it does.\n",
    );
    write(
        &root,
        "docs/bibliography/works.toml",
        "[smith2000]\nkind = \"paper\"\nauthors = [\"Smith, A.\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"no\"\n",
    );
    write(&root, "docs/bibliography/functions.toml", funcs);
    write(&root, "docs/missing-citations.txt", gaps);
    write(&root, "docs/bibliography/first-gaps.txt", first);
    let status = Command::new("python3")
        .args(["-I", "tools/bibliography.py", "--write", "--root"])
        .arg(&root)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .unwrap();
    assert!(status.success());
    root
}

#[cfg(test)]
fn check(root: &Path) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/bibliography.py", "--check", "--root"])
        .arg(root)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[cfg(test)]
const PLAIN: &str =
    "[\"plain\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#plain\"\nrefs = []\n";
#[cfg(test)]
const SAME: &str = "[\"plain_u\"]\nkind = \"same-as\"\nof = \"plain\"\n";

#[test]
fn a_complete_sample_passes() {
    if !tools_available() {
        return;
    }
    let root = sample("ok", &format!("{PLAIN}\n{SAME}"), "", "");
    let (ok, text) = check(&root);
    assert!(ok, "{text}");
}

#[test]
fn a_public_function_with_no_entry_fails_and_is_named() {
    if !tools_available() {
        return;
    }
    let root = sample("noentry", PLAIN, "", "");
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(
        text.contains("plain_u: public function has no entry"),
        "{text}"
    );
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    if !tools_available() {
        return;
    }
    let root = sample(
        "done",
        &format!("{PLAIN}\n{SAME}"),
        "plain\twrong\n",
        "plain\n",
    );
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(text.contains("plain: complete, so remove it"), "{text}");
}

#[test]
fn a_gap_name_not_in_first_gaps_fails() {
    if !tools_available() {
        return;
    }
    let open = "[\"plain\"]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#other\"\nrefs = []\n";
    let funcs = format!("{open}\n{SAME}");
    let root = sample(
        "late",
        &funcs,
        "plain\tno derivation\nplain_u\tsame-as\n",
        "plain\n",
    );
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(
        text.contains("plain_u: gap name is not in first-gaps.txt"),
        "{text}"
    );
    let root = sample(
        "listed",
        &funcs,
        "plain\tno derivation\nplain_u\tsame-as\n",
        "plain\nplain_u\n",
    );
    let (ok, text) = check(&root);
    assert!(ok, "{text}");
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    if !tools_available() {
        return;
    }
    let ghost =
        "[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#plain\"\nrefs = []\n";
    let root = sample("ghost", &format!("{PLAIN}\n{SAME}\n{ghost}"), "", "");
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(text.contains("ghost: no such public function"), "{text}");
}

#[test]
fn a_ref_with_no_work_a_missing_via_or_heading_or_locator_fails() {
    if !tools_available() {
        return;
    }
    let bad = "[\"plain\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#nowhere\"\nrefs = [\n  { work = \"nobody1999\", locator = \"p. 1\", read = \"direct\", role = \"formula\" },\n  { work = \"smith2000\", locator = \"p. 2\", read = \"via\", role = \"formula\" },\n  { work = \"smith2000\", locator = \"missing\", read = \"direct\", role = \"formula\" },\n]\n";
    let root = sample(
        "badref",
        &format!("{bad}\n{SAME}"),
        "plain\tx\nplain_u\tx\n",
        "plain\nplain_u\n",
    );
    let (ok, text) = check(&root);
    assert!(!ok);
    for want in [
        "write a heading",
        "names no work",
        "needs `via`",
        "needs a locator",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
}

#[test]
fn a_made_file_is_written_by_the_check_and_not_compared() {
    if !tools_available() {
        return;
    }
    let root = sample("differs", &format!("{PLAIN}\n{SAME}"), "", "");
    write(&root, "docs/pages/bibliography.md", "edited by hand\n");
    let (ok, text) = check(&root);
    assert!(ok, "{text}");
    let page = fs::read_to_string(root.join("docs/pages/bibliography.md")).unwrap();
    assert!(page.starts_with("# Bibliography"), "{page}");
}

#[test]
fn a_spec_citation_may_not_say_more_than_the_register() {
    if !tools_available() {
        return;
    }
    let root = sample("spec", &format!("{PLAIN}\n{SAME}"), "", "");
    write(
        &root,
        "spec/s.yaml",
        "citations:\n  - source: \"Smith 2000\"\n    work: smith2000\n    locator: \"p. 1\"\n    read: direct\n",
    );
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(
        text.contains("says read direct, more than the register"),
        "{text}"
    );
}

#[test]
fn generated_forms_use_the_plain_functions_citations() {
    let root = sample("forms", &format!("{PLAIN}\n{SAME}"), "", "");
    write(
        &root,
        "src/generated/nested/forms.rs",
        "pub fn plain_ratio(x: f64) -> f64 { x }\npub fn plain_f32(x: f32) -> f32 { x }\n",
    );
    let (ok, text) = check(&root);
    assert!(ok, "{text}");
    write(
        &root,
        "src/handwritten.rs",
        "pub fn other_ratio(x: f64) -> f64 { x }\n",
    );
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(
        text.contains("other_ratio: public function has no entry"),
        "{text}"
    );
}
