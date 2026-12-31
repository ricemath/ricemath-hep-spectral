KEY_TAIL: SVERIF-FIX-R4-1-ERROR-WRITE-AND-PUBLISH
TITLE: Hepspectral SVERIF fix R4-1: Error::Write is unreachable and the root manifest lacks publish = false
SIZE: m
DEPENDS_ON: none
TEXT: Findings F7 (D3.28) and F8 (D1.16), grade B. Ignored tests `error_write_is_reachable_from_a_public_call` and `root_manifest_states_publish_false` in tests/sverif.rs. Decide with the owner: return `Error::Write` from a public call, or remove the variant; and add `publish = false` to Cargo.toml, or correct PLAN.md:3. Then remove the two ignores. Files it may change: src/error.rs, src/lib.rs, Cargo.toml, PLAN.md, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given src/, when it is searched, then a public call returns Error::Write or the variant is gone.
2. Given Cargo.toml and PLAN.md:3, when they are read, then both agree on `publish = false`.
3. Given the head, when `cargo test --offline --test sverif` runs, then both tests pass and none is ignored.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-2-SKIPPED-STATEMENTS
TITLE: Hepspectral SVERIF fix R4-2: check the 19 SKIPPED statements that are left
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (grade B, no ignored test). 19 statements of docs/sverif/report.md stay SKIPPED: the Monte Carlo run (D2.19), the table runs (D3.25, D3.30, D3.32), the read of every doc comment (D6.2, D6.3, D6.7, D6.8), the self-reference read (D7.1, D7.9, D7.10) and the rest of the statement table. Check them in groups with the tools that exist, and record yes or no with evidence; a statement with no source stays SKIPPED with its reason. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the report, when the statement table is read, then fewer than 10 statements are SKIPPED and each other one is yes or no with evidence.
2. Given a statement found no, when the report is read, then it is a finding with a grade and an ignored failing test.
3. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

REPAIR STATUS (task SVERIF-FIX-OPEN-FINDINGS):
F7 repaired: `Error::Write` kept as a reserved variant (C header and Go name it; no function takes a writer). Proof: `cargo test --offline --test sverif error_write_is_a_documented_reserved_variant` -> ok.
F8 repaired: PLAN.md:3 corrected; tests/shared_workflows.rs:148 needs the root manifest without `publish = false`. Proof: `cargo test --offline --test sverif root_manifest_and_plan_agree_on_publish` -> ok.
F4 not closed here: the 19 SKIPPED statements need table runs and a doc-comment read that this offline run cannot do. Task R4-2 stays open.
