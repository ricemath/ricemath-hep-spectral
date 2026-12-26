# hepspectral for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#vb)

hepspectral turns the measured signals of a particle-physics experiment into the numbers that a physicist wants. It smears curves like a detector, models energy loss and pileup, inverts characteristic functions, cleans waveforms, and reads pulses, jet images, event shapes and beam frequencies. Each result can come with its standard uncertainty.

The R package calls the f64 C library of this project. It has no R package dependencies. It is not on CRAN.

## Install

You need R 4.0 or later, a C compiler, and the C library built with Rust. From the source folder:

```sh
cargo build --release --manifest-path capi/Cargo.toml
R CMD INSTALL r
```

The install step looks for the library in `target/release`. To use another folder, set `HEP_SPECTRAL_LIB_DIR`.

## Example

```r
library(hepspectral)
smear(c(0, 1, 0, 0), step = 1, resolution = 0.5)
#> [1]  0.16101665  0.70421055  0.16101665 -0.01895263
smear(c(0, 1, 0, 0), step = 1, resolution = 0.5, std_dev = 0.1)$std_dev
#> [1] 0.07226911 0.07403543 0.07403543 0.07226911
```

A thin spike on a grid becomes a wider bump. The last number is below zero because the smoothing uses a Fourier transform on a small grid.

## How to read an error

A call that the library rejects raises an R error of class `hepspectral_error`. The error has three fields: `kind` (1 invalid input, 2 wrong length, 3 overflow, 4 missing value, 5 internal), `name` (the argument at fault) and `reason`. An overflow also has the class `hepspectral_overflow_error`. The R process goes on after an error.

```r
tryCatch(smear(1, 0, 1), hepspectral_error = function(e) c(e$name, e$reason))
#> [1] "step"                         "must be finite and positive"
```

An error in an R function that you pass (for example `phi` of `density_at`) is also a `hepspectral_error`. It names `callback`.

## Rules for all functions

- Inputs are numeric vectors. A scalar is a vector of length 1. Images and covariance matrices are row-major vectors. Momenta are a matrix with three columns (`x`, `y`, `z`), or one vector of three numbers.
- Landau-Gauss parameters are `c(location, width, sigma)`. Integration limits are `c(tolerance, t_max, max_panels)`. A characteristic function returns a complex number.
- Every function that takes samples has an optional argument `std_dev`. It is one standard uncertainty per sample in the unit of the sample, or one value for all. The errors of the samples are independent. With `std_dev`, the result is `list(value = , std_dev = )`. The value is the same as without `std_dev`. Each function with `_u` at the end is the same call with `std_dev` required.
- A vector has at most 2^26 entries.

## Functions

R makes the work buffers and the outputs itself. You pass only the inputs that you see in the signature of each function.

### smear_scratch_len

Tells you how long the work buffer of `smear` and `smear_u` must be. Call it before you make the buffer.

**Inputs:** `n` (count of samples), `step` (grid spacing, finite and above 0), `resolution` (Gauss width in the unit of the grid, finite and not negative).

**Result:** A count of entries: four times the padded grid length. The padded length is a power of two with room for the samples and 8 sigma on each side.

**It fails when:** `step` is not finite and positive, or `resolution` is negative or not finite (invalid input); the padded grid has more than 2^30 points (overflow).

### smear_kernel_scratch_len

Tells you how long the work buffer of `smear_kernel` and `smear_kernel_u` must be.

**Inputs:** `n` (count of samples), `kernel_len` (count of kernel entries).

**Result:** A count of entries: four times the padded grid length, where the padded length is a power of two with at least `n + kernel_len` points.

**It fails when:** the padded grid has more than 2^30 points (overflow).

### smear

Blurs a curve that sits on a regular grid with a Gaussian. Use it to see what a detector with limited resolution would measure.

**Inputs:** `density` (samples on a grid, not empty, all finite), `step` (grid spacing, finite and above 0), `resolution` (Gauss width in the unit of the grid, finite and not negative).

**Result:** `out[..density.len()]` holds the blurred samples. Weight that leaves the grid is lost.

**It fails when:** `density`, `step` or `resolution` is not valid (invalid input); `density` is empty or); the padded grid has more than 2^30 points (overflow).

### smear_kernel

Blurs a curve on a regular grid with a kernel that you give. Use it when the detector response is not a Gaussian.

**Inputs:** `density` (samples, not empty, finite), `kernel` (odd length, finite, not empty; the middle entry is the weight at distance 0).

**Result:** `out[i]` is the sum over `j` of `kernel[c + i - j] * density[j]`, with `c` the middle index of the kernel.

