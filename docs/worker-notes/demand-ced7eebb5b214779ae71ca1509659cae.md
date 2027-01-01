Read the plan and repository rules before changes.
Resolve the language coverage conflict with both sides preserved.
Check the existing batch calls and repair retained review failures.
Run focused tests and gate checks; leave the full gate to the factory.
Kept both coverage-table additions. The retained Java failure comes from its exact C-header coverage check; next reproduce it and repair the batch contract.
Rust batch and coverage tests passed. Java coverage reproduced the missing batch-name failure. Updated its two documented exclusions, kept scalar coverage checks, and added SIMD-page evidence and bad-row length cases. mw-test cannot collect Rust tests here; use cargo directly.
The Rust batch tests (7), C batch test, language coverage tests (2), Python wheel tests (18), and Java tests (19) pass. Clippy requested assert_ne for the new page check; corrected it and will rerun lint and the changed test.
Clippy and lint standard v1 pass after the assertion fix. Put the SIMD page check in the existing repository-only language test file so packaged Rust tests do not need the omitted docs folder. Final focused rerun includes the installed-wheel batch regression.
Final guardrail review: replaced the Java exclusion approach with two native batch wrappers. This preserves the full Java method coverage check. Added Java bit, bad-row and length tests before the wrappers; rerun Java and coverage now.
Final: all work is written. Rust batch (6), language/page (3), C batch (1), installed-wheel batch (1), Python wheel (18), and Java (20) tests pass. Java compile and Javadoc, C exports/header checks, clippy, format, lint and parts checks pass. The conflict is resolved with both batch and wasm coverage intent kept. The full gate remains for the factory, as required.
