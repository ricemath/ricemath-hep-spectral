KEY_TAIL: SVERIF-FIX-R2-1-DOC-STATUS-AND-LOCATORS
TITLE: Hepspectral SVERIF fix R2-1: PLAN status line and citation locators
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (grade B, no ignored test). PLAN.md:3 says `Status: seeded` and the 13 citations in spec/ have `locator: "missing"`. Set the status to the real state and give each citation its locator from a source that PROVENANCE.md permits. Files it may change: PLAN.md, spec/*.yaml, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when line 3 is read, then it does not say `seeded`.
2. Given `grep -c 'locator: "missing"' spec/*.yaml`, when it runs, then every count is 0.
3. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-2-EVENT-ISOTROPY-WORK-LEN
TITLE: Hepspectral SVERIF fix R2-2: event_isotropy_work_len must report overflow
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D3.31). `event_isotropy_work_len` saturates and gives no Overflow, while the three other scratch_len functions return an error for usize::MAX. Decide: change it to return an error, or change the statement D3.31 in docs/sverif/dod.md; keep the C, wasm, Go and Python bindings in step. Files it may change: src/event_shapes/mod.rs, tests/sverif.rs, tests/event_shapes.rs, capi/, wasm/, go/, python/, docs/sverif/dod.md, docs/sverif/report.md. Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` ends with `GATE GREEN`.
CRITERIA:
1. Given usize::MAX items, when event_isotropy_work_len runs, then it returns Error::Overflow (or the statement D3.31 names the saturation).
2. Given the existing event_isotropy fixtures, when the tests run, then they still pass.

KEY_TAIL: SVERIF-FIX-R2-3-SKIPPED-STATEMENTS
TITLE: Hepspectral SVERIF fix R2-3: check the SKIPPED statements of the report
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (grade B). 87 statements of docs/sverif/report.md are SKIPPED (D2.x, D3.x, D4.x, D5.x, D6.x, D7.x). Check them in groups with mpmath (use `~/.venvs/sverif/bin/python -I` when the system python lacks it) and the oracle modules, and record yes or no with evidence; a statement with no source stays SKIPPED with its reason. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv. Limits: tests only. Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` ends with `GATE GREEN`.
CRITERIA:
1. Given the report, when the statement table is read, then fewer than 40 statements are SKIPPED and each other one is yes or no with evidence.
2. Given a statement found no, when the report is read, then it is a finding with a grade and an ignored failing test.
3. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-4-FIXTURE-ERROR-ROWS
TITLE: Hepspectral SVERIF fix R2-4: fixture rows with an error value
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5 (grade B, D7.6). No row of tests/fixtures/values.tsv or event_shapes.tsv has an `error` value. Add error rows to the oracle generators in tools/oracle and make the fixtures again with the generators; keep the replay tests of every language in step. Then remove the ignore of `fixtures_cover_error_cases` in tests/sverif.rs.
CRITERIA:
1. Given tests/fixtures/values.tsv, when the error column is read, then each function that can fail has one row with an error value.
2. Given the head, when `cargo test --offline --test sverif -- --ignored` runs, then `fixtures_cover_error_cases` passes.
3. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-5-HEADER-WRITE-CODE
TITLE: Hepspectral SVERIF fix R2-5: the C header states the status code of Error::Write
SIZE: s
DEPENDS_ON: none
TEXT: Finding F6 (grade B, D5.2). capi/include/ricemath_hep_spectral.h lists six codes and does not name Error::Write. State which code it maps to (in the generator tools/gen_capi.py), then remove the ignore of `c_header_states_the_write_code` in tests/sverif.rs.
CRITERIA:
1. Given the C header, when it is read, then it names the code of Error::Write.
2. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.
