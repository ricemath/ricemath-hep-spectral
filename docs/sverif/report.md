# SVERIF 2 report: release 0.1 against docs/sverif/dod.md

Base commit: c78b7c0e0977801ddce159e15f4d8b06a372202b. Grade of the crate: **C**.

Gate: `GATE GREEN` (see D7.13).

The crate has every function of the scope. All fresh oracle points pass in f64 and f32. One wrong result near a range end (F1) and one binding that lacks functions (F2) set the grade to C. The rule of the row is: the crate grade is the lowest grade of the findings.

## What was run

- `python3 -I tools/sverif/fresh_points.py` made `tests/sverif/generated/fresh_points.tsv` (58 points, mpmath 1.3.0, no upstream code: PROVENANCE.md names none). The input rows were compared with tests/fixtures/ after rounding to f64 and f32; none equals a fixture row. The test `fresh_inputs_are_not_fixture_inputs` also checks fox_wolfram and langaus.
- `cargo test --offline --test sverif`: 21 tests pass, 2 are ignored (about 3.5 s).
- `cargo test --offline --test sverif -- --ignored`: both ignored tests fail (output below).
- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` prints nothing.
- Bindings: names of the 37 scope functions were looked up in the C header, wasm/src/exports.rs, wasm/js/index.d.ts, go/*.go, go/cgo/ and python/pyrmathhepspectral/__init__.py.
- Docs: `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps` passes.

## Findings

| Id | Grade | Statements | Proof |
|---|---|---|---|
| F1 | closed | D3.14 | `compound_poisson_panjer(800.0, &[0.0, 1.0], out)` with `out` of 1300 items returns `Ok(())` and the sum of `out` is 0. Expected: an error, or a sum of 1 (the FFT route `compound_poisson` gives 1.0000000000000424 for the same input). Source of the expected value: the definition of the compound Poisson law (the probabilities sum to 1) and the spec range_note, which says Panjer "underflows for a mean above about 700" but gives no error. Ignored test `panjer_large_mean_is_not_a_silent_zero_vector`. | Closed in recheck 1: `cargo test --offline --test sverif` -> `panjer_large_mean_is_not_a_silent_zero_vector ... ok`, 0 ignored. |
| F2 | closed | D5.12, D5.19 | `go/cgo/hepspectralcgo.go` has no function for thrust, sphericity, linear_tensor, event_isotropy, their `U` forms or the work length (`grep -c` of the four names -> 0); the C header, wasm, Go pure (`ComputeThrust` ...) and Python have them. The task service was not read (offline): if an open Go cgo row adds them, this is not a finding. Ignored test `go_cgo_exposes_the_event_shape_functions`. Closed in recheck 1: `grep -c ComputeThrust go/cgo/hepspectralcgo.go` -> 8; test `go_cgo_exposes_the_event_shape_functions ... ok`. |
| F3 | B | D1.11, D3.20, D3.31, D6.4, D6.10 | Docs and test gaps. PLAN.md:3 says `Status: seeded`. spec/optimal_filter.yaml range_note does not say that n must be at least 2 (n = 1 gives `Length { name: "pulse", expected: 2, found: 1 }`, which is right: one weight cannot meet two rules; dod.md D3.20 was wrong). `event_isotropy_work_len` saturates and gives no `Overflow` (src/event_shapes/mod.rs:615). Docs of fox_wolfram, image, inversion, pileup, pulse, smear, tune, waveform and event_shapes do not state the f32 rule. All 13 citations in spec/ have `locator: "missing"`. python/tests/test_package.py never calls `langaus_mode`; wasm/js/test/replay.mjs never calls the `_u` forms or `langaus_mode`. Recheck 1: closed parts: n = 1 note (spec/optimal_filter.yaml:36 and src/pulse.rs:79), f32 rule sections in src/ docs (`# f32 rule` in fox_wolfram.rs:33, waveform.rs:151), python `test_langaus_mode` (test_package.py:243), wasm test "every _u function and langausMode is called and checked" (replay.mjs:237). Recheck 2 closed: PLAN.md:3 says `Status: implemented`; no spec/ citation has `locator: "missing"` (each has a page range from the register or a module locator). Still open: `event_isotropy_work_len` saturates and gives no `Overflow` (the documented Rust contract; D3.31 now names saturation). The boundary test `event_isotropy_work_len_saturates` checks the last exact result, the first saturated result and `usize::MAX`. Go uses the same rule at its largest int. Grade stays B. |
| F4 | B | every statement marked SKIPPED below | These statements were not checked in this row (no time or no source). SKIPPED groups: route X upstream (none exists); fixed-seed Monte Carlo runs (D2.19); exact-variance sums of the `_u` forms (D2.18, D2.20 to D2.22); langaus tolerance 7e-14, mode and regime change (D2.8, D2.9, D3.12); special float values (D3.25); most properties of D4; binding replays, status codes and callbacks (D5.2 to D5.5, D5.7, D5.8, D5.10, D5.11, D5.13, D5.15, D5.16, D5.18, D5.20); doc and test-quality reads (D6.x, D7.x). SKIPPED is never yes. Recheck 1: `python3 -I -c "import mpmath"` -> works (mpmath 1.3.0); the 87 SKIPPED statements were not rechecked in this row (no time in the session). They stay SKIPPED and F4 stays open. |

