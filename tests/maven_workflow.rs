//! Reads `.github/workflows/maven.yml` and `java/pom.xml` and checks the release rules.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

#[test]
fn each_action_has_a_full_commit_id_and_none_is_a_repository_workflow() {
    // Given maven.yml, when uses lines are read, then each has a 40-digit id.
    let text = read(".github/workflows/maven.yml");
    assert_ne!(text, "");
    let mut count = 0;
    for line in text.lines().filter(|l| l.contains("uses:")) {
        let reference = line
            .split_once("uses:")
            .map_or("", |(_, r)| r)
            .split_whitespace()
            .next()
            .unwrap_or("");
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
fn only_a_v_tag_publishes() {
    // Given maven.yml, when read, then publish needs a v tag and the environment.
    let text = read(".github/workflows/maven.yml");
    assert!(text.contains("tags: ['v*']"));
    let publish = text.split("  publish:").nth(1).unwrap_or("");
    assert!(publish.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(publish.contains("environment: maven-central"));
    assert!(
        !text
            .split("  publish:")
            .next()
            .unwrap_or("")
            .contains("deploy")
    );
    assert!(text.contains("workflow_dispatch"));
}

#[test]
fn pom_has_the_central_fields_and_the_cargo_version() {
    // Given pom.xml, when read, then it has the required fields and the Cargo version.
    let pom = read("java/pom.xml");
    for field in [
        "<groupId>com.ricemath</groupId>",
        "<artifactId>ricemath-hep-spectral</artifactId>",
        "<name>",
        "<description>",
        "<url>https://ricemath.com</url>",
        "<scm>",
        "<developers>",
        "MIT",
        "Apache",
        "maven-source-plugin",
        "maven-javadoc-plugin",
    ] {
        assert!(pom.contains(field), "{field}");
    }
    assert!(!pom.contains("<dependencies>"));
    let cargo = read("Cargo.toml");
    let version = cargo
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .and_then(|r| r.split('"').next())
        .unwrap();
    assert!(pom.contains(&format!("<version>{version}</version>")));
}
