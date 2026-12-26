Plan: exclude 10 repo-only tests from Cargo.toml include; add gate step testing unpacked crate with thin PATH; change platform-tests.yml (release-ci.yml is a caller) to test unpacked package; add cross.toml, workflow test, CHANGELOG.
Done: Cargo.toml include negations.
Done: gate step, platform-tests.yml, cross.toml, capi/tests/package_workflow.rs, CHANGELOG. Next: aarch64 check, run tests.
