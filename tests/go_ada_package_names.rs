//! The final names and data of the Go module and of the Ada crate.
//! The folders go/ and ada/ are not in the crate package: when a folder is
//! missing, the test prints a message and passes. When the folder is there and
//! a file is absent or wrong, the test fails.

use std::fs;
use std::path::Path;

/// The text of a file of the repository, read at run time. None when its folder is not there.
#[cfg(test)]
fn read_if_folder(folder: &str, file: &str) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(folder).is_dir() {
        println!("SKIPPED: folder {folder} is not in this copy of the repository");
        return None;
    }
    let path = root.join(file);
    Some(fs::read_to_string(&path).unwrap_or_else(|e| panic!("{file}: {e}")))
}

#[test]
fn go_module_path_matches_the_crate_name_without_ricemath() {
    // Given go/go.mod, when read, then the module path is ricemath.com/hep-spectral.
    let Some(text) = read_if_folder("go", "go/go.mod") else {
        return;
    };
    assert!(
        text.starts_with("module ricemath.com/hep-spectral\n"),
        "go.mod: {text}"
    );
    assert!(!text.contains("require"), "go.mod must not require modules");
}

#[test]
fn go_package_is_hepspectral_with_a_package_comment_in_doc_go() {
    // Given go/doc.go, when read, then it names package hepspectral and says what the library calculates.
    let Some(text) = read_if_folder("go", "go/doc.go") else {
        return;
    };
    assert!(
        text.contains("// Package hepspectral calculates"),
        "doc.go package comment"
    );
    assert!(
        text.contains("LangausPdf(-3.0, parameters)"),
        "doc.go example"
    );
    assert!(
        text.contains("docs/pages/functions.md"),
        "doc.go names the function list"
    );
    assert!(
        text.contains("import hepspectral \"ricemath.com/hep-spectral\""),
        "doc.go import path"
    );
    assert!(
        text.contains("\npackage hepspectral\n"),
        "doc.go package clause"
    );
}

#[test]
fn go_readme_names_the_module_and_package() {
    // Given go/README.md, when read, then it names the package and the module path.
    let Some(text) = read_if_folder("go", "go/README.md") else {
        return;
    };
    assert!(text.contains("the package `hepspectral` in the module `ricemath.com/hep-spectral`"));
}

#[test]
fn ada_crate_has_its_final_name_and_author_fields() {
    // Given ada/alire.toml, when read, then the crate name, licence and authors are the final values.
    let Some(text) = read_if_folder("ada", "ada/alire.toml") else {
        return;
    };
    assert!(
        text.contains("name = \"ricemath_hep_spectral\"\n"),
        "crate name"
    );
    assert!(text.contains("version = \"0.1.0\"\n"), "crate version");
    assert!(text.contains("authors = [\"Kevin J. Rice\"]\n"), "authors");
    assert!(
        text.contains("licenses = \"MIT OR Apache-2.0\"\n"),
        "licences"
    );
    assert!(
        text.contains("website = \"https://ricemath.com/hep-spectral\"\n"),
        "website"
    );
}
