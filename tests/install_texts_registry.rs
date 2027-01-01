//! Given a page for users, when the install texts are checked, then no page says that a
//! package is absent from a registry, and the install command comes before the build steps.

use std::fs;
use std::path::PathBuf;

/// Registry names that a page for users must not call absent.
const REGISTRIES: [&str; 6] = ["nuget", "maven central", "npm", "cpan", "pypi", "crates.io"];

/// Phrases that say a package is absent from a registry.
const PREFIXES: [&str; 4] = ["not on ", "not yet on ", "not in ", "not yet in "];

/// The sentence that must follow the install command.
const BUILD_SENTENCE: &str =
    "If the registry does not have this version, build it from the source:";

/// Pages for users that name a registry in their install text.
const PAGES: [&str; 5] = [
    "csharp/README.md",
    "docs/excel.md",
    "docs/perl.md",
    "java/README.md",
    "kotlin/README.md",
];

/// Every page for users of the language folders, with the top page.
const USER_PAGES: [&str; 12] = [
    "README.md",
    "csharp/README.md",
    "docs/excel.md",
    "docs/perl.md",
    "java/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
    "r/README.md",
    "wasm/js/README.md",
    "python/README.md",
];

/// Commands or lines that install a package; they come before the build steps.
const INSTALL_MARKS: [&str; 6] = [
    "dotnet add package",
    "implementation",
    "<dependency>",
    "npm install",
    "cpanm",
    "install",
];

#[cfg(test)]
/// True when the text says that a package is absent from one of the named registries.
fn absent_sentence(text: &str) -> bool {
    let lower = text.to_lowercase();
    PREFIXES.iter().any(|p| {
        REGISTRIES
            .iter()
            .any(|r| lower.contains(&format!("{p}{r}")))
    })
}

#[cfg(test)]
/// True when the install command comes before the build sentence of the text.
fn install_before_build(text: &str) -> bool {
    let Some(pos) = text.find(BUILD_SENTENCE) else {
        return false;
    };
    let before = &text[..pos];
    INSTALL_MARKS.iter().any(|m| before.contains(m))
}

#[cfg(test)]
/// Read a page of the repository; None when the crate is unpacked without the folder.
fn page(name: &str) -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name);
    if !path.is_file() {
        eprintln!("SKIPPED: {name} is not in this crate package");
        return None;
    }
    Some(fs::read_to_string(path).expect("the page is readable"))
}

#[test]
fn check_fails_on_the_absent_sentence() {
    assert!(absent_sentence("The package is not on NuGet yet"));
    assert!(absent_sentence("It is not yet on Maven Central."));
    assert!(!absent_sentence(
        "Install the package: dotnet add package RiceMath.HepSpectral"
    ));
}

#[test]
fn check_fails_when_the_command_is_after_the_build_steps() {
    let bad = format!("{BUILD_SENTENCE}\n1. Build it.\n\ninstall: dotnet add package X\n");
    assert!(!install_before_build(&bad));
    let good = format!("dotnet add package X\n\n{BUILD_SENTENCE}\n1. Build it.\n");
    assert!(install_before_build(&good));
}

#[test]
fn no_user_page_says_a_package_is_absent_from_a_registry() {
    for name in USER_PAGES {
        if let Some(text) = page(name) {
            assert!(
                !absent_sentence(&text),
                "{name} says a package is absent from a registry"
            );
        }
    }
}

#[test]
fn install_command_comes_before_the_build_steps() {
    for name in PAGES {
        if let Some(text) = page(name) {
            assert!(
                install_before_build(&text),
                "{name}: the install command is not before the build steps"
            );
        }
    }
}
