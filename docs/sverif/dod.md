SVERIF definitions of done, written from the inputs only, 2026-12-26, base c78b7c0e0977801ddce159e15f4d8b06a372202b

## Input limits

Inputs read: PLAN.md, AGENTS.md, PROVENANCE.md, every file of spec/ (fields `functions`, `signatures`, `range_note`, `citations`, `validation`, `types`), the `pub use` lines of src/lib.rs, the function names of the C header, wasm exports, Go and Python surfaces. No function body in src/, no test, no oracle script and no test run was read.

- SKIPPED: upstream source. PROVENANCE.md says "No upstream code is ported" and names no upstream package of this crate. PLAN.md names the libraries it replaces (convolution, FFTLog, NUFFT, SHT) but no module and no version. So there is no list of upstream public functions to compare. The D1 scope list below comes from PLAN.md "Functions" and the spec `functions` fields. Route X (upstream) is not available; D2 checks use route O (the crate's oracle) and the spec formula.
- SKIPPED: network. No download was tried. Cited papers are `read: none` in the specs; no formula was checked against a paper text.
- The specs state no numeric tolerance except in `langaus.yaml` (relative density error below 7e-14 in f64, four machine epsilons in f32). Other tolerances are the `scale` column of tests/fixtures/values.tsv and the route tolerances of the gate. SVERIF-2 must report each missing tolerance as a doc finding (D7.1).
- The "f64 coefficient" rule of D6 comes from owner decision D45 as given in the SVERIF row. No file of the repository states it; SVERIF-2 checks that each function doc says it.

How to read the table: "Check" says how SVERIF-2 gives a yes or no. "O" is a fresh oracle point outside tests/fixtures/. "P" is a property run. "R" is a read of a file with a line filter. "C" is a command.

## D1 Scope complete

| Id | Statement | Input | Check |
|---|---|---|---|
| D1.1 | Each function named in PLAN.md "Functions" exists as `pub` and is re-exported by src/lib.rs: fox_wolfram, thrust, sphericity, linear_tensor, event_isotropy, smear, smear_kernel, langaus_pdf, langaus_cdf, compound_poisson, compound_poisson_panjer, density_at, distribution_at, wiener_deconvolve, optimal_filter, apply_filter, jet_image_filter, fox_wolfram_u, transverse_momentum, beam_tune. | PLAN.md:10-20 | C: `grep -n 'pub use' src/lib.rs`; each name present |
| D1.2 | Each `_u` form named in PLAN.md exists: thrust_u, sphericity_u, linear_tensor_u, smear_u, smear_kernel_u, langaus_pdf_u, langaus_cdf_u, compound_poisson_u, wiener_deconvolve_u, apply_filter_u, jet_image_filter_u, fox_wolfram_u, beam_tune_u, linear_tensor_u. | PLAN.md:11-20, 39 | C: same grep |
| D1.3 | Each type of the scope exists and is exported: Thrust, Sphericity, LinearTensor, RingMetric, Langaus, Inverted, InversionLimits, PulseEstimate, Error, Float. | PLAN.md:11-15,17; spec `types` fields | C: grep `pub use` |
| D1.4 | Each constant of the scope exists: MAX_THRUST_PARTICLES = 24 and MAX_RING_POINTS = 65536. | spec/thrust.yaml range_note; spec/event_isotropy.yaml range_note | R: `grep -n 'pub const' src/event_shapes/mod.rs` |
| D1.5 | Each helper named in a spec `functions` field exists: smear_scratch_len, smear_kernel_scratch_len, compound_poisson_scratch_len, event_isotropy_work_len, langaus_mode. | spec/smear.yaml, compound_poisson.yaml, event_isotropy.yaml, langaus.yaml | C: grep `pub use` |
| D1.6 | Each function in the spec `functions` lists is in a `pub use` line and each `pub use` function is in a spec `functions` list. Any name in only one place is a finding. | spec/*.yaml `functions` | C: script that diffs the two name sets |
| D1.7 | Each function that the spec `signatures` field gives has the same name, argument order and return type in src (read with `grep -n 'pub fn'`). | spec/*.yaml `signatures` | R: compare signature lines |
| D1.8 | Each generic function is generic over the sealed `Float` trait and works for both f32 and f64. | PLAN.md:6, 22-23 | P: compile a call of each function with f32 and with f64 |
| D1.9 | The count of spec files is 14 and each has `status: implemented`. No `status: planned` remains. | spec/*.yaml line 3 | C: `grep -L 'status: implemented' spec/*.yaml` prints nothing |
| D1.10 | No `todo!`, `unimplemented!`, `unreachable!` stub or "not implemented" error text remains in src/, capi/src, wasm/src, go/, python/. | PLAN.md:3 ("Status: seeded") | C: grep prints nothing |
| D1.11 | PLAN.md "Status: seeded" and "The other functions come row by row" is out of date if all specs are implemented. A stale sentence is a doc finding, not a code finding. | PLAN.md:3-4 | R |
| D1.12 | PLAN.md lists these items as not in 0.1: isotropy on the full sphere (optimal transport), an adapter for awkward arrays, a fit program. None of them is exported. | PLAN.md:27 | C: grep of `pub use` and of binding names for sphere, awkward, fit |
| D1.13 | The upstream public functions of the module cannot be listed (see Input limits). The statement "each upstream function is in scope or excluded" is marked SKIPPED, and SVERIF-3 names the libraries of PLAN.md:27 as the place to look for later functions. | PLAN.md:27; PROVENANCE.md:3 | R: this file |
| D1.14 | PLAN.md says each recipe has a private implementation: Fox-Wolfram is the direct sum over pairs, the transverse integral uses Ogata's rule, the convolutions use a private FFT. Cargo.toml lists `libm` as the only dependency. | PLAN.md:27, 31; AGENTS.md:9 | C: `cargo tree -e normal --depth 1` |
| D1.15 | `no_std`, no allocation, no `unsafe` in src/. | PLAN.md:31; AGENTS.md:33 | C: `grep -rn 'unsafe\|extern crate alloc\|Vec<\|Box<' src/` prints nothing; src/lib.rs has `no_std` |
| D1.16 | PLAN.md agrees with the root manifest: it has no publish = false key. Publication status is not inferred from that absence. | PLAN.md:3; Cargo.toml | C: root_manifest_and_plan_agree_on_publish |

## D2 Formula correct

Each check draws new points with the crate's oracle (route O) at its stated precision. No point comes from tests/fixtures/. No value is typed by hand.

| Id | Statement | Input | Check |
|---|---|---|---|
| D2.1 | fox_wolfram: H_0 = 1 and H_l = sum over pairs of |p_i||p_j| P_l(cos theta_ij) / (sum |p|)^2 for l = 0 to out.len()-1, as in the spec formula, at 20 new random event sets in f64 and f32. | spec/fox_wolfram.yaml formula, range_note | O |
| D2.2 | thrust returns the maximum over axes of sum |p.n| / sum |p|, and its major and minor values, at 20 new events of 2 to 24 particles. | spec/thrust.yaml | O |
| D2.3 | sphericity returns the eigenvalue-based shape of the quadratic momentum tensor as the spec formula says. | spec/tensors.yaml | O |
| D2.4 | linear_tensor returns the shape of the linear momentum tensor; a zero momentum has no weight. | spec/tensors.yaml range_note | O |
| D2.5 | event_isotropy equals the closed-form distance of the transverse-momentum weights to an even ring, in radians, at 20 new events and 3 ring sizes. | spec/event_isotropy.yaml formula | O |
| D2.6 | smear equals the Gaussian convolution of the density on the grid; smear_kernel equals the direct convolution with the given odd kernel. | spec/smear.yaml | O and P (direct sum) |
| D2.7 | langaus_pdf and langaus_cdf equal the oracle law of location + width * Landau + sigma * Normal at 30 new points over x in [-5, 1000] and sigma/width in {0, 0.5, 2}. | spec/langaus.yaml formula | O |
| D2.8 | Langaus relative density error is below 7e-14 in f64 and below 4 machine epsilons in f32 at x = 20, 50, 100, 300, 1000 and sigma/width = 0, 0.5, 2, at new nearby points. | spec/langaus.yaml range_note | O |
| D2.9 | langaus_mode returns the argmax of the oracle density to the tolerance of the mode search. | spec/langaus.yaml | O |
| D2.10 | compound_poisson (FFT) and compound_poisson_panjer equal the oracle sum of the compound Poisson definition at 10 new (mean, single) pairs. | spec/compound_poisson.yaml | O |
| D2.11 | density_at and distribution_at equal the oracle inversion (Gil-Pelaez) for 3 new characteristic functions (normal, exponential, a mixture), and the error value is not below the true error. | spec/characteristic_inversion.yaml | O |
| D2.12 | wiener_deconvolve equals the oracle filter H* S / (|H|^2 S + N) in DFT order for 5 new lengths, power of two and not. | spec/wiener_deconvolve.yaml | O |
| D2.13 | optimal_filter returns the oracle weights and variances (Gatti and Manfredi) for 5 new positive definite covariances. apply_filter returns amplitude and time with the first-order time rule. | spec/optimal_filter.yaml | O |
| D2.14 | jet_image_filter equals the direct 2-D filter definition at 5 new image and kernel shapes. | spec/jet_image_filter.yaml | O and P |
| D2.15 | fox_wolfram_u values have the same bits as fox_wolfram. | PLAN.md:43; spec/fox_wolfram_u.yaml | P: `to_bits` equality at 20 events |
| D2.16 | transverse_momentum equals the oracle integral of b f(b) J_0(q b) at new q and f (for example f = exp(-b^2/2), f = 1/(1+b^2)^2). | spec/transverse_momentum.yaml | O |
| D2.17 | beam_tune equals the oracle frequency of the largest peak of the spectrum of the turns, to the stated refinement, at 5 new signals. | spec/beam_tune.yaml | O |
| D2.18 | Each `_u` uncertainty equals the exact variance for linear transforms, var(y_k) = sum_j (A_kj s_j)^2: smear_u, smear_kernel_u, wiener_deconvolve_u, jet_image_filter_u, apply_filter_u, compound_poisson_u (first order). | PLAN.md:42 | P: direct sum with the same inputs |
| D2.19 | For the non-linear functions (thrust_u, sphericity_u, linear_tensor_u, langaus_*_u, beam_tune_u, fox_wolfram_u, compound_poisson_u) the uncertainty agrees with a fixed-seed Monte Carlo run of at least 20000 samples within 5 percent for small std_dev. | PLAN.md:42 | P |
| D2.20 | The value part of each `_u` function has the same bits as the plain function. | PLAN.md:43 | P: bit equality, 13 pairs |
| D2.21 | A std_dev of zeros gives an uncertainty of exactly zero in each `_u` function. | PLAN.md:43 | P |
| D2.22 | A single std_dev value for all samples gives the same result as a vector of equal values. | PLAN.md:40; spec/smear.yaml, jet_image_filter.yaml, wiener_deconvolve.yaml, fox_wolfram_u.yaml | P |
| D2.23 | f32 results agree with the f64 results within the f32 tolerance of the spec or of the fixture `scale` at the new points of D2.1 to D2.17. | spec/*.yaml validation "f64 and f32" | O |
| D2.24 | Route X is not available. The result of each D2 check is marked "O only". | Input limits | R |

## D3 Edges

| Id | Statement | Input | Check |
|---|---|---|---|
| D3.1 | fox_wolfram: empty momenta, empty out, out longer than 65535, a non-finite momentum, and all-zero momenta each return an error. out of length 1 gives [1]. | spec/fox_wolfram.yaml range_note | C: new test call per case |
| D3.2 | fox_wolfram: two opposite momenta give H = 1,0,1,0,1,... and momenta that sum to 0 give H_1 = 0 within rounding. | spec/fox_wolfram.yaml range_note | O |
| D3.3 | thrust accepts 24 particles and returns an error for 25 (MAX_THRUST_PARTICLES). thrust is in [1/2, 1], major and minor in [0, 1]. | spec/thrust.yaml | P at 200 random events |
| D3.4 | event_isotropy accepts ring_points = 1 and 65536 and returns an error for 0 and 65537. | spec/event_isotropy.yaml | C |
| D3.5 | event_isotropy returns 0 for an even event, and values near pi/2 for one particle on a very fine ring. A particle with px = py = 0 has no weight. | spec/event_isotropy.yaml range_note | O |
| D3.6 | event_isotropy returns an error when work is shorter than event_isotropy_work_len(n) and leaves no required content in work. | spec/event_isotropy.yaml | C |
| D3.7 | smear: a resolution below 2 steps still returns a value (a ripple is allowed); weight that leaves the grid is lost, so the sum of out is at most the sum of the density times the step, with equality when the density is far from the edge. | spec/smear.yaml range_note | P |
| D3.8 | smear_kernel returns an error for an even kernel length. smear with a scratch shorter than smear_scratch_len returns a length error. | spec/smear.yaml | C |
| D3.9 | langaus: width = 0, width < 0, sigma < 0, NaN or infinity in x, location, width or sigma each return `InvalidInput`. | spec/langaus.yaml range_note | C: 4 inputs by 4 values |
| D3.10 | langaus_pdf at x = largest finite f64, x = -largest finite, and a subnormal width return a value or `Overflow`, never NaN and never a panic. | PLAN.md:34; spec/langaus.yaml | C |
| D3.11 | langaus in f32: a width or x that is fine in f64 but outside f32 range gives `Overflow` or `InvalidInput`, not a silent infinity. | spec/langaus.yaml "Overflow is returned when an intermediate value or the result does not fit" | C |
| D3.12 | langaus regime change: results are continuous across the branch switches of the density algorithm (small x, large x, sigma = 0 against sigma tiny). Relative jump below the spec tolerance at 10 branch points found by scanning. | spec/langaus.yaml formula | P |
| D3.13 | compound_poisson: mean = 0 gives p_0 = 1 and all other entries 0. A negative or NaN mean, an empty single, a negative or NaN single entry each return an error. | spec/compound_poisson.yaml range_note | C |
| D3.14 | compound_poisson_panjer with mean above about 700 returns an error or `Overflow`, not a silent zero vector. | spec/compound_poisson.yaml range_note | C: mean = 800 |
| D3.15 | compound_poisson FFT: the padded grid has at most 2^30 points; a request above this limit returns `Overflow`. The wrapped part is at most exp(-8) of the probability above the padded length. | spec/compound_poisson.yaml range_note | C and O |
| D3.16 | density_at and distribution_at: a non-finite x, or a phi that returns NaN, return `InvalidInput` or an error value; t_max and max_panels limits end the run and still return an error value. | spec/characteristic_inversion.yaml range_note | C |
| D3.17 | Inversion error estimates assume power decay or faster as stated in src/inversion.rs. A hard panel limit still returns the estimate. No bound is claimed for an arbitrary slower tail. | src/inversion.rs module contract | P: tests/inversion.rs::a_hard_limit_still_gives_an_error_value |
| D3.18 | wiener_deconvolve: n = 0, mismatched lengths, odd power spectra (not even in DFT order) and scratch shorter than 6*n each return an error. n = 1, 2, 3, 4, 5 and 8 work. | spec/wiener_deconvolve.yaml range_note | C |
| D3.19 | wiener_deconvolve: radix-two and non-radix-two lengths agree with the direct DFT. | spec/wiener_deconvolve.yaml range_note | P |
| D3.20 | optimal_filter: a matrix that is not symmetric positive definite (zero, negative eigenvalue, NaN) returns an error; a work slice shorter than n*n + 2*n returns a length error; n = 1 returns a length error because one weight cannot satisfy two independent constraints. | spec/optimal_filter.yaml range_note | C |
| D3.21 | jet_image_filter: a shape of 0, an even kernel shape, a wrong image length and a short scratch each return an error. A 1 by 1 kernel of value 1 returns the image. | spec/jet_image_filter.yaml range_note | C |
| D3.22 | transverse_momentum: q <= 0, step <= 0, terms = 0, NaN and infinity each return an error. A very large q and a very small step return a value or an error, not a panic. | spec/transverse_momentum.yaml range_note | C |
| D3.23 | transverse_momentum: when the callback returns NaN or infinity the result is an error, not a number. | spec/transverse_momentum.yaml range_note | C |
| D3.24 | beam_tune: a constant signal (DC line) can return 0 as the spec says; an empty turns, a NaN sample and a work shorter than turns return an error; equal peaks select the lower frequency. | spec/beam_tune.yaml range_note | C and P |
| D3.25 | Each function that takes floats gives the same result class for 0, -0, a negative value, NaN, infinity, a subnormal and the largest finite value: a valid value, or one of the Error variants. No call panics. | PLAN.md:34 | P: a table run over every float argument of the 29 functions in f32 and f64 |
| D3.26 | Each `_u` function: a std_dev with NaN, infinity or a negative entry returns `InvalidInput` naming `std_dev`; a std_dev of wrong length (not 1 and not n) returns a length error. | PLAN.md:40 | C |
| D3.27 | A `_u` function with a std_dev whose variance does not fit the float type returns `Overflow`. | spec/fox_wolfram_u.yaml range_note | C: std_dev near the largest finite value |
| D3.28 | Each reachable Error variant has a public failing call. Error::Write is reserved: no public function takes a writer. Its documentation and binding status mapping state this limit. | src/error.rs; C header; Go errors | C: error_write_is_a_documented_reserved_variant |
| D3.29 | An error names the argument and the rule, and Display shows both. | PLAN.md:32 | C: `to_string()` of each variant contains the argument name |
| D3.30 | A function that returns an error leaves `out` unchanged where that costs nothing, and its doc comment says so. | PLAN.md:32-33 | P: fill out with a mark, make an input error, compare |
| D3.31 | The three scratch_len functions return `Error::Overflow` when the result does not fit. The infallible `event_isotropy_work_len` returns twice the particle count and saturates at `usize::MAX` for counts above `usize::MAX / 2`. | PLAN.md:34; src/event_shapes/mod.rs `event_isotropy_work_len` contract | C: tests/sverif.rs `scratch_lengths_overflow` and `event_isotropy_work_len_saturates` |
| D3.32 | f32 loss: where f64 is fine, an f32 call at the f32 limit (a value above 3.4e38, or a sum that overflows f32) returns `Overflow` or a correct f32 value, not a wrong finite value. | PLAN.md:6 | P: compare the f32 result with the f64 result rounded |

## D4 Properties

| Id | Statement | Input | Check |
|---|---|---|---|
| D4.1 | Event shapes do not change when all momenta turn by one rotation (thrust, sphericity, linear_tensor, fox_wolfram), and for event_isotropy a turn of the event turns the answer with the ring. | spec/thrust.yaml, tensors.yaml, event_isotropy.yaml validation | P at 20 events and 5 rotations |
| D4.2 | Event shapes do not change when the momenta are scaled by a positive number, and do not depend on the order of particles. | spec/fox_wolfram.yaml ("no unit") | P |
| D4.3 | Two opposite particles give thrust 1. An even spread is round (sphericity and linear tensor near equal eigenvalues). | spec/thrust.yaml, tensors.yaml validation | P |
| D4.4 | The eigenvalues of the sphericity tensor are not negative and sum to 1; the linear tensor eigenvalues sum to 1. | spec/tensors.yaml | P |
| D4.5 | Fox-Wolfram H_l are in [0, 1] and H_0 = 1. | spec/fox_wolfram.yaml | P |
| D4.6 | smear conserves the sum of the density times step for a density far from the grid edge. | spec/smear.yaml range_note | P |
| D4.7 | smear with resolution tending to 0 returns the density. smear of two successive resolutions a and b equals smear with sqrt(a^2 + b^2) within the tolerance. | spec/smear.yaml formula | P |
| D4.8 | smear_kernel with a delta kernel returns the density; smear_kernel is linear in the density. | spec/smear.yaml | P |
| D4.9 | Langaus cdf is monotone not decreasing in x, tends to 0 as x goes to -infinity and to 1 as x goes to +infinity; the pdf is not negative. | spec/langaus.yaml | P: scan 200 points |
| D4.10 | The derivative of langaus_cdf equals langaus_pdf (finite difference at 20 points). | spec/langaus.yaml validation | P |
| D4.11 | Langaus scales: pdf(x; location, width, sigma) = (1/s) pdf((x - a)/s; 0, width/s, sigma/s) for a shift a and a scale s > 0 where the law allows it (no shift of the location of a Landau law with unit width). | spec/langaus.yaml validation "distribution_derivative_is_density_and_scales" | P |
| D4.12 | langaus_mode is a maximum of the density, and the location is not the mode. | spec/langaus.yaml range_note | P |
| D4.13 | Closure of probability: compound_poisson output sums to 1 within the wrapped-part bound (exp(-8) times the tail) when the grid is long enough; the mean of the output equals mean times the mean of single. | spec/compound_poisson.yaml validation | P |
| D4.14 | The FFT method and the Panjer method agree within the spec tolerance for mean below 700. | spec/compound_poisson.yaml validation | P |
| D4.15 | Round trip: density_at of the characteristic function of a known law returns that density; the integral of density_at over a wide range is 1 and distribution_at is the integral of density_at. | spec/characteristic_inversion.yaml | P |
| D4.16 | distribution_at is monotone not decreasing for a valid phi and in [0, 1] within its error value. | spec/characteristic_inversion.yaml | P |
| D4.17 | Round trip: with an identity response and zero noise power, wiener_deconvolve returns the data. | spec/wiener_deconvolve.yaml validation "identity_response" | P at 5 sizes |
| D4.18 | wiener_deconvolve is linear in the data. | spec/wiener_deconvolve.yaml | P |
| D4.19 | optimal_filter: for the weights the variance is the minimum; any other weight vector with the same normalisation gives a variance not below it. A shifted pulse gives the shifted time. | spec/optimal_filter.yaml validation | P with 100 random weight vectors |
| D4.20 | optimal_filter amplitude weights give an amplitude of exactly the true amplitude for a noise-free pulse. | spec/optimal_filter.yaml | P |
| D4.21 | jet_image_filter is linear in the image; a delta image returns the (flipped) kernel as the definition says; the sum of the output equals the sum of the image times the sum of the kernel away from edges. | spec/jet_image_filter.yaml | P |
| D4.22 | beam_tune of scaled signals is the same tune. A sine of frequency f returns f within the grid refinement. | spec/beam_tune.yaml validation | P |
| D4.23 | transverse_momentum: for f(b) = exp(-b^2/2) the result is exp(-q^2/2) (Hankel transform pair) within the error estimate; the error estimate falls when terms grows and step falls. | spec/transverse_momentum.yaml | P |
| D4.24 | Determinism: the same call twice gives the same bits, and a result does not depend on the content of scratch or work before the call. | PLAN.md:6 ("bit-identical") | P: fill scratch with a pattern and compare bits |
| D4.25 | Every symmetry of D4.1 to D4.2 holds in f32 within the f32 tolerance. | PLAN.md:6 | P |

## D5 Bindings agree

Only surfaces present on the base are checked. A function that an open binding row will add is not a finding. On the base, the C header, wasm exports and Go pure expose the event-shape functions; the Go cgo source has no match for `thrust` (count 0 on the base). SVERIF-2 reports it as a finding only if no open Go cgo row covers it.

| Id | Statement | Input | Check |
|---|---|---|---|
| D5.1 | C (capi/include/ricemath_hep_spectral.h): exposes each of the 37 scope functions: langaus_pdf, langaus_cdf, langaus_pdf_u, langaus_cdf_u, langaus_mode, fox_wolfram, fox_wolfram_u, jet_image_filter, jet_image_filter_u, density_at, distribution_at, compound_poisson_scratch_len, compound_poisson, compound_poisson_panjer, compound_poisson_u, optimal_filter, apply_filter, apply_filter_u, smear_scratch_len, smear_kernel_scratch_len, smear, smear_kernel, smear_u, smear_kernel_u, transverse_momentum, beam_tune, beam_tune_u, wiener_deconvolve, wiener_deconvolve_u, thrust, thrust_u, sphericity, sphericity_u, linear_tensor, linear_tensor_u, event_isotropy_work_len, event_isotropy, each with the `ricemath_hep_spectral_` prefix and with f32 and f64 forms. | spec `functions`; header | C: `grep -o 'ricemath_hep_spectral_[a-z0-9_]*' capi/include/ricemath_hep_spectral.h` |
| D5.2 | C: the status codes are OK = 0, INVALID = 1, LENGTH = 2, OVERFLOW = 3, NULL = 4, INTERNAL = 5. INVALID, LENGTH and OVERFLOW map Error::InvalidInput, Length and Overflow; Error::Write maps to a code that is stated in the header (if it is not, a finding). | capi header line 9 | R and C: call with a bad argument per code |
| D5.3 | C: a null pointer for a required argument returns NULL and does not crash; a failing call leaves `out` unchanged where the Rust function does. | PLAN.md:32; capi header | C: capi smoke program |
| D5.4 | C: the callback functions (density_at, distribution_at, transverse_momentum) call the C callback with the same arguments as Rust, and a callback that fails stops the run with an error. | spec signatures | C |
| D5.5 | C: each function replays every row of tests/fixtures/values.tsv for its name within the route tolerance (the `scale` column). | tests/fixtures/values.tsv | C: capi replay |
| D5.6 | wasm (wasm/src/exports.rs, wasm/js/index.js, wasm/js/index.d.ts): exports the same 37 names as D5.1 (the first 37 export names of exports.rs match the C list) and an f32 form of each. | wasm exports | C: `grep -o 'extern "C" fn [a-z0-9_]*' wasm/src/exports.rs`; compare with D5.1 |
| D5.7 | wasm: the JS wrapper throws or returns an error object for each Error variant and each status code, and the type file declares each function. | wasm/js/index.d.ts | R and C: Node call with a bad argument |
| D5.8 | wasm: the module replays the fixtures under Node within the route tolerance. | AGENTS.md:38 | C: gate step |
| D5.9 | Go pure (go/*.go): exports one function for each of the 37 scope names in f64 and f32 (names with the `F32` suffix or generic), and the types Thrust, Sphericity, LinearTensor, Langaus, Inverted, InversionLimits, PulseEstimate, RingMetric. | go/*.go | C: `grep -hn '^func [A-Z]' go/*.go` |
| D5.10 | Go pure: errors.go has `ErrInvalidInput`, `ErrLength`, `ErrOverflow` and `ErrWrite` with the types `InvalidInputError`, `LengthError`, `OverflowError`, `WriteError`; `errors.Is` works for each. | go/errors.go | R and C |
| D5.11 | Go pure: replays every fixture row within the route tolerance and the f32 forms agree with the f64 forms within the f32 tolerance. | go/replay_test.go (name only; not read) | C: `go test ./...` |
| D5.12 | Go cgo (go/cgo/): exposes each of the 29 base functions of D5.1 (langaus, fox_wolfram, jet_image_filter, density_at, distribution_at, compound_poisson, optimal_filter, apply_filter, smear, transverse_momentum, beam_tune, wiener_deconvolve and their `_u` and scratch forms) in f64 and f32. The event-shape functions (thrust, sphericity, linear_tensor, event_isotropy and their `_u` and `_work_len` forms) are absent on the base: a finding unless an open row adds them. | go/cgo/hepspectralcgo.go function names | C: `grep -h -o '^func [A-Z][A-Za-z0-9_]*' go/cgo/hepspectralcgo.go` |
| D5.13 | Go cgo: each C status code maps to the same Go error as Go pure. | go/cgo/ | C |
| D5.14 | Python ctypes (python/pyrmathhepspectral/__init__.py): exposes smear, smear_u, smear_kernel, smear_kernel_u, the three scratch_len functions, langaus_pdf, langaus_cdf, langaus_pdf_u, langaus_cdf_u, langaus_mode, fox_wolfram, fox_wolfram_u, jet_image_filter, jet_image_filter_u, compound_poisson, compound_poisson_panjer, compound_poisson_u, wiener_deconvolve, wiener_deconvolve_u, optimal_filter, apply_filter, apply_filter_u, beam_tune, beam_tune_u, density_at, distribution_at, transverse_momentum, thrust, sphericity, linear_tensor, thrust_u, sphericity_u, linear_tensor_u, event_isotropy, event_isotropy_work_len. | python/pyrmathhepspectral/__init__.py | C: `grep -n '^def [a-z]' python/pyrmathhepspectral/__init__.py` |
| D5.15 | Python ctypes: `f(..., std_dev=...)` returns the value and the uncertainty as PLAN.md:39 says for the functions that take samples; each status code raises a Python error that names the argument. | PLAN.md:39 | C |
| D5.16 | Python ctypes: replays every fixture row within the route tolerance. The `.pyi` or `py.typed` type information matches the function list. | python/pyrmathhepspectral/py.typed | C |
| D5.17 | Python pyo3 is in the done bar by owner decision (plans 13 and 41). If no pyo3 surface exists on the base, it is not a finding; record the open row. | task text | R |
| D5.18 | The Rust API and each binding give the same bits for the same f64 input on the fixture rows (the library is bit-identical on every platform). | PLAN.md:6 | C: compare binary output per surface for 5 rows per function |
| D5.19 | The binding function lists agree with each other: any name in one surface and not in another is a finding unless an open row adds it. | D5.1 to D5.14 | C: script that diffs name sets |
| D5.20 | A binding does not hold its own copy of an algorithm that differs from the Rust crate (the surfaces call the C library or the crate), except Go pure by design (Go port, PLAN.md:27 and AGENTS.md:41). | AGENTS.md:41 | R: header of each source |
| D5.21 | PLAN.md row 8 says the C library, wasm and Python come "then"; the outdated sentence is at most a doc finding. | PLAN.md:63 | R |

## D6 Docs

| Id | Statement | Input | Check |
|---|---|---|---|
| D6.1 | Each public item (29 functions plus helpers, types, constants) has a doc comment. | AGENTS.md:31 | C: `RUSTDOCFLAGS='-D missing_docs' cargo doc --no-deps` |
| D6.2 | Each public function doc states the units of each argument (or "no unit"), the valid range, and the errors. | AGENTS.md:31; spec range_note | R of the doc comments |
| D6.3 | Each public function doc names its citation, or says there is none (smear, jet_image_filter and wiener_deconvolve have `citations: []`). | spec `citations` | R |
| D6.4 | Each public function doc states the f32 rule: formulas with published f64 coefficients (Landau law, Ogata nodes, any constant table) compute in f64 and round once; general algorithms and types use the caller's number type. | owner decision D45 (task text) | R: per function |
| D6.5 | transverse_momentum doc says "Work is in f64" as its spec does. | spec/transverse_momentum.yaml range_note | R |
| D6.6 | Each public function has one example that compiles and runs, and `cargo test --doc` passes. | AGENTS.md:31 | C: `cargo test --doc` |
| D6.7 | Each function that can fail says in its doc whether `out` is unchanged on error. | PLAN.md:32-33 | R |
| D6.8 | Each `_u` function doc states that the sample errors are independent and states whether the result is exact (linear) or first order (non linear). | PLAN.md:40-42 | R |
| D6.9 | Each function in the scope has an entry in docs/bibliography/functions.toml and a method section in docs/methods/. | AGENTS.md:31 | C: `python3 -I tools/bibliography.py` check mode, and grep per name |
| D6.10 | Each cited work has a `locator`. The specs say `locator: "missing"` and `read: none` for all citations: SVERIF-2 reports the count as a doc finding. | spec `citations` | C: `grep -c 'locator: "missing"' spec/*.yaml` |
| D6.11 | The measurement in PLAN.md "Conventions and measurements" (time of the Landau-Gauss density against numeric integration at the same error) is in docs/ (docs/benchmarks.md). It is not a pass condition. | PLAN.md:47 | R |
| D6.12 | README.md function list names each of the 37 functions and agrees with D1.1. | AGENTS.md:24 | C: grep per name |
| D6.13 | Documents are in short ASD-STE100 sentences and name no build machine, no development branch and no absolute path. | AGENTS.md:10, 37 | C: grep for absolute paths and branch names in docs/ and in code comments |
| D6.14 | docs/ for each language (go, c-api, ada, excel, matlab, perl) lists the same functions as D5.19 or says which are open. | docs/language-coverage.md | R |

## D7 Tests mean what they say

| Id | Statement | Input | Check |
|---|---|---|---|
| D7.1 | Each tolerance in a test is no wider than the spec allows. For the specs that state none, the test tolerance is reported as a finding with its value (the spec limit is missing). | spec/*.yaml; Input limits | R: collect each tolerance constant of tests/ with `grep -n 'tol\|eps\|1e-'` |
| D7.2 | Each fixture value in tests/fixtures/values.tsv and event_shapes.tsv comes from tools/oracle (mpmath, numpy or a sum of the definition) and not from the crate. The file header names the generator and the tool versions. | AGENTS.md:13-16; PLAN.md:49-52 | R of the header; C: `python3 -I tools/check_fixtures.py` |
| D7.3 | The oracle does not call the crate. | AGENTS.md:19 | C: `grep -rn 'ricemath\|hep_spectral' tools/oracle/` finds no import or call |
| D7.4 | tests/fixtures/ holds only the files of MANIFEST: event_shapes.tsv and values.tsv. | task text; tests/fixtures/MANIFEST | C: `ls` and the MANIFEST check |
| D7.5 | Each function of the scope has at least one fixture row; the fixture counts are beam_tune 8, characteristic_inversion 16, compound_poisson 6, fox_wolfram 6, jet_image_filter 2, langaus 21, optimal_filter 3, smear 6, transverse_momentum 8, wiener_deconvolve 2. Thrust, sphericity, linear_tensor and event_isotropy rows are in event_shapes.tsv. Any scope function with no row is a finding. | tests/fixtures/ | C: `cut -f1 tests/fixtures/values.tsv | sort | uniq -c` |
| D7.6 | Fixture rows cover error cases (the `error` column is not empty in at least one row of each function that can fail) and both f32 and f64 replay. | PLAN.md:51 | C |
| D7.7 | Each `test:` named in a spec `validation` field exists as a test function in the named file. | spec/*.yaml validation | C: `python3 -I tools/check_specs.py` and grep per test name |
| D7.8 | No test is `#[ignore]` without a reason string, and no test is `#[cfg]`-removed without a reason. | AGENTS.md:18 | C: `grep -rn '#\[ignore' tests/ src/ capi/ wasm/` |
| D7.9 | No test compares a crate result with a crate result as the only check (a self-reference). Each replay compares with an oracle value. | task text D7 | R: each test that has no fixture input |
| D7.10 | Each test of a property uses inputs that are not fixture rows, or states why not. | D7.9 | R |
| D7.11 | Tests of random inputs use a fixed seed. | PLAN.md:42 | R: grep for seed |
| D7.12 | Each test of the gate runs in under 1 minute, and each new test under 1 minute. | standing rule 4 | C: `cargo test -- --report-time` or the time of the gate step |
| D7.13 | The gate (`tools/gate.sh`) ends with `GATE GREEN` with run-local temp and cache folders and needs no network. | AGENTS.md:35 | C: `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` |
| D7.14 | The lint baseline (tools/lint/baseline.txt) counts each `#[expect]` and there is no `#[allow]` in the repository. | AGENTS.md:30 | C: `grep -rn '#\[allow' src/ tests/ capi/ wasm/` prints nothing |
| D7.15 | The binding replay tests (C, wasm, Go, Python) read the same fixture files as the Rust tests and do not hold a copy of fixture values. | AGENTS.md:15 | R: file names in the replay tests, by `grep -n 'values.tsv'` |
