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
fn workflow_uploads_the_artifact_and_has_no_publish_step_and_no_key() {
    // Given nuget.yml, when read, then it uploads nuget-package and has no publish step or key.
    let text = read(".github/workflows/nuget.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("branches: ['nuget/**']"));
    assert!(text.contains("workflow_dispatch"));
    assert!(text.contains("name: nuget-package"));
    assert!(text.contains("bash csharp/pack.sh target/csharp/native"));
    for banned in [
        "nuget push",
        "publish:",
        "secrets.",
        "api-key",
        "environment:",
    ] {
        assert!(!text.contains(banned), "{banned}");
    }
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(text.contains(rid), "{rid}");
    }
}

#[test]
fn pack_script_replays_against_the_package_and_the_gate_runs_it() {
    // Given pack.sh and gate.sh, when read, then pack.sh replays from a local source and the gate runs it.
    let pack = read("csharp/pack.sh");
    assert!(pack.contains("dotnet pack csharp/src"));
    assert!(pack.contains("dotnet restore \"$out/pkgtest\" --source \"$out/pkg\""));
    assert!(pack.contains("unset RICEMATH_HEP_SPECTRAL_LIB"));
    assert!(read("tools/gate.sh").contains("bash csharp/pack.sh"));
}

#[test]
fn package_metadata_has_the_fields_and_reads_the_cargo_version() {
    // Given the C# project, when read, then it has the fields and reads Cargo.toml.
    let proj = read("csharp/src/RiceMath.HepSpectral.csproj");
    for field in [
        "<PackageId>RiceMath.HepSpectral</PackageId>",
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>",
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>",
        "<RepositoryUrl>https://github.com/ricemath/ricemath-hep-spectral</RepositoryUrl>",
        "<Authors>Kevin J. Rice</Authors>",
        "NativeDir",
        "<PackageReadmeFile>README.md</PackageReadmeFile>",
        "<GenerateDocumentationFile>true</GenerateDocumentationFile>",
        "Cargo.toml",
    ] {
        assert!(proj.contains(field), "{field}");
    }
    assert!(!proj.contains("PackageReference"));
}
