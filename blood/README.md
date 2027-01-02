# ricemath-hep-spectral for Blood

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

This library turns the measured signals of a particle-physics experiment into the numbers that a physicist wants.
It smears curves like a real detector, models pileup, and reads pulses and beam frequencies from noisy samples.
Most functions can also return the standard uncertainty of each result.

**Blood itself is pre-alpha, changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

The package is written in Blood. It calls no C library and no Rust library.
This page is for the Blood package `ricemath_hep_spectral` in the folder [blood/hep_spectral](https://github.com/ricemath/ricemath-hep-spectral/tree/main/blood/hep_spectral).
Some functions of the other languages are not in this package yet: see the line `Not in this language:` in the part Functions.

## Install

Blood has no package registry. Add the package with `blood pkg add`. Give the Git address, a tag or a full commit, and the folder of the package with `--path`:

```sh
blood pkg add github:ricemath/ricemath-hep-spectral@FULL_COMMIT --path blood/hep_spectral
```

Use the 40-digit commit of the version that you want in place of `FULL_COMMIT`. For more on packages, run `blood guide packages`.
The package has no dependency and needs no host access (`caps: []`).

## Example

The program below is the file `blood/example/example.blood` of the source folder. The gate builds it, runs it and compares its output with this page.

```blood
namespace example

// Write a value that is not negative with four decimals.
priv fn four(x: f64) -> str {
    let n: u64 = (x * 10000.0 + 0.5).to_u64()
    let frac = n % 10000
    let pad = if frac < 10 { "000" } else if frac < 100 { "00" } else if frac < 1000 { "0" } else { "" }
    "${n / 10000}.${pad}${frac}"
}

// Pileup: on average 2 particles, each deposits 1 or 2 units with equal chance.
priv fn pileup() -> str {
    let single: [f64; 3] = [0.0, 0.5, 0.5]
    let out: [f64; 6] = [0.0; 6]
    let scratch: [f64; 64] = [0.0; 64]
    let need = ricemath_hep_spectral.compound_poisson_scratch_len(6, 3) catch {
        e => return describe(e),
    }
    ricemath_hep_spectral.compound_poisson(2.0, single, mut out, mut scratch[0..need]) catch {
        e => return describe(e),
    }
    let line = four(out[0])
    for i in 1..6 {
        line = "${line} ${four(out[i])}"
    }
    line
}

// The text of an error, as the library writes it.
priv fn describe(e: ricemath_hep_spectral.Error) -> str {
    match e {
        .InvalidInput { name, reason } => "${name}: ${reason}",
        .Length { name, expected, found } => "${name}: length ${found}, expected ${expected}",
        .Overflow { function } => "${function}: the value does not fit",
        .Write => "the writer reported an error",
    }
}

// A rejected input: the step of the grid is negative.
priv fn rejected() -> str {
    let density: [f64; 3] = [1.0, 2.0, 3.0]
    let out: [f64; 3] = [0.0; 3]
    let scratch: [f64; 64] = [0.0; 64]
    ricemath_hep_spectral.smear(density, -1.0, 0.1, mut out, mut scratch) catch {
        e => return describe(e),
    }
    "no error"
}

pub fn main() -> u8 {
    provide { std.sys.Host } {
        std.sys.Stdio.write_out("${pileup()}\n${rejected()}\n") catch {
            std.sys.IoError { .. } => return 1,
        }
    }
    0
}
```

Output:

```text
0.1353 0.1353 0.2030 0.1579 0.1410 0.0914
step: must be finite and positive
```

The first line is the chance of 0 to 5 units of pileup. The second line is the text of a rejected input.

## Errors

A function that can reject its input has `fails { Error }` in its signature. The error is a value of the enum `Error`. Handle it with `catch`. The process goes on.
The enum has four cases:

- `InvalidInput { name, reason }`: the argument `name` breaks a rule. The text reads `name: reason`, for example `step: must be finite and positive`.
- `Length { name, expected, found }`: a slice has the wrong length. The text reads `name: length found, expected expected`.
- `Overflow { function }`: the result does not fit. The text reads `function: the value does not fit`.
- `Write`: the writer reported an error.

When a function fails, its output buffers are not changed.

## Functions

Each function has a `f64` form. Where the library has an `f32` form, the name ends in `_f32` and the numbers are `f32`. A function with `_u` at the end also takes the standard uncertainty of each input and gives the standard uncertainty of each result.
Blood functions do not allocate: you give the buffers `out` and `scratch` (and `work`), and the `_scratch_len` functions tell you their length. `mut` marks a buffer that the function writes.
For the meaning of each function in more detail, see the [function reference](https://ricemath.com).

Types: `Error` (above), `LinearTensor` (the fields `c`, `d` and `eigenvalues`) and `RingMetric` (the case `Arc`).

Not in this language: `apply_filter_u`, `apply_filter_u_f32`, `beam_tune_u`, `beam_tune_u_f32`, `density_at`, `density_at_f32`, `distribution_at`, `distribution_at_f32`, `fox_wolfram`, `fox_wolfram_f32`, `fox_wolfram_u`, `fox_wolfram_u_f32`, `langaus_cdf`, `langaus_cdf_f32`, `langaus_cdf_u`, `langaus_cdf_u_f32`, `langaus_mode`, `langaus_mode_f32`, `langaus_mode_u`, `langaus_mode_u_f32`, `langaus_pdf`, `langaus_pdf_f32`, `langaus_pdf_u`, `langaus_pdf_u_f32`, `sphericity_f32`, `sphericity_u_f32`, `thrust`, `thrust_f32`, `thrust_u`, `thrust_u_f32`, `transverse_momentum`, `transverse_momentum_f32` (they need `hypot` or `hypotf`, and Blood 0.0.25 has no native square-root kernel for it); `sphericity`, `sphericity_u` (they need `sqrt` or `sqrtf`, which has no native kernel); `langaus_pdf_batch`, `langaus_cdf_batch` (they need `langaus_pdf` and `langaus_cdf`); the number forms with the endings `_ratio`, `_i64`, `_u` and `_propagate` (they need the shared number types as a Blood package).

### smear_scratch_len

```blood
pub fn smear_scratch_len(n: u64, step: f64, resolution: f64) -> u64 fails { Error }
```

**In plain words:** Tells you how long the work buffer of `smear` and `smear_u` must be. Call it before you make the buffer.

**Inputs:** `n` (count of samples), `step` (grid spacing, finite and above 0), `resolution` (Gauss width in the unit of the grid, finite and not negative).

**Result:** A count of entries: four times the padded grid length. The padded length is a power of two with room for the samples and 8 sigma on each side.

**It fails when:** `step` is not finite and positive, or `resolution` is negative or not finite (`InvalidInput`); the padded grid has more than 2^30 points (`Overflow`).


### smear_kernel_scratch_len

```blood
pub fn smear_kernel_scratch_len(n: u64, kernel_len: u64) -> u64 fails { Error }
```

**In plain words:** Tells you how long the work buffer of `smear_kernel` and `smear_kernel_u` must be.

**Inputs:** `n` (count of samples), `kernel_len` (count of kernel entries).

**Result:** A count of entries: four times the padded grid length, where the padded length is a power of two with at least `n + kernel_len` points.

**It fails when:** the padded grid has more than 2^30 points (`Overflow`).


### smear

```blood
pub fn smear(density: [f64], step: f64, resolution: f64, mut out: [f64], mut scratch: [f64]) -> () fails { Error }
```

**In plain words:** Blurs a curve that sits on a regular grid with a Gaussian. Use it to see what a detector with limited resolution would measure.

**Inputs:** `density` (samples on a grid, not empty, all finite), `step` (grid spacing, finite and above 0), `resolution` (Gauss width in the unit of the grid, finite and not negative), `out` (at least as long as `density`), `scratch` (at least the length from smear_scratch_len).

**Result:** `out[..density.len()]` holds the blurred samples. Weight that leaves the grid is lost.

**It fails when:** `density`, `step` or `resolution` is not valid (`InvalidInput`); `density` is empty or `out` or `scratch` is too short (`Length`); the padded grid has more than 2^30 points (`Overflow`). `out` is then unchanged.


### smear_kernel

```blood
pub fn smear_kernel(density: [f64], kernel: [f64], mut out: [f64], mut scratch: [f64]) -> () fails { Error }
```

**In plain words:** Blurs a curve on a regular grid with a kernel that you give. Use it when the detector response is not a Gaussian.

**Inputs:** `density` (samples, not empty, finite), `kernel` (odd length, finite, not empty; the middle entry is the weight at distance 0), `out` (at least as long as `density`), `scratch` (at least smear_kernel_scratch_len).

**Result:** `out[i]` is the sum over `j` of `kernel[c + i - j] * density[j]`, with `c` the middle index of the kernel.

**It fails when:** `density` or `kernel` is not finite, or `kernel` has an even length (`InvalidInput`); `density` or `kernel` is empty, or `out` or `scratch` is too short (`Length`); the padded grid has more than 2^30 points (`Overflow`). `out` is then unchanged.


### smear_u

```blood
pub fn smear_u(density: [f64], std_dev: [f64], step: f64, resolution: f64, mut out: [f64], mut out_std_dev: [f64], mut scratch: [f64]) -> () fails { Error }
```

**In plain words:** Blurs a curve like `smear` and also tells how uncertain each blurred sample is. Use it when the input samples have errors.

**Inputs:** the inputs of smear, plus `std_dev` (one finite, non-negative standard uncertainty for each sample, or one value for all) and `out_std_dev` (at least as long as `density`). The order is `density`, `std_dev`, `step`, `resolution`, `out`, `out_std_dev`, `scratch`.

**Result:** `out` has the same bits as the result of smear. `out_std_dev[k]` is the standard uncertainty of `out[k]`.

**It fails when:** as smear, and when `std_dev` has a wrong length or a negative or non-finite value, or `out_std_dev` is too short (`Length` or `InvalidInput`). `out` and `out_std_dev` are then unchanged.


### smear_kernel_u

```blood
pub fn smear_kernel_u(density: [f64], std_dev: [f64], kernel: [f64], mut out: [f64], mut out_std_dev: [f64], mut scratch: [f64]) -> () fails { Error }
```

**In plain words:** Blurs a curve with your own kernel like `smear_kernel` and tells how uncertain each blurred sample is.

**Inputs:** the inputs of smear_kernel, plus `std_dev` (one finite, non-negative value for each sample, or one for all) and `out_std_dev` (at least as long as `density`). The order is `density`, `std_dev`, `kernel`, `out`, `out_std_dev`, `scratch`.

**Result:** `out` is the same as from smear_kernel. `out_std_dev` holds the standard uncertainty of each output. The kernel itself is exact.

**It fails when:** as smear_kernel and smear_u.


### compound_poisson_scratch_len

```blood
pub fn compound_poisson_scratch_len(n: u64, single_len: u64) -> u64 fails { Error }
```

**In plain words:** Tells you how long the work buffer of `compound_poisson` and `compound_poisson_u` must be.

**Inputs:** `n` (count of output probabilities, at least 1), `single_len` (count of single-deposit probabilities, at least 1).

**Result:** A count of entries: two times the padded length. The padded length is a power of two of at least four times the longer of `n` and `single_len`.

**It fails when:** `n` or `single_len` is 0 (`Length`); the padded grid has more than 2^30 points (`Overflow`).


### compound_poisson

```blood
pub fn compound_poisson(mean: f64, single: [f64], mut out: [f64], mut scratch: [f64]) -> () fails { Error }
```

**In plain words:** Gives the probability of each total energy when a random Poisson number of particles each deposit energy. Use it to model pileup.

**Inputs:** `mean` (mean number of deposits, finite and not negative), `single` (probabilities of one deposit on the grid 0, 1, 2, ..., not empty, finite, not negative; they need not sum to 1), `out` (not empty), `scratch` (at least compound_poisson_scratch_len).

**Result:** `out[k]` is the probability that the total is `k`. Probability above `out.len()` is not returned.

**It fails when:** `mean` or `single` is invalid (`InvalidInput`); `out` or `single` is empty, or `scratch` is too short (`Length`); the padded grid is too large (`Overflow`).


### compound_poisson_panjer

```blood
pub fn compound_poisson_panjer(mean: f64, single: [f64], mut out: [f64]) -> () fails { Error }
```

**In plain words:** Gives the same pileup probabilities as `compound_poisson`, with a simple recursion and no work buffer.

**Inputs:** `mean` (finite, not negative), `single` (not empty, finite, not negative), `out` (not empty).

**Result:** `out[k]` is the probability that the total is `k`.

**It fails when:** `mean` or `single` is invalid (`InvalidInput`); `out` or `single` is empty (`Length`).


### compound_poisson_u

```blood
pub fn compound_poisson_u(mean: f64, single: [f64], std_mean: f64, std_single: [f64], mut out: [f64], mut out_std_dev: [f64], mut scratch: [f64]) -> () fails { Error }
```

**In plain words:** Gives the pileup probabilities and an uncertainty for each. Use it when the mean or the single-deposit probabilities have errors.

**Inputs:** the inputs of compound_poisson, plus `std_mean` (standard uncertainty of `mean`), `std_single` (one value for each probability, or one for all) and `out_std_dev` (at least as long as `out`). The order is `mean`, `single`, `std_mean`, `std_single`, `out`, `out_std_dev`, `scratch`.

**Result:** `out` is the same as from compound_poisson. `out_std_dev[k]` is the standard uncertainty of `out[k]`.

**It fails when:** as compound_poisson; a standard uncertainty is negative or not finite, or `std_single` has a wrong length (`InvalidInput` or `Length`); `out_std_dev` is too short (`Length`).


### wiener_deconvolve

```blood
pub fn wiener_deconvolve(data: [f64], response: [f64], noise_power: [f64], signal_power: [f64], mut out: [f64], mut scratch: [f64]) -> () fails { Error }
```

**In plain words:** Removes a known detector response from a measured waveform and keeps the noise from growing. Use it to recover the signal before the detector blurred it.

**Inputs:** `data` (measured samples, not empty, finite), `response` (the impulse response of the detector, same length, finite), `noise_power` (power of the noise at each frequency, same length, not negative), `signal_power` (power of the signal at each frequency, same length, above 0), `out` (at least `n` entries), `scratch` (at least `6 * n` entries). The powers are in DFT order.

**Result:** `out[..n]` holds the real part of the filtered waveform.

**It fails when:** a value is not finite, `noise_power` is negative, `signal_power` is not positive, or `response` makes a gain denominator zero (`InvalidInput`); `data` is empty, input lengths differ or a buffer is short (`Length`); arithmetic overflows (`Overflow`). `out` is unchanged on error.


### wiener_deconvolve_u

```blood
pub fn wiener_deconvolve_u(data: [f64], response: [f64], noise_power: [f64], signal_power: [f64], std_dev: [f64], mut out: [f64], mut out_std_dev: [f64], mut scratch: [f64]) -> () fails { Error }
```

**In plain words:** Removes a known detector response like `wiener_deconvolve` and also tells how uncertain each output sample is.

**Inputs:** the inputs of wiener_deconvolve, plus `std_dev` (one finite, non-negative value, or one for each sample) and `out_std_dev` (at least `n` entries). The order is `data`, `response`, `noise_power`, `signal_power`, `std_dev`, `out`, `out_std_dev`, `scratch`.

**Result:** `out` has the same bits as from wiener_deconvolve. `out_std_dev` holds the standard uncertainty of each sample.

**It fails when:** as wiener_deconvolve; `std_dev` is invalid or `out_std_dev` is too short. Input errors leave both outputs unchanged.


### optimal_filter

```blood
pub fn optimal_filter(pulse: [f64], slope: [f64], covariance: [f64], mut amplitude_weights: [f64], mut time_weights: [f64], mut work: [f64]) -> (f64, f64) fails { Error }
```

**In plain words:** Builds the best weights to read the height and the arrival time of a pulse in noisy samples. Call it once for each detector channel.

**Inputs:** `pulse` (template of the pulse shape, at least 2 samples, finite), `slope` (template of its derivative, same length, finite), `covariance` (`n * n` entries in row order: a symmetric positive definite matrix), `amplitude_weights` and `time_weights` (`n` entries each, output), `work` (at least `n * n + 2 * n` entries).

**Result:** A pair of variances `(a.C.a, b.C.b)`: the variance of the amplitude estimate and the variance of the amplitude-times-time estimate. The two weight lists hold the filter.

**It fails when:** a template or the covariance is not finite, the covariance is not symmetric positive definite, or the templates are dependent (`InvalidInput`); `pulse` has fewer than 2 samples, lengths differ or a buffer is short (`Length`); arithmetic overflows (`Overflow`). The weights are unchanged on error.


### apply_filter

```blood
pub fn apply_filter(samples: [f64], amplitude_weights: [f64], time_weights: [f64]) -> (f64, f64) fails { Error }
```

**In plain words:** Reads the height and the arrival time of a pulse from measured samples, with weights that you already have.

**Inputs:** `samples` (measured values, not empty, finite), `amplitude_weights` and `time_weights` (same length as `samples`, finite).

**Result:** A pair `(a.samples, b.samples)`. With weights from optimal_filter these are the amplitude and the amplitude times the time shift.

**It fails when:** an argument is not finite (`InvalidInput` with its name); `samples` is empty or a weight list has another length (`Length`); arithmetic overflows (`Overflow`).


### jet_image_filter

```blood
pub fn jet_image_filter(image: [f64], rows: u64, cols: u64, kernel: [f64], a: u64, b: u64, mut out: [f64], mut scratch: [f64]) -> () fails { Error }
```

**In plain words:** Filters a small picture of a jet, a grid of energy pixels, with a kernel that you give. Use it to blur, sharpen or find edges.

**Inputs:** `image` (the pixels, stored by rows: `image[i * n_phi + j]`), `shape` (`[n_eta, n_phi]`, no size 0), `kernel` (finite), `kernel_shape` (odd sizes, no size 0), `out` (at least `n_eta * n_phi`), `scratch` (at least `n_phi` entries).

**Result:** `out` holds the filtered image: `out[i, j]` is the sum over `p, q` of `kernel[p, q] * image[i - (p - a/2), j - (q - b/2)]`, with `[a, b] = kernel_shape`.

**It fails when:** a size is 0, a kernel size is even or 0, or `image` or `kernel` is not finite (`InvalidInput`); `image` or `kernel` has a length that does not match its shape, or `out` or `scratch` is too short (`Length`); a result is not finite (`Overflow`). `out` is unchanged, except for `Overflow`.


### jet_image_filter_u

```blood
pub fn jet_image_filter_u(image: [f64], std_dev: [f64], rows: u64, cols: u64, kernel: [f64], a: u64, b: u64, mut out: [f64], mut out_std_dev: [f64], mut scratch: [f64]) -> () fails { Error }
```

**In plain words:** Filters a jet image like `jet_image_filter` and gives the uncertainty of each output pixel.

**Inputs:** `image`, then `std_dev` (one standard uncertainty for each pixel, in the order of `image`, or one for all pixels), then `shape`, `kernel`, `kernel_shape`, `out`, `out_std_dev` (at least as long as `out`) and `scratch`.

**Result:** `out` has the same bits as from jet_image_filter. `out_std_dev[i, j]` is the square root of the sum of `(kernel[p, q] * std_dev)^2` over the pixels that the filter reads.

**It fails when:** as jet_image_filter, or when `std_dev` has a wrong length or a negative or non-finite value, or `out_std_dev` is too short. `out` and `out_std_dev` are unchanged, except for `Overflow`.


### linear_tensor

```blood
pub fn linear_tensor(momenta: [f64]) -> LinearTensor fails { Error }
```

**In plain words:** The C and D parameters of the linear momentum tensor.

**Inputs:** `momenta`.

**Result:** A `LinearTensor` with `c`, `d` and the three `eigenvalues` (their sum is 1).

**It fails when:** the input rules above break.


### linear_tensor_u

```blood
pub fn linear_tensor_u(momenta: [f64], std_dev: [f64]) -> (LinearTensor, [f64; 2]) fails { Error }
```

**In plain words:** C and D with their standard uncertainties.

**Inputs:** `momenta`, `std_dev`.

**Result:** `(LinearTensor, [uncertainty of C, uncertainty of D])`.

**It fails when:** as `linear_tensor`; `std_dev` is wrong as in `thrust_u`.


### event_isotropy_work_len

```blood
pub fn event_isotropy_work_len(particles: u64) -> u64
```

**In plain words:** The length of the `work` slice for `event_isotropy`.

**Inputs:** `particles`, the number of momenta.

**Result:** `2 * particles`.

**It fails when:** never.


### event_isotropy

```blood
pub fn event_isotropy(momenta: [f64], ring_points: u64, metric: RingMetric, mut work: [f64]) -> f64 fails { Error }
```

**In plain words:** Tells how evenly the transverse momentum of an event spreads around the beam. 0 is even.

**Inputs:** `momenta`; `ring_points` (1 to 65536); `metric` (`RingMetric::default()`, the arc length, is the plain choice); `work` (at least `event_isotropy_work_len(momenta.len())` items).

**Result:** The Wasserstein-1 distance in radians between the event (weights `pT / sum pT` at the angles of the particles) and a ring of `ring_points` equal weights at the angles `2 pi k / ring_points`.

**It fails when:** the input rules above break, all transverse momenta are 0, `ring_points` is out of range, or `work` is too short (`Length`).


### beam_tune

```blood
pub fn beam_tune(turns: [f64], mut work: [f64]) -> f64 fails { Error }
```

**In plain words:** Finds how many oscillations per turn a beam makes, from its position on many turns. Use it to measure the tune of a ring.

**Inputs:** `turns` (position readings, one for each turn; at least 4, finite, not all zero), `work` (at least `turns.len()` entries).

**Result:** The tune, in oscillations per turn, from 0 to 0.5.

**It fails when:** `turns` has fewer than four samples, a sample is not finite, all samples are zero, the windowed signal is zero or the length is above `u32` (`InvalidInput` naming `turns`); `work` is too short (name `work`).


## Source

The source is in the folder [blood/](https://github.com/ricemath/ricemath-hep-spectral/tree/main/blood).

## Release notes

- 0.1.0: first version. Not published yet. See [the changelog](https://github.com/ricemath/ricemath-hep-spectral/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
