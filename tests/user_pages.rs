//! Given a user page, when `tools/check_pages.py` runs, then it fails for a page without the footer
//! and it passes for the pages of this repository.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run_check(tree: &Path) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(tree.join("tools/check_pages.py"))
        .output()
        .expect("python3 runs")
}

/// Copy the check and the three needed pages into a new folder; return the folder.
fn scratch(name: &str) -> PathBuf {
    let tree = std::env::temp_dir().join(format!("user_pages_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tree);
    fs::create_dir_all(tree.join("tools")).expect("tools folder");
    fs::create_dir_all(tree.join("docs/pages")).expect("pages folder");
    fs::copy(
        root().join("tools/check_pages.py"),
        tree.join("tools/check_pages.py"),
    )
    .expect("copy");
    for page in [
        "README.md",
        "docs/pages/functions.md",
        "docs/pages/under-construction.md",
    ] {
        fs::copy(root().join(page), tree.join(page)).expect("copy page");
    }
    tree
}

#[test]
fn the_pages_of_this_repository_pass() {
    let out = run_check(&root());
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("user pages: ok"));
}

#[test]
fn a_page_without_the_footer_fails_and_is_named() {
    let tree = scratch("footer");
    assert!(run_check(&tree).status.success());
    let page = tree.join("docs/pages/functions.md");
    let text = fs::read_to_string(&page).expect("read");
    let cut = text.rfind("\n---\n").expect("footer rule");
    fs::write(&page, &text[..cut]).expect("write");
    let out = run_check(&tree);
    let _ = fs::remove_dir_all(&tree);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("docs/pages/functions.md: missing: justanyone.com"),
        "{err}"
    );
}

#[test]
fn readme_has_the_user_sections_and_no_work_text() {
    let text = fs::read_to_string(root().join("README.md")).expect("read");
    assert!(text.starts_with("# ricemath-hep-spectral\n"));
    for part in [
        "\n## Install\n",
        "\n## Quick start\n",
        "\n## Functions\n",
        "\n## Release notes\n",
    ] {
        assert!(text.contains(part), "missing {part}");
    }
    assert!(text.contains("docs/pages/functions.md"));
    assert!(!text.contains("PLAN.md"));
}
