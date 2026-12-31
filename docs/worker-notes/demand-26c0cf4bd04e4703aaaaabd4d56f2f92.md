Continue the retained number forms implementation within its module scope.
Inspect the reported Go reader lint failure and prove it before changing code.
Run focused number form, fixture, citation, and lint checks; leave the whole gate to merge tests.
Keep existing function behavior and generated fixtures unchanged.
The retained implementation includes complete form lists and ratio tests. Reproducing the Go reader lint report before switching its reads to a rooted filesystem.
Reproduced G304 at the generated Rust reader. Replaced the unbounded path read with fs.ReadFile on the generated source filesystem; no lint exception or name list was added.
The Go API reader passes and golangci-lint reports 0 issues. Number form tests, citation check, Rust fmt, Clippy, Ruff, and lint-standard checks pass; module fixture tests are running.
All ten module test files and API names passed through mw-test; bibliography regression tests passed (9 tests). Generated tests use forms::tests module names, so rerun with that filter after the generated filter correctly rejected zero collected tests.
Final: fixed the retained Go G304 finding without an exception. Go API coverage and golangci-lint pass; 3 number-form tests, 4 generated tests, 9 bibliography tests, and all ten module test files pass. Fmt, Clippy, Ruff, lint standard, citation and generation checks pass. Whole gate is deferred to merge tests as required.
