# Benchmarks

This page gives the speed of the library before and after one change.

## The change

The fast Fourier transform used by `smear`, `smear_kernel`, `smear_u`, `smear_kernel_u`,
`compound_poisson` and `compound_poisson_u` computed sine and cosine for each butterfly. Now it
computes up to 64 twiddle factors of a stage once, on the stack, and uses them for every block of
that stage. The arithmetic of each butterfly is the same, so the output bits are the same.

## Method

- Build: release (`cargo test --release`).
- Input: a density of 1,000 samples, `step` 1, `resolution` 1. The padded grid has 1,024 points.
- One run is one call of `smear`. Each side is run 2,000 times in a row. Five such series are
  timed and the best total is kept.
- The old code is a copy of the earlier transform, kept in the test file. Both sides give the same
  output bits, which the test checks first.
- Run it by hand:
  `cargo test --release --test fft_twiddles -- --ignored --nocapture`

## Results

| Size (padded points) | Before (old code) | After (new code) | Ratio |
|---|---|---|---|
| 1,024 | 475.7 ms for 2,000 runs | 194.8 ms for 2,000 runs | 2.44 |

The old code allocates its own buffers for each run. The new code uses the caller's scratch buffer.
The timing shows the work of the transform and the allocation together.

## Batch calls and SIMD

A loop over a table in a slow language costs more than the formula. So the library has batch calls
for the functions that a user calls for each row of a table.

### The choice

- `langaus_pdf_batch` and `langaus_cdf_batch` (`src/batch.rs`). Each takes one slice of `x` values,
  one `Langaus` parameter set and a result slice of the caller. An invalid element gets NaN. The
  call returns the first such index with the error of the plain function.
- Each element has the bits of the plain function. The batch call calls the plain function, so
  there is no fused multiply-add and no reordered sum.
- The other public functions take a whole array, a closure or a grid (`smear`, `compound_poisson`,
  `optimal_filter`, `apply_filter`, `wiener_deconvolve`, `beam_tune`, `fox_wolfram`, `event_shapes`,
  `jet_image_filter`, `density_at`, `transverse_momentum`). They are whole-array algorithms, not
  row functions, so they have no batch call.
- The C library exports both batch calls. Python calls these exports once per table and
  accepts sequences and buffers of doubles. Java also calls the C exports once per table.
  Other language wrappers use their plain calls
  for each row; their batch exclusions are in `docs/language-coverage.md`.

### SIMD decision

| Function | SIMD candidate | Reason |
|---|---|---|
| `langaus_pdf_batch` | No | Its main work is a contour quadrature that calls `exp`, `log`, `sin` and `cos` of `libm`. |
| `langaus_cdf_batch` | No | The same quadrature as the density. |

The whole-array functions: the butterfly of the Fourier transform used by `smear` and
`compound_poisson` is a fixed sequence of add, subtract and multiply, so it is a SIMD candidate.
Its twiddle factors come from `sin` and `cos`, which are not. This task writes no SIMD kernel and
measured no speed of a batch call. The only measured speed on this page is the table above.

### Checks

`cargo test --offline --test batch` checks each batch against the plain function with
`to_bits`. It covers lengths 0, 1, 63, 64, 65 and 200, invalid rows, invalid parameters,
and output length errors.
`cargo test --offline --test language_functions` includes the test
`each_chosen_function_has_a_simd_decision_and_reason`. It checks that this page gives
a decision and reason for both batch calls.

`cargo test --offline -p ricemath-hep-spectral-capi --test batch` checks the C exports.
Python checks buffers and scalar bits in `test_batch_bits_and_buffers`, and invalid
inputs in `test_batch_invalid_inputs`, in `python/tests/test_package.py`.
The project gate must exit with `GATE GREEN` as its last line.