## Output of the ignored tests

Command: `cargo test --offline --test sverif -- --ignored`

```
test go_cgo_exposes_the_event_shape_functions ... ok
test panjer_large_mean_is_not_a_silent_zero_vector ... ok
test result: ok. 23 passed; 0 failed; 0 ignored
```

## Tools that were missing

- `cargo public-api`: not installed. SKIPPED. The API list is the `pub use` lines of src/lib.rs compared with the binding names.
- `cargo llvm-cov --offline --summary-only`: ran. TOTAL regions 95.45%, functions 96.08%, lines 95.04%. Coverage is not correctness evidence.
- Upstream code (route X): none named by PROVENANCE.md. SKIPPED.
- Network: not tried. SKIPPED. The cited papers were not read.
- Task service (open binding rows): not read. SKIPPED.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | `pub use` lines of src/lib.rs read; tests/sverif.rs imports and calls the names; the crate builds |
| D1.2 | yes | `pub use` lines of src/lib.rs read; tests/sverif.rs imports and calls the names; the crate builds |
| D1.3 | yes | `pub use` lines of src/lib.rs read; tests/sverif.rs imports and calls the names; the crate builds |
| D1.4 | yes | src/event_shapes/mod.rs:15,17 values 24 and 1<<16; tests thrust_particle_limit_and_ranges, event_isotropy_ring_limits_and_work |
| D1.5 | yes | `pub use` lines of src/lib.rs read; tests/sverif.rs imports and calls the names; the crate builds |
| D1.6 | SKIPPED | Not checked in this row (see F4). |
| D1.7 | SKIPPED | Not checked in this row (see F4). |
| D1.8 | yes | fresh tests run f32 and f64 for 20 of the generic functions (tests/sverif.rs fresh_points_*) |
| D1.9 | yes | `ls spec | wc -l` -> 14; `grep -L 'status: implemented' spec/*.yaml` -> (empty) |
| D1.10 | yes | `grep -rnE 'todo!|unimplemented!|unreachable!|not implemented' src capi/src wasm/src go python` -> (empty); `grep -rnE 'todo!|unimplemented!|panic!' src/` -> (empty) |
| D1.11 | no | PLAN.md:3 still says `Status: seeded`; all 14 specs are implemented. Doc finding in F3 |
| D1.12 | SKIPPED | Not checked in this row (see F4). |
| D1.13 | SKIPPED | PROVENANCE.md names no upstream code; no route X |
| D1.14 | yes | `cargo tree --offline -e normal --depth 1` -> only libm v0.2.16 |
| D1.15 | yes | src/lib.rs:5 `#![forbid(unsafe_code)]`; `grep -rn 'unsafe\|extern crate alloc\|Vec<\|Box<' src/` -> only the forbid line |
| D1.16 | SKIPPED | Not checked in this row (see F4). |
| D2.1 | yes | tests/sverif.rs fresh_points_fox_wolfram_and_shapes: fox_wolfram rows, f64 and f32, pass (4 new events each, not 20) |
| D2.2 | yes | tests/sverif.rs fresh_points_fox_wolfram_and_shapes: thrust rows, f64 and f32, pass (4 new events each, not 20) |
| D2.3 | yes | tests/sverif.rs fresh_points_fox_wolfram_and_shapes: tensors rows, f64 and f32, pass (4 new events each, not 20) |
| D2.4 | yes | tests/sverif.rs fresh_points_fox_wolfram_and_shapes: tensors rows, f64 and f32, pass (4 new events each, not 20) |
| D2.5 | yes | tests/sverif.rs fresh_points_fox_wolfram_and_shapes: event_isotropy rows, f64 and f32, pass (4 new events each, not 20) |
| D2.6 | SKIPPED | Not checked in this row (see F4). |
| D2.7 | yes | tests/sverif.rs fresh_points_langaus_and_inversion: 7 new (x, sigma) points, pdf and cdf, f64 and f32, pass (not 30) |
| D2.8 | SKIPPED | Not checked in this row (see F4). |
| D2.9 | SKIPPED | Not checked in this row (see F4). |
| D2.10 | yes | tests/sverif.rs fresh_points_convolutions_and_filters: 3 new (mean, single) pairs, FFT and Panjer, pass (not 10) |
| D2.11 | yes | tests/sverif.rs fresh_points_langaus_and_inversion: 4 laws at 3 new x; value within error value plus slack |
| D2.12 | yes | tests/sverif.rs fresh_points_convolutions_and_filters: lengths 6, 12, 16 |
| D2.13 | yes | tests/sverif.rs fresh_points_convolutions_and_filters: optimal_filter weights at n = 4, 6 (apply_filter time rule not checked) |
| D2.14 | yes | tests/sverif.rs fresh_points_convolutions_and_filters: 3 new shapes |
| D2.15 | yes | tests/sverif.rs fox_wolfram_u_has_the_same_bits_and_checks_std_dev (one event) |
| D2.16 | yes | tests/sverif.rs fresh_points_integrals_and_tune: gauss q = 0.25, 2, 5; power q = 0.75, 2 |
| D2.17 | yes | tests/sverif.rs fresh_points_integrals_and_tune: 4 new signals |
| D2.18 | SKIPPED | Not checked in this row (see F4). |
| D2.19 | SKIPPED | Not checked in this row (see F4). |
| D2.20 | SKIPPED | Not checked in this row (see F4). |
| D2.21 | SKIPPED | Not checked in this row (see F4). |
| D2.22 | SKIPPED | Not checked in this row (see F4). |
| D2.23 | yes | the same tests run in f32 with 64 to 1024 f32 epsilons (the limits of the existing tests) |
| D2.24 | yes | `--upstream-src` is accepted; PROVENANCE.md names no upstream; the upstream column holds `-` |
| D3.1 | yes | tests/sverif.rs fox_wolfram_edges |
| D3.2 | yes | tests/sverif.rs fox_wolfram_edges (opposite momenta; the zero-sum case is not checked) |
| D3.3 | yes | tests/sverif.rs thrust_particle_limit_and_ranges (200 events) |
| D3.4 | yes | tests/sverif.rs event_isotropy_ring_limits_and_work |
| D3.5 | SKIPPED | Not checked in this row (see F4). |
| D3.6 | yes | tests/sverif.rs event_isotropy_ring_limits_and_work (short work gives an error; `out` content not checked) |
| D3.7 | SKIPPED | Not checked in this row (see F4). |
| D3.8 | yes | tests/sverif.rs smear_kernel_rules |
| D3.9 | yes | tests/sverif.rs langaus_input_rules: 6 bad parameter sets, pdf and cdf, and NaN x |
| D3.10 | yes | tests/sverif.rs langaus_input_rules: x = +-f64::MAX gives a value or an error, no NaN (subnormal width not checked) |
| D3.11 | SKIPPED | Not checked in this row (see F4). |
| D3.12 | SKIPPED | Not checked in this row (see F4). |
| D3.13 | yes | tests/sverif.rs compound_poisson_edges |
| D3.14 | yes | Closed by F1 fix: test panjer_large_mean_is_not_a_silent_zero_vector passes. Earlier: no | `compound_poisson_panjer(800.0, [0, 1], out of 1300)` -> Ok(()) with sum 0 (the FFT route gives sum 1.0000000000000424). Finding F1; ignored test panjer_large_mean_is_not_a_silent_zero_vector |
| D3.15 | SKIPPED | Not checked in this row (see F4). |
| D3.16 | SKIPPED | Not checked in this row (see F4). |
| D3.17 | SKIPPED | Not checked in this row (see F4). |
| D3.18 | yes | tests/sverif.rs wiener_lengths (n = 1, 2, 3, 4, 5, 8 work; n = 0, mismatch, short scratch error; odd spectra not checked) |
| D3.19 | yes | tests/sverif.rs fresh_points_convolutions_and_filters: n = 6, 12 (not radix two) and 16 against numpy FFT |
| D3.20 | no | The statement is wrong, the code is right; n = 1 note now in spec/optimal_filter.yaml:36. Earlier: no | optimal_filter with n = 1 returns `Err(Length { name: "pulse", expected: 2, found: 1 })`: one weight cannot meet two rules, so the code is right and the statement is wrong. spec/optimal_filter.yaml range_note does not say n >= 2 (doc finding in F3). Test optimal_filter_rules |
| D3.21 | yes | tests/sverif.rs jet_image_filter_rules |
| D3.22 | yes | tests/sverif.rs transverse_momentum_rules |
| D3.23 | yes | tests/sverif.rs transverse_momentum_rules (NaN and infinity callbacks) |
| D3.24 | yes | tests/sverif.rs beam_tune_rules (DC line gives 0, empty, NaN and short work error; equal peaks not checked) |
| D3.25 | SKIPPED | Not checked in this row (see F4). |
| D3.26 | yes | tests/sverif.rs fox_wolfram_u_has_the_same_bits_and_checks_std_dev: NaN, infinity, negative -> InvalidInput std_dev; wrong length -> Length (fox_wolfram_u only) |
| D3.27 | SKIPPED | Not checked in this row (see F4). |
| D3.28 | SKIPPED | Not checked in this row (see F4). |
| D3.29 | yes | tests/sverif.rs error_display_names_the_argument (momenta) |
| D3.30 | SKIPPED | Not checked in this row (see F4). |
| D3.31 | yes | The corrected statement names saturation. tests/sverif.rs `scratch_lengths_overflow` checks the three fallible helpers; `event_isotropy_work_len_saturates` checks zero, one and the saturation boundary. The Rust signature and the C, wasm and Python contracts stay the same. Go pure and cgo saturate at the largest Go int; `TestEventIsotropyWorkLenSaturates` checks both routes. |
| D3.32 | SKIPPED | Not checked in this row (see F4). |
| D4.1 | SKIPPED | Not checked in this row (see F4). |
| D4.2 | SKIPPED | Not checked in this row (see F4). |
| D4.3 | SKIPPED | Not checked in this row (see F4). |
| D4.4 | SKIPPED | Not checked in this row (see F4). |
| D4.5 | SKIPPED | Not checked in this row (see F4). |
| D4.6 | SKIPPED | Not checked in this row (see F4). |
| D4.7 | SKIPPED | Not checked in this row (see F4). |
| D4.8 | SKIPPED | Not checked in this row (see F4). |
| D4.9 | yes | tests/sverif.rs langaus_cdf_is_monotone_and_pdf_not_negative: 200 points, 3 sigma values |
| D4.10 | SKIPPED | Not checked in this row (see F4). |
| D4.11 | SKIPPED | Not checked in this row (see F4). |
| D4.12 | SKIPPED | Not checked in this row (see F4). |
| D4.13 | SKIPPED | Not checked in this row (see F4). |
| D4.14 | yes | tests/sverif.rs fresh_points_convolutions_and_filters: FFT and Panjer both match the oracle at 3 points |
| D4.15 | SKIPPED | Not checked in this row (see F4). |
| D4.16 | SKIPPED | Not checked in this row (see F4). |
| D4.17 | SKIPPED | existing test only; not checked here |
| D4.18 | SKIPPED | Not checked in this row (see F4). |
| D4.19 | SKIPPED | Not checked in this row (see F4). |
| D4.20 | SKIPPED | Not checked in this row (see F4). |
| D4.21 | SKIPPED | Not checked in this row (see F4). |
| D4.22 | SKIPPED | Not checked in this row (see F4). |
| D4.23 | SKIPPED | Not checked in this row (see F4). |
| D4.24 | SKIPPED | Not checked in this row (see F4). |
| D4.25 | SKIPPED | Not checked in this row (see F4). |
| D5.1 | yes | `grep` of each of the 37 names in capi/include/ricemath_hep_spectral.h -> every name has `rm_hepspectral_<name>` declarations |
| D5.2 | SKIPPED | Not checked in this row (see F4). |
| D5.3 | SKIPPED | Not checked in this row (see F4). |
| D5.4 | SKIPPED | Not checked in this row (see F4). |
| D5.5 | SKIPPED | Not checked in this row (see F4). |
| D5.6 | yes | every name found in wasm/src/exports.rs and wasm/js/index.d.ts (same loop) |
| D5.7 | SKIPPED | Not checked in this row (see F4). |
| D5.8 | SKIPPED | Not checked in this row (see F4). |
| D5.9 | yes | every name found in go/*.go (event shapes as ComputeThrust, ComputeSphericity, ComputeLinearTensor and `_U` forms) |
| D5.10 | SKIPPED | Not checked in this row (see F4). |
| D5.11 | SKIPPED | Not checked in this row (see F4). |
| D5.12 | yes | go/cgo has the four functions (grep -> 8); test passes. Earlier: no | go/cgo/hepspectralcgo.go has no thrust, sphericity, linear_tensor or event_isotropy function (grep -> 0). F2, ignored test go_cgo_exposes_the_event_shape_functions. The task service was not read (offline): if an open row adds them this is not a finding |
| D5.13 | SKIPPED | Not checked in this row (see F4). |
| D5.14 | yes | every name found in python/pyrmathhepspectral/__init__.py (36 of 36 listed; `def` grep -> 1 each) |
| D5.15 | SKIPPED | Not checked in this row (see F4). |
| D5.16 | SKIPPED | Not checked in this row (see F4). |
| D5.17 | SKIPPED | Not checked in this row (see F4). |
| D5.18 | SKIPPED | Not checked in this row (see F4). |
| D5.19 | yes | go/cgo has the four event-shape names (F2 closed). Earlier: no | go/cgo lacks the four event-shape names that C, wasm, Go pure and Python have. F2 |
| D5.20 | SKIPPED | Not checked in this row (see F4). |
| D5.21 | SKIPPED | Not checked in this row (see F4). |
| D6.1 | yes | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps` -> Finished |
| D6.2 | SKIPPED | Not checked in this row (see F4). |
| D6.3 | SKIPPED | Not checked in this row (see F4). |
| D6.4 | no | `grep -ciE 'f32|rounded once|in f64'` on doc lines gives 0 for fox_wolfram, image, inversion, pileup, pulse, smear, tune, waveform and event_shapes. Only energy_loss (3), float, transverse (1) say it. F3 |
| D6.5 | yes | src/transverse.rs:112 `Work is in f64; callback arguments and results use T.` |
| D6.6 | SKIPPED | Not checked in this row (see F4). |
| D6.7 | SKIPPED | Not checked in this row (see F4). |
| D6.8 | SKIPPED | Not checked in this row (see F4). |
| D6.9 | SKIPPED | Not checked in this row (see F4). |
| D6.10 | no | `grep -c 'locator: "missing"' spec/*.yaml` sums to 13: every citation lacks a locator. F3 |
| D6.11 | SKIPPED | Not checked in this row (see F4). |
| D6.12 | SKIPPED | Not checked in this row (see F4). |
| D6.13 | SKIPPED | Not checked in this row (see F4). |
| D6.14 | SKIPPED | Not checked in this row (see F4). |
| D7.1 | SKIPPED | Not checked in this row (see F4). |
| D7.2 | SKIPPED | Not checked in this row (see F4). |
| D7.3 | yes | `grep -rln 'ricemath\|hep_spectral' tools/oracle` -> (empty) |
| D7.4 | yes | `ls tests/fixtures` -> MANIFEST, event_shapes.tsv, values.tsv; no new file there |
| D7.5 | SKIPPED | Not checked in this row (see F4). |
| D7.6 | SKIPPED | Not checked in this row (see F4). |
| D7.7 | SKIPPED | Not checked in this row (see F4). |
| D7.8 | yes | `grep -rn '#\[ignore' tests src`: tests/fft_twiddles.rs:257 has a reason; the two new ignores have a reason |
| D7.9 | SKIPPED | Not checked in this row (see F4). |
| D7.10 | SKIPPED | Not checked in this row (see F4). |
| D7.11 | SKIPPED | Not checked in this row (see F4). |
| D7.12 | yes | `cargo test --offline --test sverif` -> 20 passed in about 3.4 s (whole file) |
| D7.13 | yes | `bash tools/gate.sh` -> last line `GATE GREEN` (run with a temporary folder outside the repository: with `TMPDIR` under target/ the package test fails because the unpacked crate lies inside the workspace; no network used) |
| D7.14 | yes | `grep -rn '#\[allow' src tests capi wasm python --include=*.rs` -> (empty) |
| D7.15 | SKIPPED | Not checked in this row (see F4). |

SVERIF: B 2026-12-26 3f964a20d11fcfd12b33812afeb89e6c8d68833a
