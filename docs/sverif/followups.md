KEY_TAIL: SVERIF-FIX-R3-1-SKIPPED-STATEMENTS
TITLE: Hepspectral SVERIF fix R3-1: check the 39 SKIPPED statements that are left
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (grade B, no ignored test). 39 statements of docs/sverif/report.md stay SKIPPED: binding toolchain runs (Go, C callbacks), a read of every doc comment, a Monte Carlo run (D2.19) and full table runs (D3.25, D3.28 to D3.32). Check them in groups with the tools that exist here, and record yes or no with evidence; a statement with no source stays SKIPPED with its reason. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the report, when the statement table is read, then fewer than 20 statements are SKIPPED and each other one is yes or no with evidence.
2. Given a statement found no, when the report is read, then it is a finding with a grade and an ignored failing test.
3. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-2-FIXTURE-ERROR-ROWS
TITLE: Hepspectral SVERIF fix R3-2: fixture rows with an error value
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5 (grade B, D7.6). No row of tests/fixtures/values.tsv or event_shapes.tsv has an `error` value. Ignored test `fixtures_cover_error_cases`. Add error rows to the oracle generators in tools/oracle and make the fixtures again with the generators; keep the replay tests of every language in step. Then remove the ignore of the test. Files it may change: tools/oracle/, tests/fixtures/, tests/sverif.rs, go/replay_test.go, python/tests/test_package.py, wasm/js/test/replay.mjs, capi/tests/support/mod.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/fixtures/values.tsv, when the error column is read, then each function that can fail has one row with an error value.
2. Given the head, when `cargo test --offline --test sverif -- --ignored` runs, then `fixtures_cover_error_cases` passes.
3. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-3-HEADER-WRITE-CODE
TITLE: Hepspectral SVERIF fix R3-3: the C header states the status code of Error::Write
SIZE: s
DEPENDS_ON: none
TEXT: Finding F6 (grade B, D5.2). Ignored test `c_header_states_the_write_code`. capi/include/ricemath_hep_spectral.h lists six codes and does not name Error::Write. State which code it maps to (in the generator tools/gen_capi.py), then remove the ignore of the test. Files it may change: tools/gen_capi.py, capi/include/ricemath_hep_spectral.h, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the C header, when it is read, then it names the code of Error::Write.
2. Given the head, when `cargo test --offline --test sverif -- --ignored` runs, then `c_header_states_the_write_code` passes.
3. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-4-ERROR-WRITE-AND-PUBLISH
TITLE: Hepspectral SVERIF fix R3-4: Error::Write is unreachable and the root manifest lacks publish = false
SIZE: s
DEPENDS_ON: none
TEXT: Findings F7 (D3.28) and F8 (D1.16), grade B. Ignored tests `error_write_is_reachable_from_a_public_call` and `root_manifest_states_publish_false` in tests/sverif.rs. Decide with the owner: return `Error::Write` from a public call, or remove the variant; and add `publish = false` to Cargo.toml, or correct PLAN.md:3. Then remove the two ignores.
CRITERIA:
1. Given src/, when it is searched, then a public call returns Error::Write or the variant is gone.
2. Given the head, when `cargo test --offline --test sverif -- --ignored` runs, then both tests pass.
3. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.
