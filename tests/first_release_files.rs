//! Checks the first-release files: workflows, Go licences and `docs/release-first.md`.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

#[cfg(test)]
const FLOWS: [(&str, &str); 3] = [
    (".github/workflows/release.yml", "v*"),
    (".github/workflows/npm.yml", "npm-v*"),
    (".github/workflows/cpan.yml", "perl-v*"),
];

#[test]
fn each_workflow_pins_actions_and_has_no_secret() {
    // Given the three workflows, when read, then actions have 40-digit ids and no secrets. appears.
    for (path, _) in FLOWS {
        let text = read(path);
        assert_ne!(text, "", "{path}");
        assert!(!text.contains("secrets."), "{path}");
        assert!(text.contains("workflow_dispatch:"), "{path}");
        for line in text.lines().filter(|l| l.contains("uses:")) {
            let reference = line.split_once("uses:").map_or("", |(_, r)| r);
            let id = reference
                .split_whitespace()
                .next()
                .and_then(|r| r.split_once('@'))
                .map_or("", |(_, id)| id);
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{path}: {line}"
            );
        }
    }
}

#[test]
fn each_workflow_publishes_for_its_own_tag_only() {
    // Given the workflows, when read, then each has one tag filter and a publish job guarded by the tag.
    for (path, tag) in FLOWS {
        let text = read(path);
        assert!(
            text.contains(&format!("tags: [\"{tag}\"]"))
                || text.contains(&format!("tags: ['{tag}']")),
            "{path}"
        );
        let publish = text.split("\n  publish").nth(1).unwrap_or("");
        assert!(
            publish.contains("refs/tags/") || publish.contains("ref_name"),
            "{path}"
        );
    }
    assert!(read(".github/workflows/release.yml").contains("id-token: write"));
}

#[test]
fn go_has_the_licence_files_and_the_module_path() {
    // Given go/, when read, then the licences equal the root files and go.mod has the path.
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        let here = read(&format!("go/{name}"));
        assert_ne!(here, "", "{name}");
        assert_eq!(here, read(name), "{name}");
    }
    assert!(read("go/go.mod").starts_with("module ricemath.com/hep-spectral\n"));
}

#[test]
fn the_release_page_names_each_registry_its_tag_and_its_check() {
    // Given docs/release-first.md, when read, then each registry, tag and check is named.
    let text = read("docs/release-first.md");
    for word in [
        "## crates.io",
        "## npm",
        "## CPAN",
        "## Go",
        "`v<version>`",
        "`npm-v<version>`",
        "`perl-v<version>`",
        "`go/v<version>`",
        "Check:",
    ] {
        assert!(text.contains(word), "{word}");
    }
    assert_eq!(text.matches("Check:").count(), 4);
}