**It fails when:** `density` or `kernel` is not finite, or `kernel` has an even length (invalid input); `density` or `kernel` is empty, or); the padded grid has more than 2^30 points (overflow).

### smear_u

Blurs a curve like `smear` and also tells how uncertain each blurred sample is. Use it when the input samples have errors.

**Inputs:** the inputs of `smear`, plus `std_dev` (one finite, non-negative standard uncertainty for each sample, or one value for all).

**Result:** `value` has the same bits as the result of `smear`. `std_dev[k]` is the standard uncertainty of `value[k]`.

**It fails when:** as `smear`, and when `std_dev` has a wrong length or a negative or non-finite value (wrong length or invalid input).

### smear_kernel_u

Blurs a curve with your own kernel like `smear_kernel` and tells how uncertain each blurred sample is.

**Inputs:** the inputs of `smear_kernel`, plus `std_dev` (one finite, non-negative value for each sample, or one for all).

**Result:** `value` is the same as from `smear_kernel`. `std_dev` holds the standard uncertainty of each output. The kernel itself is exact.

**It fails when:** as `smear_kernel` and `smear_u`.

### langaus_pdf

Gives the probability density of the energy loss after the detector blurs it. Use it as the shape to fit to energy-loss data.

**Inputs:** `x` (finite; the energy, in the unit of `location`), `parameters` (a `Langaus` with finite `location`, finite `width` above 0, finite `sigma` not below 0).

**Result:** The density at `x`, per unit of `x`.

**It fails when:** `x` or `location` is not finite, `width` is not finite and positive, or `sigma` is not finite or is negative (invalid input, with the name); standardisation or the density does not fit (overflow).

### langaus_cdf

Gives the probability that the energy loss is below a value. Use it for cuts and efficiencies.

**Inputs:** the same as `langaus_pdf`: `x` and a `Langaus`.

**Result:** The distribution function at `x`.

**It fails when:** as `langaus_pdf`.

### langaus_pdf_u

Gives the density and how much it can change when the three parameters are uncertain. Use it to draw an error band around a fit.

**Inputs:** `x`, `parameters` as in `langaus_pdf`, and `std_dev` (a `Langaus` whose fields are the standard uncertainties of `location`, `width` and `sigma`, each finite and not negative, in their own units).

**Result:** A pair `(density, uncertainty)`. The density has the same bits as `langaus_pdf`.

**It fails when:** as `langaus_pdf`; a field of `std_dev` is negative or not finite (name `std_dev`); the uncertainty does not fit (overflow).

### langaus_cdf_u

Gives the probability below a value and how much it can change when the three parameters are uncertain.

**Inputs:** the same as `langaus_pdf_u`.

**Result:** A pair `(probability, uncertainty)`. The probability has the same bits as `langaus_cdf`.

**It fails when:** with the errors of `langaus_cdf` and `langaus_pdf_u`.

### langaus_mode

Gives the most probable energy loss, the top of the peak. Use it when you need the peak and not the location parameter.

**Inputs:** `parameters` (a `Langaus`, as for `langaus_pdf`).

**Result:** The position of the peak, in the unit of `location`.

**It fails when:** a parameter is invalid (as `langaus_pdf`), or the standardised resolution or the result does not fit (overflow).

### compound_poisson_scratch_len

Tells you how long the work buffer of `compound_poisson` and `compound_poisson_u` must be.

**Inputs:** `n` (count of output probabilities, at least 1), `single_len` (count of single-deposit probabilities, at least 1).

**Result:** A count of entries: two times the padded length. The padded length is a power of two of at least four times the longer of `n` and `single_len`.

**It fails when:** `n` or `single_len` is 0 (wrong length); the padded grid has more than 2^30 points (overflow).

### compound_poisson

Gives the probability of each total energy when a random Poisson number of particles each deposit energy. Use it to model pileup.

**Inputs:** `mean` (mean number of deposits, finite and not negative), `single` (probabilities of one deposit on the grid 0, 1, 2, ..., not empty, finite, not negative; they need not sum to 1).

**Result:** `out[k]` is the probability that the total is `k`. Probability above `out.len()` is not returned.

**It fails when:** `mean` or `single` is invalid (invalid input); `value` or `single` is empty, or); the padded grid is too large (overflow).

### compound_poisson_panjer

Gives the same pileup probabilities as `compound_poisson`, with a simple recursion and no work buffer.

**Inputs:** `mean` (finite, not negative), `single` (not empty, finite, not negative).

**Result:** `out[k]` is the probability that the total is `k`.

**It fails when:** `mean` or `single` is invalid (invalid input); `value` or `single` is empty (wrong length).

### compound_poisson_u

