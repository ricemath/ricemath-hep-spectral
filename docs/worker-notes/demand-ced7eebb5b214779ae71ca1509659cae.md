Read the project plan and rules before changes.
Resolve the language coverage conflict and preserve both sets of public calls.
Fix generated Python stub annotations through their generator.
Run focused batch, binding, documentation and lint checks; the factory runs the full gate.
Checked the retained coverage and Java fixes; added a regression that rejects quoted batch stub annotations before fixing the generator.
The new regression failed as expected. The generator now emits unquoted stub types. mw-test cannot collect Rust tests (it passes --collect-only to Cargo); run the named Cargo targets directly.
Focused checks passed: 7 Rust batch tests, 3 language and benchmark tests, 1 C batch test, and 18 Python wheel tests (PYTHON GREEN). Ruff, Refurb, mypy, Clippy and repository lint passed.
Java jar replay passed all 20 tests, including batch bits and public-method coverage. No conflict markers remain in the coverage page; both batch and number-form exclusions are retained. Work is complete; the factory must run the full gate as instructed.
