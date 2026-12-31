//! Runs `tools/lint.sh` in a temporary git repository with two language folders and a false linter.
//! The false linters are shell scripts in a small PATH of their own, so that no real tool is needed.

#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?} failed");
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

/// A linter that fails when the last file argument holds the word BAD.
fn false_linter(bin: &Path, name: &str) {
    use std::os::unix::fs::PermissionsExt;
    let path = bin.join(name);
    write(
        &path,
        "#!/bin/sh\nfor a in \"$@\"; do f=$a; done\n! grep -q BAD \"$f\"\n",
    );
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod");
}

struct Fixture {
    root: PathBuf,
    bin: PathBuf,
}

impl Fixture {
    fn new(tag: &str, tools: &[&str]) -> Option<Self> {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let script = manifest.join("tools/lint.sh");
        if !manifest.join("tools").is_dir() {
            eprintln!("lint_script: no tools/ folder (the crate package has none): skipped");
            return None;
        }
        let text = fs::read_to_string(&script).expect("tools/lint.sh is readable");
        let root = std::env::temp_dir().join(format!("lint-script-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let bin = root.join("fakebin");
        fs::create_dir_all(&bin).expect("mkdir");
        for tool in tools {
            false_linter(&bin, tool);
        }
        let repo = root.join("repo");
        write(&repo.join("tools/lint.sh"), &text);
        write(
            &repo.join("fortran/src/a.f90"),
            "program a\nend program a\n",
        );
        write(
            &repo.join("cobol/tests/a.cob"),
            "       IDENTIFICATION DIVISION.\n",
        );
        git(&repo, &["init", "-q"]);
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "-m", "start"]);
        // A shared branch holds the start commit, so that only later changes count.
        git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        Some(Self { root, bin })
    }

    fn repo(&self) -> PathBuf {
        self.root.join("repo")
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new("sh")
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(self.repo())
            .env_clear()
            .env("PATH", format!("{}:/usr/bin:/bin", self.bin.display()))
            .env("HOME", self.root.join("home"))
            .output()
            .expect("sh runs")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn a_clean_branch_names_no_language() {
    let Some(f) = Fixture::new("clean", &["gfortran", "cobc"]) else {
        return;
    };
    let out = f.run(&[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("lint:"), "{}", text(&out));
}

#[test]
fn a_new_file_lints_only_its_language() {
    let Some(f) = Fixture::new("one", &["gfortran", "cobc"]) else {
        return;
    };
    write(
        &f.repo().join("fortran/src/b.f90"),
        "program b\nend program b\n",
    );
    let out = f.run(&[]);
    let t = text(&out);
    assert!(out.status.success(), "{t}");
    assert!(t.contains("lint: fortran is done"), "{t}");
    assert!(!t.contains("cobol"), "{t}");
}

#[test]
fn a_finding_exits_one_and_names_the_language() {
    let Some(f) = Fixture::new("bad", &["gfortran", "cobc"]) else {
        return;
    };
    write(&f.repo().join("fortran/src/a.f90"), "BAD\n");
    git(&f.repo(), &["add", "-A"]);
    let out = f.run(&[]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: fortran has findings"),
        "{}",
        text(&out)
    );
}

#[test]
fn a_missing_tool_fails() {
    let Some(f) = Fixture::new("missing", &["gfortran"]) else {
        return;
    };
    let out = f.run(&["cobol"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: cobol has findings"),
        "{}",
        text(&out)
    );
}