Gives the pileup probabilities and an uncertainty for each. Use it when the mean or the single-deposit probabilities have errors.

**Inputs:** the inputs of `compound_poisson`, plus `std_mean` (standard uncertainty of `mean`), `std_single` (one value for each probability, or one for all).

**Result:** `value` is the same as from `compound_poisson`. `out_std_dev[k]` is the standard uncertainty of `out[k]`.

**It fails when:** as `compound_poisson`; a standard uncertainty is negative or not finite, or `std_single` has a wrong length (invalid input or wrong length)).

### density_at

Computes the probability density at one point from the characteristic function. It also gives an error value.

**Inputs:** `phi` (closure from `t >= 0` to `(Re, Im)` of the characteristic function), `x` (finite), `limits` (`InversionLimits`).

**Result:** An a value and an error estimate with the density and an estimate of the largest absolute error.

**It fails when:** `x` is not finite (invalid input, name `x`); a limit breaks its rule (name `limits`); `phi` returns a value that is not finite (name `phi`).

### distribution_at

Computes the probability that the variable is below a point, from the characteristic function. It also gives an error value.

**Inputs:** the same as `density_at`.

**Result:** An a value and an error estimate with the distribution value and an error estimate.

**It fails when:** as `density_at`.

### wiener_deconvolve

Removes a known detector response from a measured waveform and keeps the noise from growing. Use it to recover the signal before the detector blurred it.

**Inputs:** `data` (measured samples, not empty, finite), `response` (the impulse response of the detector, same length, finite), `noise_power` (power of the noise at each frequency, same length, not negative), `signal_power` (power of the signal at each frequency, same length, above 0). The powers are in DFT order.

**Result:** `out[..n]` holds the real part of the filtered waveform.

**It fails when:** a value is not finite, `noise_power` is negative, `signal_power` is not positive, or `response` makes a gain denominator zero (invalid input); `data` is empty, input lengths differ or a buffer is short (wrong length); arithmetic overflows (overflow).

### wiener_deconvolve_u

Removes a known detector response like `wiener_deconvolve` and also tells how uncertain each output sample is.

**Inputs:** the inputs of `wiener_deconvolve`, plus `std_dev` (one finite, non-negative value, or one for each sample).

**Result:** `value` has the same bits as from `wiener_deconvolve`. `std_dev` holds the standard uncertainty of each sample.

**It fails when:** as `wiener_deconvolve`; `std_dev` is invalid or. 

### optimal_filter

Builds the best weights to read the height and the arrival time of a pulse in noisy samples. Call it once for each detector channel.

**Inputs:** `pulse` (template of the pulse shape, at least 2 samples, finite), `slope` (template of its derivative, same length, finite), `covariance` (`n * n` entries in row order: a symmetric positive definite matrix), `amplitude_weights` and `time_weights` (`n` entries each, output).

**Result:** A pair of variances `(a.C.a, b.C.b)`: the variance of the amplitude estimate and the variance of the amplitude-times-time estimate. The two weight lists hold the filter.

**It fails when:** a template or the covariance is not finite, the covariance is not symmetric positive definite, or the templates are dependent (invalid input); `pulse` has fewer than 2 samples, lengths differ or a buffer is short (wrong length); arithmetic overflows (overflow).

### apply_filter

Reads the height and the arrival time of a pulse from measured samples, with weights that you already have.

**Inputs:** `samples` (measured values, not empty, finite), `amplitude_weights` and `time_weights` (same length as `samples`, finite).

**Result:** A pair `(a.samples, b.samples)`. With weights from `optimal_filter` these are the amplitude and the amplitude times the time shift.

**It fails when:** an argument is not finite (invalid input, with its name); `samples` is empty or a weight list has another length (wrong length); arithmetic overflows (overflow).

### apply_filter_u

Reads the height and the time of a pulse like `apply_filter` and gives the uncertainty of each.

**Inputs:** the inputs of `apply_filter`, plus `std_dev` (one finite, non-negative value, or one for each sample).

**Result:** `((amplitude, amplitude_times_time), (amplitude_std, time_std))`. The values have the same bits as from `apply_filter`.

**It fails when:** as `apply_filter`, or when `std_dev` is invalid.

### fox_wolfram

Measures how the momenta of one collision event are spread in angle. Use it to tell a pencil-like event from a round one.

**Inputs:** `momenta` (a list of `[px, py, pz]` in one unit, for example GeV; not empty, finite, not all zero).

**Result:** `out[l]` is the normalised moment `H_l`, with no unit. `H_0` is 1. `H_1` is 0 when the momenta sum to 0.

**It fails when:** `momenta` or); a momentum is not finite or all are 0 (invalid input).

### thrust, sphericity and linear_tensor

