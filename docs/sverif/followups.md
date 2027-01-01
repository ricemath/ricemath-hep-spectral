# Verification repair register

The earlier follow-up descriptions are kept below as historical input.
This repair register states the current evidence and limits.
Recheck 5 (2027-01-01) re-ran the closed findings; F1 to F3 and F5 to F8 hold. Grade: B, from F4.
A sampled check proves only its stated inputs. It is not a proof for all floats.

## Findings

- F1 repaired: `tests/sverif.rs::panjer_large_mean_is_not_a_silent_zero_vector` checks the former silent zero result. The retained implementation returns overflow when the recursion start underflows.
- F2 repaired: `tests/sverif.rs::go_cgo_exposes_the_event_shape_functions` checks the missing binding names. The cgo replay tests exercise them.
- F3 repaired: the plan states implemented status. `spec/optimal_filter.yaml` and the function doc require at least two samples. `tests/sverif.rs::optimal_filter_rules` checks this limit. D3.20 below corrects the stale done bar.
- F4 repaired as an evidence register: every skipped statement has an entry below. Bounded checks have named tests. Claims that exceed those checks stay limited. This does not assert that every original statement is proved.
- F5 repaired: `tests/sverif.rs::fixtures_cover_error_cases` checks generated error rows. No fixture value was changed for this repair.
- F6 repaired: `tests/sverif.rs::c_header_states_the_write_code` checks the reserved status mapping.
- F7 repaired: the retained `src/error.rs` doc marks `Error::Write` as reserved. No public function takes a writer. Removing the variant would break the public error type. `tests/shared_workflows.rs::error_write_is_a_documented_reserved_variant` checks the reason, C header and Go name. Reachability is not claimed.
- F8 repaired: retain the authorized correction of PLAN.md:3. It states that the root manifest has no `publish = false` and does not claim publication. `tests/shared_workflows.rs::root_manifest_and_plan_agree_on_publish` checks that sentence. Retain `tests/shared_workflows.rs::version_is_0_1_0_and_the_crate_can_be_published`.

## Package regression

- Repaired: the reserved error, manifest/plan, and follow-up checks now live in
  `tests/shared_workflows.rs`. The package excludes this repository suite.
  These checks require the C header, Go sources, PLAN.md, and verification docs.
  Their assertions are retained and run in the checkout.
  `mw-test --full tests/sverif.rs tests/shared_workflows.rs` checks both suites.
  The packaged `sverif` tests use only files included in the crate.
  The package-layout replay failed all three checks before this move.
  After the move, `mw-test --full tests/sverif.rs` in the unpacked crate
  passes all 61 tests. In the checkout, the verification suite passes 61 tests
  and the shared workflow suite passes 10 tests. No test is ignored.

## Statement evidence and limits

