KEY_TAIL: SVERIF-FIX-1-PANJER-LARGE-MEAN
TITLE: Hepspectral SVERIF fix 1: compound_poisson_panjer must not return a zero vector for a large mean
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (grade C). `compound_poisson_panjer(800.0, [0, 1], out of 1300)` returns Ok with a sum of 0; the FFT route gives 1. Turn on the ignored test `panjer_large_mean_is_not_a_silent_zero_vector` in tests/sverif.rs. Make the function return `Error::Overflow` when exp(-mean) underflows, or compute the start in a way that does not underflow; then update the doc comment and spec/compound_poisson.yaml range_note. Files it may change: src/pileup.rs, spec/compound_poisson.yaml, tests/pileup.rs, tests/sverif.rs (remove the `#[ignore]` line only), docs/methods/. Do not change tests/fixtures/. Pass when: `tools/gate.sh` exits 0, its last line is `GATE GREEN`, and `cargo test --offline --test sverif -- --ignored` no longer lists F1.
CRITERIA:
1. Given mean 800 and single [0, 1], when compound_poisson_panjer runs with an out of 1300 items, then it returns an error or a vector whose sum is within 1e-6 of 1.
2. Given mean 0.25 to 700, when compound_poisson_panjer runs, then the result still equals the fixtures of tests/fixtures/values.tsv within their scale.
3. Given the doc comment and the spec of compound_poisson_panjer, when they are read, then they state the largest mean and the error for a larger one.

KEY_TAIL: SVERIF-FIX-2-GO-CGO-EVENT-SHAPES
TITLE: Hepspectral SVERIF fix 2: add the event-shape functions to the Go cgo binding
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (grade C). go/cgo/hepspectralcgo.go has no ComputeThrust, ComputeSphericity, ComputeLinearTensor, EventIsotropy or their `U` and work-length forms, while the C header, wasm, Go pure and Python have them. Check the task service first: if an open Go cgo row already adds them, close this row as a duplicate. Turn on the ignored test `go_cgo_exposes_the_event_shape_functions` in tests/sverif.rs. Files it may change: go/cgo/, tests/sverif.rs (remove the `#[ignore]` line only), docs/go.md. Limits: Go only; no change to capi/. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given go/cgo/hepspectralcgo.go, when it is read, then it has the four event-shape functions, their `U` forms and the work-length function, in f64 and f32.
2. Given the rows of tests/fixtures/event_shapes.tsv, when the cgo test runs, then each row matches within its tolerance and the error codes map to the same Go errors as Go pure.
3. Given `cargo test --offline --test sverif -- --ignored`, when it runs, then F2 no longer fails.

KEY_TAIL: SVERIF-FIX-3-DOCS-AND-TESTS
TITLE: Hepspectral SVERIF fix 3: f32 rule in the docs, n = 1 optimal_filter range note, binding replay gaps
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (grade B) and F4 (grade B, the statements that were SKIPPED). Add to the doc comment of each function the f32 rule (formulas with published f64 coefficients compute in f64 and round once; general algorithms use the caller's number type); say in spec/optimal_filter.yaml range_note and in the doc that n must be at least 2; say in the doc of event_isotropy_work_len that it saturates; add `langaus_mode` to python/tests/test_package.py and the `_u` and mode functions to wasm/js/test/replay.mjs. Replace PLAN.md "Status: seeded" only if the owner lets this row change PLAN.md. Files it may change: src/ (doc comments only), spec/optimal_filter.yaml, python/tests/, wasm/js/test/. Limits: no code change in src/ other than doc comments. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function of src/, when its doc is read, then it states which f32 rule it follows.
2. Given spec/optimal_filter.yaml and the doc of optimal_filter, when they are read, then they say that n is at least 2 and that n = 1 gives a length error.
3. Given python/tests/test_package.py, when it runs, then langaus_mode is called and its result is checked.
4. Given wasm/js/test/replay.mjs, when it runs under Node, then each `_u` function and langaus_mode is called and its result is checked.