`thrust(momenta, std_dev = NULL)` gives a vector of 12 numbers: the thrust, its axis, the major, its axis, the minor and its axis. `sphericity(momenta)` and `linear_tensor(momenta)` give 5 numbers: two shape values and 3 eigenvalues. `momenta` is an n by 3 matrix in one unit of momentum. With `std_dev` (same shape) the result is a list with `value` and `std_dev` (1 number for the thrust, 2 for the others); the `_u` names do the same. An empty matrix, a value that is not finite or more than 24 particles for the thrust raises a `hepspectral_error`.

```r
thrust(matrix(c(0, 0, 45, 0, 0, -45), ncol = 3, byrow = TRUE))[1]
#> [1] 1
```

### event_isotropy

`event_isotropy(momenta, ring_points = 64L)` gives the distance in radians between the transverse momenta and a ring of equal points. `ring_points` is an integer from 1 to 65536. `event_isotropy_work_len(particles)` gives `2 * particles`.

### fox_wolfram_u

Measures the angular spread of an event like `fox_wolfram` and gives an uncertainty for each moment.

**Inputs:** `momenta` as in `fox_wolfram`, `std_dev` (the standard uncertainty of each component `[px, py, pz]` of each momentum, or one item for all).

**Result:** `value` has the same bits as from `fox_wolfram`. `out_std_dev[l]` is the standard uncertainty of `H_l`.

**It fails when:** as `fox_wolfram`; `std_dev` has a wrong length or a negative or non-finite value; an uncertainty is not finite (overflow). Nothing is written then.

### jet_image_filter

Filters a small picture of a jet, a grid of energy pixels, with a kernel that you give. Use it to blur, sharpen or find edges.

**Inputs:** `image` (the pixels, stored by rows: `image[i * n_phi + j]`), `shape` (`[n_eta, n_phi]`, no size 0), `kernel` (finite), `kernel_shape` (odd sizes, no size 0).

**Result:** `value` holds the filtered image: `out[i, j]` is the sum over `p, q` of `kernel[p, q] * image[i - (p - a/2), j - (q - b/2)]`, with `[a, b] = kernel_shape`.

**It fails when:** a size is 0, a kernel size is even or 0, or `image` or `kernel` is not finite (invalid input); `image` or `kernel` has a length that does not match its shape, or); a result is not finite (overflow).

### jet_image_filter_u

Filters a jet image like `jet_image_filter` and gives the uncertainty of each output pixel.

**Inputs:** `image`, then `std_dev` (one standard uncertainty for each pixel, in the order of `image`, or one for all pixels), then `shape`, `kernel`, `kernel_shape`, `value` and `scratch`.

**Result:** `value` has the same bits as from `jet_image_filter`. `out_std_dev[i, j]` is the square root of the sum of `(kernel[p, q] * std_dev)^2` over the pixels that the filter reads.

**It fails when:** as `jet_image_filter`, or when `std_dev` has a wrong length or a negative or non-finite value.

### beam_tune

Finds how many oscillations per turn a beam makes, from its position on many turns. Use it to measure the tune of a ring.

**Inputs:** `turns` (position readings, one for each turn; at least 4, finite, not all zero)` entries).

**Result:** The tune, in oscillations per turn, from 0 to 0.5.

**It fails when:** `turns` has fewer than four samples, a sample is not finite, all samples are zero, the windowed signal is zero or the length is above `u32` (invalid input naming `turns`)).

### beam_tune_u

Finds the beam tune like `beam_tune` and gives its uncertainty. Use it when each turn reading has an error.

**Inputs:** `turns`, `std_dev` (one finite, non-negative value, or one for each turn).

**Result:** A pair `(tune, uncertainty)`. The tune has the same bits as from `beam_tune`.

**It fails when:** as `beam_tune`, when `std_dev` is invalid, or on overflow. A peak on the boundary, or without negative curvature, names `turns`.

### transverse_momentum

Computes the integral that turns a function of impact distance into a function of transverse momentum, with an error estimate.

**Inputs:** `f` (a closure of `b`; it must return finite values and fall off fast enough), `q` (finite and above 0), `step` (finite and above 0), `terms` (a positive number that fits `u32`).

**Result:** An a value and an error estimate: the integral `integral from 0 to infinity of b f(b) J_0(q b) db` and an error estimate.

**It fails when:** `q`, `step`, `terms` or `f` breaks its rule (invalid input, with the name); a result does not fit (overflow).

## Release notes

- 0.1.0: first version. All f64 functions of the C library, with `std_dev` and the `_u` functions. The package is not published.

Source: https://github.com/ricemath/ricemath-hep-spectral/tree/main/r

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
