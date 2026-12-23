//! Reads `.github/workflows/c-release.yml` and checks the release rules.

#[cfg(test)]
fn workflow() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.github/workflows/c-release.yml"
    ))
    .unwrap_or_default()
}

#[test]
fn each_action_has_a_full_commit_id() {
    let text = workflow();
    let mut count = 0;
    for line in text.lines() {
        let Some((_, rest)) = line.split_once("uses:") else {
            continue;
        };
        let reference = rest.split_whitespace().next().unwrap_or("");
        assert!(!reference.starts_with("ricemath/"), "{line}");
        let id = reference.split_once('@').map_or("", |(_, id)| id);
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{line}"
        );
        count += 1;
    }
    assert!(count >= 5);
}

#[test]
fn no_retired_runner() {
    let text = workflow();
    assert_ne!(text, "");
    assert!(!text.contains("macos-13") && !text.contains("macos-14"));
}

#[test]
fn names_are_those_of_cargo_toml() {
    let text = workflow();
    let cargo = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .unwrap_or_default();
    assert!(cargo.contains("name = \"ricemath-hep-spectral\""));
    assert!(text.contains("LIB_CAPI_PACKAGE: ricemath-hep-spectral-capi"));
    assert!(text.contains("LIB_CAPI_FILE: ricemath_hep_spectral_capi"));
    assert!(text.contains("LIB_HEADER: ricemath_hep_spectral.h"));
    assert!(!text.contains("roots"));
}

#[test]
fn only_a_tag_publishes() {
    let text = workflow();
    assert!(text.contains("tags: ['v*', 'c-v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(
        text.contains("if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')")
    );
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-pc-windows-msvc",
    ] {
        assert!(text.contains(target), "{target}");
    }
    assert!(text.contains("> SHA256SUMS\n"));
    assert!(!text.contains("SHA256SUMS.txt"));
}
