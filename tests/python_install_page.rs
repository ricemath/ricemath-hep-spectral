//! Given the Python page, when it is read, then its install section starts with
//! `pip install pyrmathhepspectral`, it does not say the package is not published,
//! and the source build copies `NOTICE` before it runs the build backend.

use std::fs;
use std::path::PathBuf;

/// Read the page; return None when the crate is unpacked without the `python/` folder.
fn page() -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("python/README.md");
    if !path.is_file() {
        eprintln!("SKIPPED: python/README.md is not in this crate package");
        return None;
    }
    Some(fs::read_to_string(path).expect("python/README.md is readable"))
}

/// Return the text of the `## <heading>` section, up to the next `## ` heading.
fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let start = text.find(heading).expect("the section heading");
    let rest = &text[start..];
    let end = rest[3..].find("\n## ").map_or(rest.len(), |i| i + 3);
    &rest[..end]
}

/// True when the text has the install command of the package index release in a `sh` block.
fn has_install_line(text: &str) -> bool {
    text.contains("```sh\npip install pyrmathhepspectral\n```")
}

#[test]
fn install_section_has_the_pypi_command() {
    let Some(text) = page() else { return };
    assert!(has_install_line(section(&text, "## Install")));
}

#[test]
fn install_check_fails_when_the_install_line_is_missing() {
    let without = "## Install\n\nBuild from the repository.\n\n## Use\n";
    assert!(!has_install_line(section(without, "## Install")));
}

#[test]
fn page_does_not_say_the_package_is_not_published() {
    let Some(text) = page() else { return };
    let text = text.to_lowercase();
    assert!(!text.contains("not published"));
}

#[test]
fn source_build_copies_notice_before_the_build_backend() {
    let Some(text) = page() else { return };
    let source = section(&text, "## Build from the source");
    let copy = source.find("cp NOTICE python/").expect("copy of NOTICE");
    let build = source
        .find("python3 python/build_backend.py")
        .expect("build backend step");
    assert!(copy < build);
}
