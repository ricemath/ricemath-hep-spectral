Read the plan and repository rules before changes.
Resolve the language coverage conflict with both sides preserved.
Check the existing batch calls and repair retained review failures.
Run focused tests and gate checks; leave the full gate to the factory.
Kept both coverage-table additions. The retained Java failure comes from its exact C-header coverage check; next reproduce it and repair the batch contract.
Rust batch and coverage tests passed. Java coverage reproduced the missing batch-name failure. Updated its two documented exclusions, kept scalar coverage checks, and added SIMD-page evidence and bad-row length cases. mw-test cannot collect Rust tests here; use cargo directly.
