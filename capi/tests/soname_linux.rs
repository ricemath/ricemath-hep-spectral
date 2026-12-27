//! Linux only: the shared library has a SONAME, and a program linked with its full path
//! records only the short name. Run `cargo build --release -p ricemath-hep-spectral-capi` first.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_hep_spectral_capi.so";

fn built_library() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("target");
    for profile in ["release", "debug"] {
        let candidate = root.join(profile).join(SHORT_NAME);
        if candidate.is_file() {
            return candidate;
        }
    }
    panic!("missing {SHORT_NAME}; build the capi package with cargo build first");
}

fn readelf_dynamic(path: &Path) -> String {
    let output = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf must run");
    assert!(
        output.status.success(),
        "readelf -d failed on {}",
        path.display()
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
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
fn shared_library_has_soname_short_name() {
    let library = built_library();
    let dynamic = readelf_dynamic(&library);
    let soname = dynamic
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| line.find('[').map(|start| line[start + 1..].to_string()))
        .expect("the library has no SONAME");
    assert!(
        soname.starts_with(SHORT_NAME),
        "SONAME is {soname}, expected {SHORT_NAME}"
    );
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let library = built_library();
    let dir = std::env::temp_dir().join(format!("soname-linux-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the scratch folder");
    let source = dir.join("empty.c");
    let program = dir.join("linked");
    std::fs::write(&source, "int main(void) { return 0; }\n").expect("write the source");

    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&library)
        .arg("-o")
        .arg(&program)
        .status()
        .expect("cc must run");
    assert!(status.success(), "linking with the full path failed");

    let needed = needed_names(&readelf_dynamic(&program));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        needed.iter().any(|name| name == SHORT_NAME),
        "NEEDED list {needed:?} lacks {SHORT_NAME}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED list {needed:?} keeps a folder of the build machine"
    );
}
