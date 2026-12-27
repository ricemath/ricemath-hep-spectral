//! Linux only: the shared library has a SONAME, and a program linked with its full path
//! records only the short name. Run `cargo build --release -p ricemath-hep-spectral-capi` first.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_hep_spectral_capi.so";

fn built_library() -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("target");
    for profile in ["release", "debug"] {
        let candidate = root.join(profile).join(SHORT_NAME);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "missing {SHORT_NAME}; build the capi package with cargo build first"
    ))
}

fn readelf_dynamic(path: &Path) -> Result<String, String> {
    let output = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|error| format!("readelf must run: {error}"))?;
    if !output.status.success() {
        return Err(format!("readelf -d failed on {}", path.display()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn needed_names(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| {
            let start = line.find('[')?;
            let end = line.find(']')?;
            Some(line[start + 1..end].to_string())
        })
        .collect()
}

#[test]
fn shared_library_has_soname_short_name() -> Result<(), String> {
    let library = built_library()?;
    let dynamic = readelf_dynamic(&library)?;
    let soname = dynamic
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| line.find('[').map(|start| line[start + 1..].to_string()))
        .ok_or_else(|| "the library has no SONAME".to_string())?;
    if !soname.starts_with(SHORT_NAME) {
        return Err(format!("SONAME is {soname}, expected {SHORT_NAME}"));
    }
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() -> Result<(), String> {
    let library = built_library()?;
    let dir = std::env::temp_dir().join(format!("soname-linux-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let source = dir.join("empty.c");
    let program = dir.join("linked");
    std::fs::write(&source, "int main(void) { return 0; }\n").map_err(|error| error.to_string())?;

    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&library)
        .arg("-o")
        .arg(&program)
        .status()
        .map_err(|error| format!("cc must run: {error}"))?;
    if !status.success() {
        return Err("linking with the full path failed".to_string());
    }

    let needed = readelf_dynamic(&program).map(|dynamic| needed_names(&dynamic));
    let _ = std::fs::remove_dir_all(&dir);
    let needed = needed?;
    if !needed.iter().any(|name| name == SHORT_NAME) {
        return Err(format!("NEEDED list {needed:?} lacks {SHORT_NAME}"));
    }
    if needed.iter().any(|name| name.contains('/')) {
        return Err(format!(
            "NEEDED list {needed:?} keeps a folder of the build machine"
        ));
    }
    Ok(())
}
