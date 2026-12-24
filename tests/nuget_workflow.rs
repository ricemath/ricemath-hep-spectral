//! Reads `.github/workflows/nuget.yml` and the C# project and checks the release rules.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

#[test]
fn each_action_has_a_full_commit_id_and_none_is_a_repository_workflow() {
    // Given nuget.yml, when uses lines are read, then each has a 40-digit id.
    let text = read(".github/workflows/nuget.yml");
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
    // Given nuget.yml, when read, then publish needs a v tag and the environment.
    let text = read(".github/workflows/nuget.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch"));
    let (before, publish) = text.split_once("  publish:").unwrap_or(("", ""));
    assert!(publish.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(publish.contains("environment: nuget"));
    assert!(publish.contains("is not set"));
    assert!(publish.contains("already on NuGet"));
    assert!(!before.contains("nuget push"));
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
        "win-arm64",
    ] {
        assert!(before.contains(rid), "{rid}");
    }
}

#[test]
fn package_metadata_has_the_fields_and_reads_the_cargo_version() {
    // Given the C# project, when read, then it has the fields and reads Cargo.toml.
    let proj = read("csharp/src/RiceMath.HepSpectral.csproj");
    for field in [
        "<PackageId>RiceMath.HepSpectral</PackageId>",
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>",
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>",
        "<RepositoryUrl>",
        "<PackageReadmeFile>README.md</PackageReadmeFile>",
        "<GenerateDocumentationFile>true</GenerateDocumentationFile>",
        "Cargo.toml",
    ] {
        assert!(proj.contains(field), "{field}");
    }
    assert!(!proj.contains("PackageReference"));
}
