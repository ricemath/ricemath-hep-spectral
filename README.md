# ricemath-hep-spectral

Spectral recipes for particle physics for f32 and f64: resolution smearing, Landau with Gauss, pileup energy, inversion of characteristic functions, waveform deconvolution, optimal filters, event shapes, jet images and beam tune, with uncertainties. no_std, no allocation, bit-identical on every platform through libm.

## Status

Started. Nothing is published. `PLAN.md` lists the functions that follow.

## Example

```rust
use ricemath_hep_spectral::fox_wolfram;
let mut h = [0.0; 3];
fox_wolfram(&[[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]], &mut h).unwrap();
assert_eq!(h, [1.0, 0.0, 1.0]);
```

## Functions

- `langaus_pdf`, `langaus_cdf`: Landau with Gaussian resolution.
- `langaus_pdf_u`, `langaus_cdf_u`: first-order independent parameter uncertainties.
- `Langaus`, `langaus_mode`: parameters and most probable value.
- `fox_wolfram`, `fox_wolfram_u`
- `jet_image_filter`, `jet_image_filter_u`
- `smear`, `smear_kernel`: smear a density on a grid.
- `smear_u`, `smear_kernel_u`: smear with independent sample uncertainties.
- `smear_scratch_len`, `smear_kernel_scratch_len`: get the required buffer lengths.
- `compound_poisson`, `compound_poisson_panjer`: the law of a Poisson number of deposits (FFT with a tilt; recursion of Panjer).
- `compound_poisson_u`: first-order uncertainties from the mean and the probabilities.
- `compound_poisson_scratch_len`: get the required buffer length.
- `density_at`, `distribution_at`: density and distribution from a characteristic function (Gil-Pelaez), with an error value (`Inverted`, `InversionLimits`).

- `wiener_deconvolve`, `wiener_deconvolve_u`: circular waveform deconvolution and exact independent sample uncertainties. Scratch needs six entries per sample.
- `optimal_filter`: minimum variance pulse amplitude and time weights from a full covariance.
- `apply_filter`, `apply_filter_u`: apply fixed pulse weights, with independent sample uncertainties (`PulseEstimate`).

- `transverse_momentum`: Ogata Bessel integral with an error estimate (`Inverted`).
- `beam_tune`, `beam_tune_u`: Hann-windowed tune and first-order independent sample uncertainty.

## Limits

The plan builds the recipes on convolution, FFTLog, NUFFT and SHT libraries. Here each recipe has a private implementation or a direct method: Fox-Wolfram moments are the direct sum over pairs, the transverse-momentum integral uses Ogata's rule, and the convolutions use a private FFT. Each library has its own private FFT: no library of this family depends on another. Event isotropy is not in 0.1: it needs a solver for optimal transport. No adapter for awkward arrays: a batch is a list with offsets, which such arrays can give. No fit program.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

The Landau location is the standard location, not the mode. Use `langaus_mode`
for the mode after Gaussian resolution. The uncertainty treats `x` as exact.
Each field of `std_dev` is the independent standard uncertainty of that parameter.
The functions use first derivatives. Zero errors give zero uncertainty.
The `_u` value has the same bits as the plain value.

Tune fixture errors in f64 are at most 2.31e-8 for 256 turns and 2.02e-11
for 1024 turns. These measure the eight generated single-line cases.
The tune uses a direct search with quadratic cost and a caller buffer.
The uncertainty is local to an isolated interior peak. It assumes independent
sample errors and does not cover a change of the largest line.
The transverse integral uses positive q. Reduce the step and increase the
term count to check convergence. Its error estimate is not a general bound.

## C library

The `capi/` workspace member provides static and shared C libraries for both float
precisions. See [the C API](docs/c-api.md) for buffers, errors, and a full example.

## JavaScript and TypeScript

`wasm/` builds the crate for `wasm32-unknown-unknown`; `wasm/js/README.md` is the user page.

## Python

`python/` provides the typed `pyrmathhepspectral` package over the C library.
The wheel contains its native library. See [the Python guide](python/README.md).
It has no Python dependencies and is not published.
