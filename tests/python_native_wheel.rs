//! Contracts of the Python package library in `python/native/`.
//! Tests that need Python or git skip with a reason when the tool is missing.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

#[cfg(test)]
fn library_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "pyrmathhepspectral_native.dll"
    } else if cfg!(target_os = "macos") {
        "libpyrmathhepspectral_native.dylib"
    } else {
        "libpyrmathhepspectral_native.so"
    }
}

#[cfg(test)]
fn build_library() -> PathBuf {
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("python-native");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--offline", "--locked", "--release", "-j", "2"])
        .arg("--manifest-path")
        .arg(Path::new(ROOT).join("python/native/Cargo.toml"))
        .arg("--target-dir")
        .arg(&target)
        .status()
        .unwrap();
    assert!(status.success());
    target.join("release").join(library_name())
}

#[cfg(test)]
fn python() -> Option<PathBuf> {
    ["python3", "python"].iter().find_map(|name| {
        let found = Command::new(name)
            .args(["-c", "import sys; print(sys.executable)"])
            .output()
            .ok()?;
        let text = String::from_utf8(found.stdout).ok()?;
        found.status.success().then(|| PathBuf::from(text.trim()))
    })
}

#[cfg(test)]
fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if name == "native" || name == "__pycache__" || name == "build" || name == "dist" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            copy_dir(&path, &to.join(&name));
        } else {
            fs::copy(&path, to.join(&name)).unwrap();
        }
    }
}

const CHECK: &str = r#"
import math, sys, zipfile
wheel, out, mode = sys.argv[1], sys.argv[2], sys.argv[3]
with zipfile.ZipFile(wheel) as z:
    libs = [n for n in z.namelist() if n.endswith((".so", ".dylib", ".dll"))]
    assert len(libs) == 1, libs
    z.extractall(out)
sys.path.insert(0, out)
import pyrmathhepspectral as hs
if mode == "plain":
    assert hs.smear_scratch_len(1, 1.0, 0.0) >= 0
    assert hs.smear([1.0], 1.0, 0.0) == [1.0]
    value = hs.density_at(lambda t: complex(math.exp(-t)), 0.0)[0]
    assert abs(value - 1 / math.pi) < 1e-6, value
elif mode == "batch":
    import unittest
    sys.path.insert(0, sys.argv[4] + "/python/tests")
    import test_package
    suite = unittest.TestSuite(test_package.PackageTests(name) for name in (
        "test_coverage", "test_batch_bits_and_buffers", "test_batch_invalid_inputs"))
    assert unittest.TextTestRunner().run(suite).wasSuccessful()
else:
    def broken(_):
        raise LookupError("callback failure")
    try:
        hs.density_at(broken, 0.0, [1e-5, 100.0, 100])
    except LookupError as error:
        assert "callback failure" in str(error)
    else:
        raise SystemExit("no exception")
"#;

/// Build the wheel from a copy of python/ with the library in _lib/, with no cargo on PATH.
#[cfg(test)]
fn wheel_scenario(mode: &str) {
    let Some(python) = python() else {
        panic!("MISSING TOOL: python");
    };
    let library = build_library();
    let work = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("wheel-{mode}"));
    let _ = fs::remove_dir_all(&work);
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        fs::create_dir_all(&work).unwrap();
        fs::copy(Path::new(ROOT).join(name), work.join(name)).unwrap();
    }
    let copy = work.join("python");
    copy_dir(&Path::new(ROOT).join("python"), &copy);
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        fs::copy(Path::new(ROOT).join(name), work.join(name)).unwrap();
    }
    fs::create_dir_all(copy.join("pyrmathhepspectral/_lib")).unwrap();
    fs::copy(
        &library,
        copy.join("pyrmathhepspectral/_lib").join(library_name()),
    )
    .unwrap();
    let empty_path = work.join("empty-bin");
    fs::create_dir_all(&empty_path).unwrap();
    let wheels = work.join("wheels");
    let script_text = "import sys; sys.path.insert(0, '.'); import build_backend as b; print(b.build_wheel(sys.argv[1]))";
    let output = Command::new(&python)
        .args(["-c", script_text])
        .arg(&wheels)
        .current_dir(&copy)
        .env("PATH", &empty_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let wheel_name = String::from_utf8(output.stdout).unwrap();
    let unpacked = work.join("unpacked");
    fs::create_dir_all(&unpacked).unwrap();
    let script = work.join("check.py");
    fs::write(&script, CHECK).unwrap();
    let ran = Command::new(&python)
        .arg("-I")
        .arg(&script)
        .arg(wheels.join(wheel_name.trim()))
        .arg(&unpacked)
        .arg(mode)
        .arg(ROOT)
        .current_dir(&unpacked)
        .output()
        .unwrap();
    assert!(
        ran.status.success(),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
}

#[test]
fn native_library_exports_every_name_that_native_py_uses() {
    // Given the built python/native library, when names are looked up, then each is exported.
    let bytes = fs::read(build_library()).unwrap();
    let header =
        fs::read_to_string(Path::new(ROOT).join("capi/include/ricemath_hep_spectral.h")).unwrap();
    let mut names: Vec<String> = header
        .lines()
        .filter_map(|line| line.strip_prefix("int32_t "))
        .filter_map(|rest| rest.split('(').next())
        .map(str::to_owned)
        .collect();
    names.push("rm_hepspectral_python_density_at".into());
    names.push("rm_hepspectral_python_distribution_at".into());
    assert!(names.len() > 40);
    for name in names {
        let mut needle = name.clone().into_bytes();
        needle.push(0);
        assert!(
            bytes.windows(needle.len()).any(|w| w == needle),
            "missing export: {name}"
        );
    }
}

#[test]
fn unpacked_wheel_gives_correct_results_without_cargo() {
    // Given a copy of python/ with the library in _lib/, when the wheel is built offline,
    // then no cargo starts, one library is inside, and results are right.
    wheel_scenario("plain");
}

#[test]
fn exception_in_python_callback_comes_back_as_before() {
    // Given the unpacked wheel, when a callback raises, then the exception returns.
    wheel_scenario("raise");
}

#[test]
fn build_output_is_untracked_and_backend_has_no_posix_spawn() {
    // Given the repository, when git lists files, then python/build and python/dist are untracked.
    for script in ["python/build_backend.py", "python/check.py"] {
        let text = fs::read_to_string(Path::new(ROOT).join(script)).unwrap();
        assert!(!text.contains("posix_spawn"), "{script}");
    }
    let ignore = fs::read_to_string(Path::new(ROOT).join(".gitignore")).unwrap();
    assert!(ignore.lines().any(|l| l == "/python/build/"));
    assert!(ignore.lines().any(|l| l == "/python/dist/"));
    let Ok(listed) = Command::new("git")
        .args(["ls-files", "python/build", "python/dist"])
        .current_dir(ROOT)
        .output()
    else {
        panic!("MISSING TOOL: git");
    };
    assert!(listed.stdout.is_empty(), "build output is tracked");
}

#[test]
fn unpacked_wheel_batch_calls_preserve_bits_and_accept_buffers() {
    // Given the installed wheel, batches accept double buffers and match scalar calls.
    wheel_scenario("batch");
}
