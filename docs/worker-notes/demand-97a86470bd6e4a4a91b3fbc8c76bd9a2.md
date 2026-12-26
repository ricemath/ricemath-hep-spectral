# Worker notes: HEPSPECTRAL-PLATFORM-TESTS-FIND-THE-PACKAGE-AND-THE-EMULATOR

- Plan: (1) Alpine job in .github/workflows/platform-tests.yml: `set +f` before the .crate glob and the cd into the unpacked folder, `set -f` only around EXTRA_ARGS split; print reason before exit 1.
- (2) Emulated job: add binfmt install step before tests, and a version check step for s390x/ppc64le (major >= 8).
- (3) Rust test in tests/ that runs the Alpine find-package sh snippet on 0/1/2 .crate files and checks step order.
- Gate is large and needs many tools; run the focused test and yaml sanity, report what cannot run here.
- Done: workflow edits, tests/platform_workflow.rs (4 tests pass), Cargo.toml include, CHANGELOG line. fmt and clippy clean; YAML parses.
- Not run: full tools/gate.sh (needs python tools, Ada/Go/Perl/etc. not checked here). Committing now.
