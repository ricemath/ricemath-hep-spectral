Plan: exclude 10 repo-only tests from Cargo.toml include; add gate step testing unpacked crate with thin PATH; change platform-tests.yml (release-ci.yml is a caller) to test unpacked package; add cross.toml, workflow test, CHANGELOG.
Done: Cargo.toml include negations.
Done: gate step, platform-tests.yml, cross.toml, capi/tests/package_workflow.rs, CHANGELOG. Next: aarch64 check, run tests.
- 2026-12-26T15:30:05Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/cross.toml, .github/workflows/platform-tests.yml, CHANGELOG.md, Cargo.toml, capi/tests/package_workflow.rs, docs/worker-notes/demand-bb406ae8c0df4d16b1a3e4a504aa9c7b.md, tools/gate.sh.