| Statement | Repair or reason |
|---|---|
| D1.13 | No upstream package or version is identified in PROVENANCE.md. Route X cannot be closed from this repository. Do not choose a prohibited package as a substitute. |
| D1.16 | Repaired by F8. Registry publication was not checked and is not claimed. |
| D2.6 | Repaired: `fresh_points_convolutions_and_filters` checks fresh Gaussian convolutions in both precisions. `smear_kernel_delta_and_linearity` and `tests/smear.rs` check custom kernels. |
| D2.8 | Limited: `tests/energy_loss.rs::tail_accuracy_through_one_thousand` uses a separate Laplace contour, refinement, and the four-epsilon f32 limit. Its f64 assertion now enforces the 7e-14 limit of spec/langaus.yaml, in place of 1e-10. The test covers the named grid, not new nearby points. It is still not a bound over the full continuous domain. Do not replace the claim with a passing wider limit. |
| D2.9 | Limited: `langaus_mode_is_a_maximum_and_not_the_location` checks the density on both sides of the mode. It does not supply an independently computed argmax. The fresh-point generator has no mode reference; a density self-check alone cannot certify an independent mode error. |
| D2.18 | Repaired for linear forms: `smear_u_is_the_exact_variance_and_has_the_same_value_bits`, `tests/image.rs::u_variances_equal_the_direct_sum_and_values_have_the_same_bits`, `tests/pulse.rs::apply_uncertainty_direct_sum_and_bits`, and `wiener_uncertainty_matches_an_independent_dft` compare with sums of the variance formula. The last test uses its own DFT, not the crate transform. `compound_poisson_u` is first order, not a linear transform; its scatter check is in `tests/pileup.rs::uncertainties_match_monte_carlo_and_values_keep_their_bits`. |
| D2.19 | Limited: `tests/image.rs::fox_wolfram_u_agrees_with_a_monte_carlo_run` uses 20000 samples and a sampling-error limit. Energy loss, tune and pileup have smaller fixed-seed runs. Event shapes have finite-difference checks. The proposed five-percent claim for every nonlinear function is not valid without small-error and nondegeneracy assumptions. Thrust ties, repeated tensor eigenvalues and competing tune peaks are excluded by the public contracts. No universal Monte Carlo guarantee is claimed. |
| D3.12 | Repaired for the actual contour switches: `langaus_contour_switches_are_continuous` checks ten boundary/resolution pairs, plus zero against tiny resolution. The limit is 512 machine epsilons in absolute scale to cover quadrature rounding. This is a continuity check, not the independent relative density bound of D2.8. |
| D3.17 | Cannot certify the original statement for arbitrary slow callbacks. `src/inversion.rs` assumes power decay or faster for its tail estimate. A finite set of callback samples cannot bound an unspecified tail. `tests/inversion.rs::a_hard_limit_still_gives_an_error_value` checks a defined Laplace law and a panel limit. The original done-bar statement is retained as unproved; this limit does not weaken an executable check. |
| D3.20 | Repaired: one weight cannot satisfy the two independent pulse constraints. `optimal_filter_rules` checks the length error for one sample. The spec and public doc already require two. The done bar now agrees. |
| D3.25 | Limited: `tests/edge_inputs.rs` sweeps special f64 values and count limits. It does not run the whole matrix in f32 or over every uncertain form. `langaus_f32_at_the_limit_is_not_a_silent_infinity` checks a narrower f32 case. A finite table cannot prove the no-panic claim for every float and callback. |
| D3.28 | Repaired by F7: reserved does not mean reachable. The done bar now says so. |
| D3.30 | Repaired for input errors: `input_error_leaves_out_unchanged`, `invalid_deviations_leave_both_outputs_unchanged_in_both_precisions`, and the buffer tests in `tests/pulse.rs` and `tests/waveform.rs` check sentinel outputs. Docs distinguish input errors from arithmetic overflow. No transaction guarantee is added for overflow where the doc excludes it. |
| D3.32 | Limited: `langaus_f32_at_the_limit_is_not_a_silent_infinity` and `scratch_lengths_overflow` check specified limits. No exhaustive f32/f64 comparison exists over all public functions. Inputs above f32::MAX are already infinity after conversion and cannot be treated as finite f32 inputs. |
| D5.18 | Limited: `capi/tests/replay.rs` compares C and Rust bits. Python checks native reference bits in `python/tests/test_package.py`; wasm tests compare value bits with uncertain forms. `go/cgo/hepspectralcgo_test.go` reports equal bits but permits numeric differences. Go uses standard-library mathematics; global bit identity with libm is not promised by these checks. The five-rows-per-function all-binding claim is not proved. |
| D6.2 | Limited after doc read: all base functions have error sections or explicit links to the base contract. Units are stated for momenta, tune, widths and deviations. The docs do not state a unit for every argument; for example `density_at` leaves the reciprocal unit of its Fourier variable implicit. Do not report the stronger literal statement as proved. |
| D6.3 | Repaired by doc read: method references and source gaps are recorded in the public docs and `docs/bibliography/functions.toml`. General convolution functions have no cited paper in their specs. A citation is not proof that a paper was read: the register retains `read: none`. |
| D6.7 | Limited after doc read: buffer APIs state their policy or inherit it. `smear_kernel_u` inherits `smear_u`; waveform and image docs distinguish overflow from input failure. `compound_poisson` and its uncertain form did not state the input-error output policy explicitly; this is recorded as a documentation limit, not an all-error transaction promise. Scalar-returning functions have no output buffer to preserve. |
| D6.8 | Repaired by doc read: the uncertainty docs specify independent errors and exact linear or derivative propagation. `smear_kernel_u` inherits `smear_u`; `langaus_cdf_u` inherits `langaus_pdf_u`. Event-shape docs give derivatives and exclude ties or repeated eigenvalues. |
| D7.1 | Limited: `tests/sverif.rs::close` states factor * epsilon * max(1, oracle size). The call sites use factors 64, 256 or 1024. The spec has no numeric accuracy limit for most functions. These budgets are test thresholds, not measured physical uncertainty or proven error bounds. D2.8 records the specific tighter-claim gap. No limit was widened. |
| D7.9 | Limited: value replay tests use generated oracles, while symmetry, determinism and value-bit tests compare crate results with crate results on purpose. Those comparisons test invariants and cannot prove the formula alone. The independent DFT check removes that dependency for the new Wiener variance check. A complete audit of every property test is not claimed. |
| D7.10 | Limited: fresh-point tests verify their inputs differ from fixtures after rounding in both types (`fresh_inputs_are_not_fixture_inputs`). This is not an audit of every property test in every binding. Reuse of fixture inputs for a binding parity check is intentional; parity alone is not an independent numeric oracle. |

