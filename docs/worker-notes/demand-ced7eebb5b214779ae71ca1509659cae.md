Read the project plan and rules before changes.
Resolve the language coverage conflict and preserve both sets of public calls.
Fix generated Python stub annotations through their generator.
Run focused batch, binding, documentation and lint checks; the factory runs the full gate.
Checked the retained coverage and Java fixes; added a regression that rejects quoted batch stub annotations before fixing the generator.
The new regression failed as expected. The generator now emits unquoted stub types. mw-test cannot collect Rust tests (it passes --collect-only to Cargo); run the named Cargo targets directly.
