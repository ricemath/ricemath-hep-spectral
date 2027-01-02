# ricemath-hep-spectral

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

Spectral recipes for particle physics, for `f32` and `f64`. The library turns the signals of a detector or a beam into the numbers that a physicist wants, with uncertainties. It uses no allocation and gives the same bits on every platform.

**What you can do with it:**

- Blur a curve on a grid with a Gaussian or your own kernel: `smear`, `smear_kernel`.
- Compute the shape of the energy that a charged particle loses in a thin layer, after the detector blurs it: `langaus_pdf`, `langaus_cdf`, `langaus_mode`.
- Compute the probabilities of the total energy when several particles pile up: `compound_poisson`, `compound_poisson_panjer`.
- Find a density or a distribution from a characteristic function: `density_at`, `distribution_at`.
- Undo the blur in a measured waveform: `wiener_deconvolve`.
- Read the height and the time of a pulse in noisy samples: `optimal_filter`, `apply_filter`.
- Describe the angular shape of an event and filter a jet image: `fox_wolfram`, `jet_image_filter`.
- Find the tune of a beam and compute a transverse-momentum integral: `beam_tune`, `transverse_momentum`.

See [the function guide](docs/pages/functions.md) for a plain-words page with the inputs, results and drawings of each function.

Each function `name` takes `f64`. Its `name_f32` form takes `f32` and rounds once. Its `name_u` form takes measured numbers. Its `name_ratio` form takes integers and exact ratios. A ratio result is exact when its listed formula uses only addition, subtraction, multiplication, division, and whole powers. An integer that `f64` cannot hold gives an error. For example, `smear_scratch_len(16, 0.1, 0.07)` returns `Ok(128)`; the `f32` inputs `0.1_f32` and `0.07_f32` also return `Ok(128)`. A ratio input `(1, 3)` to `langaus_pdf_ratio` is converted once to `f64`, so its output is the rounded density. The measured form returns the value and its uncertainty. See `docs/number-forms.tsv` for the list of forms.

See [the guide on numbers with an uncertainty](docs/guide/numbers-with-an-uncertainty.md) for the `_u` calls and `std_dev`.

## Install

```sh
cargo add ricemath-hep-spectral
```

See [the index of task guides](docs/guide/index.md) for step-by-step pages on the most common tasks.

### Without the standard library

The crate builds without the standard library, for example on a small chip. Put this line in the `[dependencies]` part of your `Cargo.toml`:

```toml
ricemath-hep-spectral = { version = "0.1.0", default-features = false }
```

The feature `std` is on by default. It enables no code yet, so the crate builds the same way with or without it.

The crate has no other feature that you can select.

## Quick start

```rust
use ricemath_hep_spectral::fox_wolfram;

fn main() {
    let mut h = [0.0; 3];
    fox_wolfram(&[[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]], &mut h).unwrap();
    println!("{h:?}");
}
```

It prints:

```text
[1.0, 0.0, 1.0]
```

## Functions

See [the function guide](docs/pages/functions.md) for the inputs, results and drawings of each function. In short:

- `langaus_pdf`, `langaus_cdf`: Landau with Gaussian resolution.
- `langaus_pdf_u`, `langaus_cdf_u`: first-order independent parameter uncertainties.
- `Langaus`, `langaus_mode`, `langaus_mode_u`: parameters, most probable value, and its first-order uncertainty.
- `fox_wolfram`, `fox_wolfram_u`
- `thrust`, `thrust_u`, `sphericity`, `sphericity_u`, `linear_tensor`, `linear_tensor_u`: event shapes.
- `event_isotropy`, `event_isotropy_work_len`: distance of the transverse momenta to an even ring.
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

The [bibliography](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/bibliography.md) names the source of each function.

## Limits

The plan builds the recipes on convolution, FFTLog, NUFFT and SHT libraries. Here each recipe has a private implementation or a direct method: Fox-Wolfram moments are the direct sum over pairs, the transverse-momentum integral uses Ogata's rule, and the convolutions use a private FFT. Each library has its own private FFT: no library of this family depends on another. No adapter for awkward arrays: a batch is a list with offsets, which such arrays can give. No fit program.

## C library

The `capi/` workspace member provides static and shared C libraries for both float
precisions. See [the C API](docs/c-api.md) for buffers, errors, and a full example.

A pure Go port of every function is in `go/` (package `hepspectral`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

A native Ada 2022 port of every function is in `ada/` (Alire crate `ricemath_hep_spectral`, generic over the float type); see [docs/ada.md](docs/ada.md).

- MATLAB and Octave functions over the C library, with an Octave package: [docs/matlab.md](docs/matlab.md).

## JavaScript and TypeScript

`wasm/` builds the crate for `wasm32-unknown-unknown`; `wasm/js/README.md` is the user page.

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

## Python

`python/` provides the typed `pyrmathhepspectral` package over the C library.
The wheel contains its native library. See [the Python guide](python/README.md).
It has no Python dependencies.

## Perl

The Perl dist `perl/` binds the C library with FFI::Platypus. Install it with `cpanm Math::RiceMath::HepSpectral`. If CPAN does not have this version, build it from the source as shown in [docs/perl.md](docs/perl.md).

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

## Release notes

See [CHANGELOG.md](CHANGELOG.md). Version 0.1.0 is the first version. It has the functions above in Rust, with bindings for C, Go, Python, JavaScript, R, Perl, Java, Ada, Fortran, COBOL, MATLAB and Octave, C# and Excel. Event shapes, `event_isotropy` and prebuilt C library archives were added after the first notes.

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

## Technical notes

### Specs and validation report

`spec/<name>.yaml` holds the formula, the range, the citations and the checks of each public function; `python3 -I tools/check_specs.py` checks them. `docs/validation-report.json` lists the largest error in units of `eps * scale` of each fixture function in `f64` and `f32`; the gate makes it again with `cargo run --example validation_report` and compares it with `cmp`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