## Tool limits

- `cargo public-api` is not required for these repairs. Rust imports and binding declarations check the named scope; no claim is made about a complete generated API diff.
- No upstream source is identified. No network read or source-text comparison was made.
- Task service status cannot be checked here. This task forbids access to the REST API and live services.
- The full gate and coverage run belong to merge checks. This run uses `mw-test --full` with explicit test files. Its `--full` option disables Python affected-file selection; it does not run the whole project suite.

## Historical follow-up descriptions

These descriptions are retained unchanged. Their old acceptance text is not
a claim that the present implementation has a writer API or a publish key.

KEY_TAIL: SVERIF-FIX-R4-1-ERROR-WRITE-AND-PUBLISH
TITLE: Hepspectral SVERIF fix R4-1: Error::Write is unreachable and the root manifest lacks publish = false
SIZE: m
DEPENDS_ON: none
TEXT: Findings F7 (D3.28) and F8 (D1.16), grade B. Ignored tests `error_write_is_reachable_from_a_public_call` and `root_manifest_states_publish_false` in tests/sverif.rs. Decide with the owner: return `Error::Write` from a public call, or  <<cut 289 chars by kit>>
CRITERIA:
1. Given src/, when it is searched, then a public call returns Error::Write or the variant is gone.
2. Given Cargo.toml and PLAN.md:3, when they are read, then both agree on `publish = false`.
3. Given the head, when `cargo test --offline --test sverif` runs, then both tests pass and none is ignored.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-2-SKIPPED-STATEMENTS
TITLE: Hepspectral SVERIF fix R4-2: check the 19 SKIPPED statements that are left
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (grade B, no ignored test). 19 statements of docs/sverif/report.md stay SKIPPED: the Monte Carlo run (D2.19), the table runs (D3.25, D3.30, D3.32), the read of every doc comment (D6.2, D6.3, D6.7, D6.8), the self-reference  <<cut 380 chars by kit>>
CRITERIA:
1. Given the report, when the statement table is read, then fewer than 10 statements are SKIPPED and each other one is yes or no with evidence.
2. Given a statement found no, when the report is read, then it is a finding with a grade and an ignored failing test.
3. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 619 bytes)
