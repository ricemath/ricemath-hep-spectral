# MATLAB and Octave functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

## In plain words

This package gives the functions of the Rust crate to MATLAB and Octave. It smears curves like a detector, models energy loss and pileup, and reads pulses and beam tunes from noisy samples. Many functions have a `_u` form that also gives the uncertainty. Each number comes from the C library. The MATLAB code does no arithmetic.

**What you can do with it:**

- Blur a curve with a Gaussian or a kernel: `smear`, `smear_kernel`.
- Compute the energy-loss shape of a thin layer: `langaus_pdf`, `langaus_cdf`, `langaus_mode`.
- Model pileup: `compound_poisson`, `compound_poisson_panjer`.
- Invert a characteristic function: `density_at`, `distribution_at`.
- Deconvolve a waveform and read pulses: `wiener_deconvolve`, `optimal_filter`, `apply_filter`.
- Measure event shapes, filter jet images, find the beam tune: `fox_wolfram`, `jet_image_filter`, `beam_tune`, `transverse_momentum`.

The package is not published. Use it from a clone of the repository.

## Install

### Octave

Build the C library and the MEX file from the root of the clone:

```text
cargo build --release -p ricemath-hep-spectral-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_hep_spectral_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_hepspectral_mex.mex
```

Then add the folders to the path in Octave: `addpath('matlab/src', 'matlab/generated', 'target/matlab')`. You need Octave 8 or newer.

To make an Octave package, call `build_pkg` and install the tarball. `build_pkg` writes only below the folder that you give it:

```text
addpath('matlab/pkg')
tarball = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_hepspectral_mex.mex'));
pkg install -local tarball
pkg load ricemath-hepspectral
```

### MATLAB

Build the same C library. Then call `mex` from the root of the clone:

```text
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_hep_spectral_capi.a -output ricemath_hepspectral_mex
```

Add `matlab/src`, `matlab/generated` and the folder of the MEX file to the path. The checks of this repository do not run MATLAB. Run `checkcode` yourself.

## Quick start

The script has five good calls and one bad call. The bad call uses the two-output form: it does not throw and fills `err`.

```matlab
% EXAMPLE Typical calls of the ricemath.hepspectral functions and one error.
%   Run it with the MEX file and matlab/generated on the path.
%
%   Copyright (c) 2026 Kevin J. Rice
pdf = ricemath.hepspectral.langaus_pdf(1.0, 0.5, 0.2, 0.3);
fprintf('langaus_pdf = %.12g\n', pdf);
peak = ricemath.hepspectral.langaus_mode(0.5, 0.2, 0.3);
fprintf('langaus_mode = %.12g\n', peak);
blurred = ricemath.hepspectral.smear([0.1 0.2 0.4 0.3], 0.5, 1.0);
fprintf('smear = %.12g %.12g %.12g %.12g\n', blurred);
fw = ricemath.hepspectral.fox_wolfram([3 0 4 1 2 2 0 0 5 -1 2 1], 3);
fprintf('fox_wolfram = %.12g %.12g %.12g\n', fw);
len = ricemath.hepspectral.compound_poisson_scratch_len(4, 3);
fprintf('compound_poisson_scratch_len = %.12g\n', len);
[value, err] = ricemath.hepspectral.langaus_pdf(1.0, 0.5, -1, 0.3);
fprintf('error: empty = %d, status = %d, kind = %s\n', isempty(value), err.status, err.kind_name);
fprintf('error: message = %s\n', err.message);
```

Output:

<!-- expected output of matlab/examples/example.m -->
```text
langaus_pdf = 0.474585996348
langaus_mode = 0.575434949298
smear = 0.12297543095 0.164206168409 0.179903323997 0.160927359648
fox_wolfram = 1 0.708041027898 0.364207564996
compound_poisson_scratch_len = 32
error: empty = 1, status = 1, kind = invalid
error: message = width: must be finite and positive
```

## Functions

`langaus_pdf_batch` and `langaus_cdf_batch` need an output buffer with one value per input.
The other languages get the batch calls with a later task.
Use the plain functions for each row until then.

Each function is `ricemath.hepspectral.<name>`. An input can be a scalar or an array. A scalar broadcasts. A `_u` function also takes the standard uncertainties and gives them back. The C export is `rm_hepspectral_<name>`; the `single` form is `rm_hepspectral_<name>_f32`.

| Function | C export | Arguments | Result |
|---|---|---|---|
| [`langaus_pdf`](#langaus_pdf) | `rm_hepspectral_langaus_pdf` | `x`, `location`, `width`, `sigma` | r |
| [`langaus_cdf`](#langaus_cdf) | `rm_hepspectral_langaus_cdf` | `x`, `location`, `width`, `sigma` | r |
| [`langaus_pdf_u`](#langaus_pdf_u) | `rm_hepspectral_langaus_pdf_u` | `x`, `location`, `width`, `sigma`, `std_dev_location`, `std_dev_width`, `std_dev_sigma` | r |
| [`langaus_cdf_u`](#langaus_cdf_u) | `rm_hepspectral_langaus_cdf_u` | `x`, `location`, `width`, `sigma`, `std_dev_location`, `std_dev_width`, `std_dev_sigma` | r |
| [`langaus_mode`](#langaus_mode) | `rm_hepspectral_langaus_mode` | `location`, `width`, `sigma` | r |
| [`compound_poisson_scratch_len`](#compound_poisson_scratch_len) | `rm_hepspectral_compound_poisson_scratch_len` | `n`, `single_len` | r |
| [`smear_scratch_len`](#smear_scratch_len) | `rm_hepspectral_smear_scratch_len` | `n`, `step`, `resolution` | r |
| [`smear_kernel_scratch_len`](#smear_kernel_scratch_len) | `rm_hepspectral_smear_kernel_scratch_len` | `n`, `kernel_len` | r |
| [`fox_wolfram`](#fox_wolfram) | `rm_hepspectral_fox_wolfram` | `momenta`, `orders` | out |
| [`fox_wolfram_u`](#fox_wolfram_u) | `rm_hepspectral_fox_wolfram_u` | `momenta`, `std_dev`, `orders` | out, out_std_dev |
| [`jet_image_filter`](#jet_image_filter) | `rm_hepspectral_jet_image_filter` | `image`, `shape_1`, `shape_2`, `kernel`, `kernel_shape_1`, `kernel_shape_2` | out |
| [`jet_image_filter_u`](#jet_image_filter_u) | `rm_hepspectral_jet_image_filter_u` | `image`, `std_dev`, `shape_1`, `shape_2`, `kernel`, `kernel_shape_1`, `kernel_shape_2` | out, out_std_dev |
| [`density_at`](#density_at) | `rm_hepspectral_density_at` | `f`, `x`, `limits_tolerance`, `limits_t_max`, `limits_max_panels` | r |
| [`distribution_at`](#distribution_at) | `rm_hepspectral_distribution_at` | `f`, `x`, `limits_tolerance`, `limits_t_max`, `limits_max_panels` | r |
| [`compound_poisson`](#compound_poisson) | `rm_hepspectral_compound_poisson` | `mean`, `single`, `n` | out |
| [`compound_poisson_panjer`](#compound_poisson_panjer) | `rm_hepspectral_compound_poisson_panjer` | `mean`, `single`, `n` | out |
| [`compound_poisson_u`](#compound_poisson_u) | `rm_hepspectral_compound_poisson_u` | `mean`, `single`, `std_mean`, `std_single`, `n` | out, out_std_dev |
| [`optimal_filter`](#optimal_filter) | `rm_hepspectral_optimal_filter` | `pulse`, `slope`, `covariance` | r, amplitude_weights, time_weights |
| [`apply_filter`](#apply_filter) | `rm_hepspectral_apply_filter` | `samples`, `amplitude_weights`, `time_weights` | r |
| [`apply_filter_u`](#apply_filter_u) | `rm_hepspectral_apply_filter_u` | `samples`, `amplitude_weights`, `time_weights`, `std_dev` | r |
| [`smear`](#smear) | `rm_hepspectral_smear` | `density`, `step`, `resolution` | out |
| [`smear_kernel`](#smear_kernel) | `rm_hepspectral_smear_kernel` | `density`, `kernel` | out |
| [`smear_u`](#smear_u) | `rm_hepspectral_smear_u` | `density`, `std_dev`, `step`, `resolution` | out, out_std_dev |
| [`smear_kernel_u`](#smear_kernel_u) | `rm_hepspectral_smear_kernel_u` | `density`, `std_dev`, `kernel` | out, out_std_dev |
| [`transverse_momentum`](#transverse_momentum) | `rm_hepspectral_transverse_momentum` | `f`, `q`, `step`, `terms` | r |
| [`beam_tune`](#beam_tune) | `rm_hepspectral_beam_tune` | `turns` | r |
| [`beam_tune_u`](#beam_tune_u) | `rm_hepspectral_beam_tune_u` | `turns`, `std_dev` | r |
| [`wiener_deconvolve`](#wiener_deconvolve) | `rm_hepspectral_wiener_deconvolve` | `data`, `response`, `noise_power`, `signal_power` | out |
| [`wiener_deconvolve_u`](#wiener_deconvolve_u) | `rm_hepspectral_wiener_deconvolve_u` | `data`, `response`, `noise_power`, `signal_power`, `std_dev` | out, out_std_dev |
| [`version`](#version) | `rm_hepspectral_version` | none | character vector |
| [`functions`](#functions) | `rm_hepspectral_functions` | none | cell array |

### `langaus_pdf`

**In plain words:** Gives the probability density of the energy loss after the detector blurs it. Use it as the shape to fit to energy-loss data.

**Call:** `[r] = ricemath.hepspectral.langaus_pdf(x, location, width, sigma)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array | coordinate units | finite; the energy, in the unit of `location` | finite |
| `location` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `width` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `sigma` | real scalar or array | coordinate units | coordinate units value | see Errors |

**Result:** `r` is one real number (`single` when an input is `single`). The density at `x`, per unit of `x`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: `x` or `location` is not finite, `width` is not finite and positive, or `sigma` is not finite or is negative (`invalid` with the name); standardisation or the density does not fit (`overflow`). | Give a value that follows the limits. |
| `ricemath:hepspectral:overflow` | See the list: `x` or `location` is not finite, `width` is not finite and positive, or `sigma` is not finite or is negative (`invalid` with the name); standardisation or the density does not fit (`overflow`). | Use smaller or more moderate values. |

**Example:**

```matlab
r = ricemath.hepspectral.langaus_pdf(1.0, 0.5, 0.2, 0.3);
fprintf('r = %s\n', mat2str(r, 12));
```

Output:

```text
r = 0.474585996348
```

**Method:** The density is the inverse transform of the characteristic function `exp(-pi t/2 - i t ln t)` times the Gauss factor `exp(-(sigma t)^2 / 2)`, computed by contour quadrature.

### `langaus_cdf`

**In plain words:** Gives the probability that the energy loss is below a value. Use it for cuts and efficiencies.

**Call:** `[r] = ricemath.hepspectral.langaus_cdf(x, location, width, sigma)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `location` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `width` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `sigma` | real scalar or array | coordinate units | coordinate units value | see Errors |

**Result:** `r` is one real number (`single` when an input is `single`). The distribution function at `x`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | as `langaus_pdf`. | Give a value that follows the limits. |

**Example:**

```matlab
r = ricemath.hepspectral.langaus_cdf(1.0, 0.5, 0.2, 0.3);
fprintf('r = %s\n', mat2str(r, 12));
```

Output:

```text
r = 0.591157229826
```

**Method:** The same contour quadrature as the density, for the distribution integral.

### `langaus_pdf_u`

**In plain words:** Gives the density and how much it can change when the three parameters are uncertain. Use it to draw an error band around a fit.

**Call:** `[r] = ricemath.hepspectral.langaus_pdf_u(x, location, width, sigma, std_dev_location, std_dev_width, std_dev_sigma)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `location` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `width` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `sigma` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `std_dev_location` | real scalar or array | coordinate units | standard uncertainty of `location` | finite, not negative |
| `std_dev_width` | real scalar or array | coordinate units | standard uncertainty of `width` | finite, not negative |
| `std_dev_sigma` | real scalar or array | coordinate units | standard uncertainty of `sigma` | finite, not negative |

**Result:** `r` is a struct with the fields `first`, `second`. A pair `(density, uncertainty)`. The density has the same bits as `langaus_pdf`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:overflow` | as `langaus_pdf`; a field of `std_dev` is negative or not finite (name `std_dev`); the uncertainty does not fit (`overflow`). | Use smaller or more moderate values. |

**Example:**

```matlab
r = ricemath.hepspectral.langaus_pdf_u(1.0, 0.5, 0.2, 0.3, 0.01, 0.01, 0.01);
fprintf('r.first = %s\n', mat2str(r.first, 12));
fprintf('r.second = %s\n', mat2str(r.second, 12));
```

Output:

```text
r.first = 0.474585996348
r.second = 0.0103967538633
```

**Method:** First-order [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) from the derivatives of the density.

### `langaus_cdf_u`

**In plain words:** Gives the probability below a value and how much it can change when the three parameters are uncertain.

**Call:** `[r] = ricemath.hepspectral.langaus_cdf_u(x, location, width, sigma, std_dev_location, std_dev_width, std_dev_sigma)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `location` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `width` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `sigma` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `std_dev_location` | real scalar or array | coordinate units | standard uncertainty of `location` | finite, not negative |
| `std_dev_width` | real scalar or array | coordinate units | standard uncertainty of `width` | finite, not negative |
| `std_dev_sigma` | real scalar or array | coordinate units | standard uncertainty of `sigma` | finite, not negative |

**Result:** `r` is a struct with the fields `first`, `second`. A pair `(probability, uncertainty)`. The probability has the same bits as `langaus_cdf`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | with the errors of `langaus_cdf` and `langaus_pdf_u`. | Give a value that follows the limits. |

**Example:**

```matlab
r = ricemath.hepspectral.langaus_cdf_u(1.0, 0.5, 0.2, 0.3, 0.01, 0.01, 0.01);
fprintf('r.first = %s\n', mat2str(r.first, 12));
fprintf('r.second = %s\n', mat2str(r.second, 12));
```

Output:

```text
r.first = 0.591157229826
r.second = 0.0103645275565
```

**Method:** First-order propagation with the derivatives of the distribution.

### `langaus_mode`

**In plain words:** Gives the most probable energy loss, the top of the peak. Use it when you need the peak and not the location parameter.

**Call:** `[r] = ricemath.hepspectral.langaus_mode(location, width, sigma)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `width` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `sigma` | real scalar or array | coordinate units | coordinate units value | see Errors |

**Result:** `r` is one real number (`single` when an input is `single`). The position of the peak, in the unit of `location`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:overflow` | a parameter is invalid (as `langaus_pdf`), or the standardised resolution or the result does not fit (`overflow`). | Use smaller or more moderate values. |

**Example:**

```matlab
r = ricemath.hepspectral.langaus_mode(0.5, 0.2, 0.3);
fprintf('r = %s\n', mat2str(r, 12));
```

Output:

```text
r = 0.575434949298
```

**Method:** Bisection on the zero of the derivative of the density.

### `compound_poisson_scratch_len`

**In plain words:** Tells you how long the work buffer of `compound_poisson` and `compound_poisson_u` must be.

**Call:** `[r] = ricemath.hepspectral.compound_poisson_scratch_len(n, single_len)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer-valued real | element count | count of output probabilities, at least 1 | at least 1 |
| `single_len` | integer-valued real | element count | count of single-deposit probabilities, at least 1 | at least 1 |

**Result:** `r` is one real number (`single` when an input is `single`). A count of entries: two times the padded length. The padded length is a power of two of at least four times the longer of `n` and `single_len`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:length` | See the list: `n` or `single_len` is 0 (`length`); the padded grid has more than 2^30 points (`overflow`). | Give an array with the right length. |
| `ricemath:hepspectral:overflow` | See the list: `n` or `single_len` is 0 (`length`); the padded grid has more than 2^30 points (`overflow`). | Use smaller or more moderate values. |

**Example:**

```matlab
r = ricemath.hepspectral.compound_poisson_scratch_len(4, 3);
fprintf('r = %s\n', mat2str(r, 12));
```

Output:

```text
r = 32
```

**Method:** Doubling a power of two until it is at least `4 * max(n, single_len)`.

### `smear_scratch_len`

**In plain words:** Tells you how long the work buffer of `smear` and `smear_u` must be. Call it before you make the buffer.

**Call:** `[r] = ricemath.hepspectral.smear_scratch_len(n, step, resolution)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer-valued real | element count | count of samples | see Errors |
| `step` | real scalar or array | grid units | grid spacing, finite and above 0 | finite and above 0 |
| `resolution` | real scalar or array | grid units | Gauss width in the unit of the grid, finite and not negative | finite and not negative |

**Result:** `r` is one real number (`single` when an input is `single`). A count of entries: four times the padded grid length. The padded length is a power of two with room for the samples and 8 sigma on each side.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: `step` is not finite and positive, or `resolution` is negative or not finite (`invalid`); the padded grid has more than 2^30 points (`overflow`). | Give a value that follows the limits. |
| `ricemath:hepspectral:overflow` | See the list: `step` is not finite and positive, or `resolution` is negative or not finite (`invalid`); the padded grid has more than 2^30 points (`overflow`). | Use smaller or more moderate values. |

**Example:**

```matlab
r = ricemath.hepspectral.smear_scratch_len(8, 0.5, 1.0);
fprintf('r = %s\n', mat2str(r, 12));
```

Output:

```text
r = 256
```

**Method:** The padded length is the smallest power of two that is at least `n + 16 * resolution / step`.

### `smear_kernel_scratch_len`

**In plain words:** Tells you how long the work buffer of `smear_kernel` and `smear_kernel_u` must be.

**Call:** `[r] = ricemath.hepspectral.smear_kernel_scratch_len(n, kernel_len)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer-valued real | element count | count of samples | see Errors |
| `kernel_len` | integer-valued real | element count | count of kernel entries | see Errors |

**Result:** `r` is one real number (`single` when an input is `single`). A count of entries: four times the padded grid length, where the padded length is a power of two with at least `n + kernel_len` points.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:overflow` | the padded grid has more than 2^30 points (`overflow`). | Use smaller or more moderate values. |

**Example:**

```matlab
r = ricemath.hepspectral.smear_kernel_scratch_len(4, 3);
fprintf('r = %s\n', mat2str(r, 12));
```

Output:

```text
r = 32
```

**Method:** The padded length is the smallest power of two that holds the samples and the kernel.

### `fox_wolfram`

**In plain words:** Measures how the momenta of one collision event are spread in angle. Use it to tell a pencil-like event from a round one.

**Call:** `[out] = ricemath.hepspectral.fox_wolfram(momenta, orders)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `momenta` | real vector | none | a list of `[px, py, pz]` in one unit, for example GeV; not empty, finite, not all zero | not empty, finite, not all zero |
| `orders` | integer-valued real | count | count value | see Errors |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out[l]` is the normalised moment `H_l`, with no unit. `H_0` is 1. `H_1` is 0 when the momenta sum to 0.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: `momenta` or `out` is empty, or `out` has more than 65535 entries (`length`); a momentum is not finite or all are 0 (`invalid`). `out` is then unchanged. | Give a value that follows the limits. |
| `ricemath:hepspectral:length` | See the list: `momenta` or `out` is empty, or `out` has more than 65535 entries (`length`); a momentum is not finite or all are 0 (`invalid`). `out` is then unchanged. | Give an array with the right length. |

**Example:**

```matlab
momenta = [3 0 4 1 2 2 0 0 5 -1 2 1];
out = ricemath.hepspectral.fox_wolfram(momenta, 3);
fprintf('out = %s\n', mat2str(out, 12));
```

Output:

```text
out = [1;0.708041027898;0.364207564996]
```

**Method:** The direct sum over all pairs: `H_l = sum over i and j of |p_i| |p_j| P_l(cos angle(i, j)) / (sum of |p_i|)^2`.

### `fox_wolfram_u`

**In plain words:** Measures the angular spread of an event like `fox_wolfram` and gives an uncertainty for each moment.

**Call:** `[out, out_std_dev] = ricemath.hepspectral.fox_wolfram_u(momenta, std_dev, orders)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `momenta` | real vector | none | `momenta` as a real vector of 3 numbers for each item | see Errors |
| `std_dev` | real vector | none | the standard uncertainty of each component `[px, py, pz]` of each momentum, or one item for all | see Errors |
| `orders` | integer-valued real | count | count value | see Errors |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out_std_dev` is a real column vector (`single` when an input is `single`). `out` has the same bits as from `fox_wolfram`. `out_std_dev[l]` is the standard uncertainty of `H_l`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:overflow` | as `fox_wolfram`; `std_dev` has a wrong length or a negative or non-finite value; `out_std_dev` is shorter than `out`; an uncertainty is not finite (`overflow`). Nothing is written then. | Use smaller or more moderate values. |

**Example:**

```matlab
momenta = [3 0 4 1 2 2 0 0 5 -1 2 1];
[out, out_std_dev] = ricemath.hepspectral.fox_wolfram_u(momenta, [0.1 0.1 0.2], 3);
fprintf('out = %s\n', mat2str(out, 12));
fprintf('out_std_dev = %s\n', mat2str(out_std_dev, 12));
```

Output:

```text
out = [1;0.708041027898;0.364207564996]
out_std_dev = [7.62599614294e-18;0.0188752486514;0.0258581677163]
```

**Method:** First-order propagation: `sqrt(sum of (dH_l / dp_ia * std_dev_ia)^2)`, with the derivative of the total in the denominator included.

### `jet_image_filter`

**In plain words:** Filters a small picture of a jet, a grid of energy pixels, with a kernel that you give. Use it to blur, sharpen or find edges.

**Call:** `[out] = ricemath.hepspectral.jet_image_filter(image, shape_1, shape_2, kernel, kernel_shape_1, kernel_shape_2)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `image` | real vector | none | the pixels, stored by rows: `image[i * n_phi + j]` | see Errors |
| `shape_1` | integer-valued real | count | number of pixel rows | at least 1 |
| `shape_2` | integer-valued real | count | number of pixel columns | at least 1 |
| `kernel` | real vector | none | finite | finite |
| `kernel_shape_1` | integer-valued real | count | number of kernel rows | odd, at least 1 |
| `kernel_shape_2` | integer-valued real | count | number of kernel columns | odd, at least 1 |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out` holds the filtered image: `out[i, j]` is the sum over `p, q` of `kernel[p, q] * image[i - (p - a/2), j - (q - b/2)]`, with `[a, b] = kernel_shape`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: a size is 0, a kernel size is even or 0, or `image` or `kernel` is not finite (`invalid`); `image` or `kernel` has a length that does not match its shape, or `out` or `scratch` is too short (`length`); a result is not finite (`overflow`). `out` is unchanged, except for `overflow`. | Give a value that follows the limits. |
| `ricemath:hepspectral:length` | See the list: a size is 0, a kernel size is even or 0, or `image` or `kernel` is not finite (`invalid`); `image` or `kernel` has a length that does not match its shape, or `out` or `scratch` is too short (`length`); a result is not finite (`overflow`). `out` is unchanged, except for `overflow`. | Give an array with the right length. |
| `ricemath:hepspectral:overflow` | See the list: a size is 0, a kernel size is even or 0, or `image` or `kernel` is not finite (`invalid`); `image` or `kernel` has a length that does not match its shape, or `out` or `scratch` is too short (`length`); a result is not finite (`overflow`). `out` is unchanged, except for `overflow`. | Use smaller or more moderate values. |

**Example:**

```matlab
kernel = [0 0.125 0 0.125 0.5 0.125 0 0.125 0];
out = ricemath.hepspectral.jet_image_filter([1 2 3 4], 2, 2, kernel, 3, 3);
fprintf('out = %s\n', mat2str(out, 12));
```

Output:

```text
out = [1.375;1.75;2.625;3]
```

**Method:** The direct sum, row by row.

### `jet_image_filter_u`

**In plain words:** Filters a jet image like `jet_image_filter` and gives the uncertainty of each output pixel.

**Call:** `[out, out_std_dev] = ricemath.hepspectral.jet_image_filter_u(image, std_dev, shape_1, shape_2, kernel, kernel_shape_1, kernel_shape_2)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `image` | real vector | none | `image` as a real vector | see Errors |
| `std_dev` | real vector | none | one standard uncertainty for each pixel, in the order of `image`, or one for all pixels | see Errors |
| `shape_1` | integer-valued real | count | number of pixel rows | at least 1 |
| `shape_2` | integer-valued real | count | number of pixel columns | at least 1 |
| `kernel` | real vector | none | `kernel` as a real vector | see Errors |
| `kernel_shape_1` | integer-valued real | count | number of kernel rows | odd, at least 1 |
| `kernel_shape_2` | integer-valued real | count | number of kernel columns | odd, at least 1 |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out_std_dev` is a real column vector (`single` when an input is `single`). `out` has the same bits as from `jet_image_filter`. `out_std_dev[i, j]` is the square root of the sum of `(kernel[p, q] * std_dev)^2` over the pixels that the filter reads.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:overflow` | as `jet_image_filter`, or when `std_dev` has a wrong length or a negative or non-finite value, or `out_std_dev` is too short. `out` and `out_std_dev` are unchanged, except for `overflow`. | Use smaller or more moderate values. |

**Example:**

```matlab
kernel = [0 0.125 0 0.125 0.5 0.125 0 0.125 0];
[out, out_std_dev] = ricemath.hepspectral.jet_image_filter_u([1 2 3 4], 0.1, 2, 2, kernel, 3, 3);
fprintf('out = %s\n', mat2str(out, 12));
fprintf('out_std_dev = %s\n', mat2str(out_std_dev, 12));
```

Output:

```text
out = [1.375;1.75;2.625;3]
out_std_dev = [0.0544862367943;0.0544862367943;0.0544862367943;0.0544862367943]
```

**Method:** The exact variance of a linear filter with independent pixel errors.

### `density_at`

**In plain words:** Computes the probability density at one point from the characteristic function. It also gives an error value.

**Call:** `[r] = ricemath.hepspectral.density_at(f, x, limits_tolerance, limits_t_max, limits_max_panels)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | function handle | none | `f` as a function handle | see Errors |
| `x` | real scalar or array | coordinate units | finite | finite |
| `limits_tolerance` | real scalar or array | coordinate units | target absolute error of the inversion | above 0 |
| `limits_t_max` | real scalar or array | coordinate units | largest value of the integration variable | above 0 |
| `limits_max_panels` | integer-valued real | count | largest number of integration panels | at least 1 |

**Result:** `r` is a struct with the fields `value`, `error`. An `Inverted` with the density and an estimate of the largest absolute error.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | `x` is not finite (`invalid`, name `x`); a limit breaks its rule (name `limits`); `phi` returns a value that is not finite (name `phi`). | Give a value that follows the limits. |

**Example:**

```matlab
phi = @(t) exp(-t .^ 2 / 2);
r = ricemath.hepspectral.density_at(phi, 0.5, 1e-8, 10, 100);
fprintf('r.value = %s\n', mat2str(r.value, 12));
fprintf('r.error = %s\n', mat2str(r.error, 12));
```

Output:

```text
r.value = 0.352065326927
r.error = 6.50928385188e-10
```

**Method:** The Gil-Pelaez formula `f(x) = 1/pi * integral from 0 to infinity of Re(exp(-i t x) phi(t)) dt`, with Gauss-Legendre panels.

### `distribution_at`

**In plain words:** Computes the probability that the variable is below a point, from the characteristic function. It also gives an error value.

**Call:** `[r] = ricemath.hepspectral.distribution_at(f, x, limits_tolerance, limits_t_max, limits_max_panels)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | function handle | none | `f` as a function handle | see Errors |
| `x` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `limits_tolerance` | real scalar or array | coordinate units | target absolute error of the inversion | above 0 |
| `limits_t_max` | real scalar or array | coordinate units | largest value of the integration variable | above 0 |
| `limits_max_panels` | integer-valued real | count | largest number of integration panels | at least 1 |

**Result:** `r` is a struct with the fields `value`, `error`. An `Inverted` with the distribution value and an error estimate.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | as `density_at`. | Give a value that follows the limits. |

**Example:**

```matlab
phi = @(t) exp(-t .^ 2 / 2);
r = ricemath.hepspectral.distribution_at(phi, 0.5, 1e-8, 10, 100);
fprintf('r.value = %s\n', mat2str(r.value, 12));
fprintf('r.error = %s\n', mat2str(r.error, 12));
```

Output:

```text
r.value = 0.691462461275
r.error = 9.92245253084e-11
```

**Method:** The Gil-Pelaez formula `F(x) = 1/2 - 1/pi * integral from 0 to infinity of Im(exp(-i t x) phi(t)) / t dt`.

### `compound_poisson`

**In plain words:** Gives the probability of each total energy when a random Poisson number of particles each deposit energy. Use it to model pileup.

**Call:** `[out] = ricemath.hepspectral.compound_poisson(mean, single, n)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | real scalar or array | coordinate units | mean number of deposits, finite and not negative | finite and not negative |
| `single` | real vector | none | probabilities of one deposit on the grid 0, 1, 2, ..., not empty, finite, not negative; they need not sum to 1 | not empty, finite, not negative, not sum to 1 |
| `n` | integer-valued real | count | count value | see Errors |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out[k]` is the probability that the total is `k`. Probability above `out.len()` is not returned.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: `mean` or `single` is invalid (`invalid`); `out` or `single` is empty, or `scratch` is too short (`length`); the padded grid is too large (`overflow`). | Give a value that follows the limits. |
| `ricemath:hepspectral:length` | See the list: `mean` or `single` is invalid (`invalid`); `out` or `single` is empty, or `scratch` is too short (`length`); the padded grid is too large (`overflow`). | Give an array with the right length. |
| `ricemath:hepspectral:overflow` | See the list: `mean` or `single` is invalid (`invalid`); `out` or `single` is empty, or `scratch` is too short (`length`); the padded grid is too large (`overflow`). | Use smaller or more moderate values. |

**Example:**

```matlab
single = [0 0.5 0.3 0.2];
out = ricemath.hepspectral.compound_poisson(1.5, single, 3);
fprintf('out = %s\n', mat2str(out, 12));
```

Output:

```text
out = [0.223130177372;0.167347627547;0.163163932739]
```

**Method:** The transform of the total is `exp(mean (phi - 1))`; the code uses an FFT on a padded grid with an exponential tilt.

### `compound_poisson_panjer`

**In plain words:** Gives the same pileup probabilities as `compound_poisson`, with a simple recursion and no work buffer.

**Call:** `[out] = ricemath.hepspectral.compound_poisson_panjer(mean, single, n)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | real scalar or array | coordinate units | finite, not negative | finite, not negative |
| `single` | real vector | none | not empty, finite, not negative | not empty, finite, not negative |
| `n` | integer-valued real | count | count value | see Errors |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out[k]` is the probability that the total is `k`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: `mean` or `single` is invalid (`invalid`); `out` or `single` is empty (`length`). | Give a value that follows the limits. |
| `ricemath:hepspectral:length` | See the list: `mean` or `single` is invalid (`invalid`); `out` or `single` is empty (`length`). | Give an array with the right length. |

**Example:**

```matlab
single = [0 0.5 0.3 0.2];
out = ricemath.hepspectral.compound_poisson_panjer(1.5, single, 3);
fprintf('out = %s\n', mat2str(out, 12));
```

Output:

```text
out = [0.223130160148;0.167347620111;0.163163929609]
```

**Method:** The [Panjer recursion](https://en.wikipedia.org/wiki/Panjer_recursion): `g_0 = exp(mean (p_0 - 1))` and `g_k = (mean / k) * sum over j of j p_j g_(k-j)`.

### `compound_poisson_u`

**In plain words:** Gives the pileup probabilities and an uncertainty for each. Use it when the mean or the single-deposit probabilities have errors.

**Call:** `[out, out_std_dev] = ricemath.hepspectral.compound_poisson_u(mean, single, std_mean, std_single, n)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | real scalar or array | coordinate units | coordinate units value | see Errors |
| `single` | real vector | none | `single` as a real vector | see Errors |
| `std_mean` | real scalar or array | coordinate units | standard uncertainty of `mean` | see Errors |
| `std_single` | real vector | none | one value for each probability, or one for all | see Errors |
| `n` | integer-valued real | count | count value | see Errors |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out_std_dev` is a real column vector (`single` when an input is `single`). `out` is the same as from `compound_poisson`. `out_std_dev[k]` is the standard uncertainty of `out[k]`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: as `compound_poisson`; a standard uncertainty is negative or not finite, or `std_single` has a wrong length (`invalid` or `length`); `out_std_dev` is too short (`length`). | Give a value that follows the limits. |
| `ricemath:hepspectral:length` | See the list: as `compound_poisson`; a standard uncertainty is negative or not finite, or `std_single` has a wrong length (`invalid` or `length`); `out_std_dev` is too short (`length`). | Give an array with the right length. |

**Example:**

```matlab
single = [0 0.5 0.3 0.2];
[out, out_std_dev] = ricemath.hepspectral.compound_poisson_u(1.5, single, 0.1, 0.01, 3);
fprintf('out = %s\n', mat2str(out, 12));
fprintf('out_std_dev = %s\n', mat2str(out_std_dev, 12));
```

Output:

```text
out = [0.223130177372;0.167347627547;0.163163932739]
out_std_dev = [0.0225626428561;0.00697281757471;0.00500685695233]
```

**Method:** First-order propagation with the derivative `mean * g_(k-j)` for a probability `p_j`. For the mean the derivative is the convolution of `single - delta_0` with the result.

### `optimal_filter`

**In plain words:** Builds the best weights to read the height and the arrival time of a pulse in noisy samples. Call it once for each detector channel.

**Call:** `[r, amplitude_weights, time_weights] = ricemath.hepspectral.optimal_filter(pulse, slope, covariance)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pulse` | real vector | none | template of the pulse shape, at least 2 samples, finite | at least 2 samples, finite |
| `slope` | real vector | none | template of its derivative, same length, finite | same length, finite |
| `covariance` | real vector | none | `n * n` entries in row order: a symmetric positive definite matrix | finite matrix |

**Result:** `r` is a struct with the fields `first`, `second`. `amplitude_weights` is a real column vector (`single` when an input is `single`). `time_weights` is a real column vector (`single` when an input is `single`). A pair of variances `(a.C.a, b.C.b)`: the variance of the amplitude estimate and the variance of the amplitude-times-time estimate. The two weight lists hold the filter.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: a template or the covariance is not finite, the covariance is not symmetric positive definite, or the templates are dependent (`invalid`); `pulse` has fewer than 2 samples, lengths differ or a buffer is short (`length`); arithmetic overflows (`overflow`). The weights are unchanged on error. | Give a value that follows the limits. |
| `ricemath:hepspectral:length` | See the list: a template or the covariance is not finite, the covariance is not symmetric positive definite, or the templates are dependent (`invalid`); `pulse` has fewer than 2 samples, lengths differ or a buffer is short (`length`); arithmetic overflows (`overflow`). The weights are unchanged on error. | Give an array with the right length. |
| `ricemath:hepspectral:overflow` | See the list: a template or the covariance is not finite, the covariance is not symmetric positive definite, or the templates are dependent (`invalid`); `pulse` has fewer than 2 samples, lengths differ or a buffer is short (`length`); arithmetic overflows (`overflow`). The weights are unchanged on error. | Use smaller or more moderate values. |

**Example:**

```matlab
cov = diag([1 2 1 2 1]);
[r, amplitude_weights, time_weights] = ricemath.hepspectral.optimal_filter([0.1 0.5 1 0.6 0.2], [0.2 0.6 0 -0.6 -0.2], cov(:)');
fprintf('r.first = %s\n', mat2str(r.first, 12));
fprintf('r.second = %s\n', mat2str(r.second, 12));
fprintf('amplitude_weights = %s\n', mat2str(amplitude_weights, 12));
fprintf('time_weights = %s\n', mat2str(time_weights, 12));
```

Output:

```text
r.first = 0.741115041267
r.second = 2.28229745663
amplitude_weights = [0.0909550277918;0.210544045814;0.741115041267;0.197069226882;0.131379484588]
time_weights = [-0.464881253158;-0.70574364157;-0.0842176183258;0.659423951491;0.43961596766]
```

**Method:** Constrained minimum variance: a [Cholesky](https://en.wikipedia.org/wiki/Cholesky_decomposition) solve gives `C^-1 p` and `C^-1 s`, then a two by two constraint solve gives the weights.

### `apply_filter`

**In plain words:** Reads the height and the arrival time of a pulse from measured samples, with weights that you already have.

**Call:** `[r] = ricemath.hepspectral.apply_filter(samples, amplitude_weights, time_weights)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | real vector | none | measured values, not empty, finite | not empty, finite |
| `amplitude_weights` | real vector | none | `amplitude_weights` as a real vector | see Errors |
| `time_weights` | real vector | none | same length as `samples`, finite | same length as `samples`, finite |

**Result:** `r` is a struct with the fields `first`, `second`. A pair `(a.samples, b.samples)`. With weights from `optimal_filter` these are the amplitude and the amplitude times the time shift.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: an argument is not finite (`invalid` with its name); `samples` is empty or a weight list has another length (`length`); arithmetic overflows (`overflow`). | Give a value that follows the limits. |
| `ricemath:hepspectral:length` | See the list: an argument is not finite (`invalid` with its name); `samples` is empty or a weight list has another length (`length`); arithmetic overflows (`overflow`). | Give an array with the right length. |
| `ricemath:hepspectral:overflow` | See the list: an argument is not finite (`invalid` with its name); `samples` is empty or a weight list has another length (`length`); arithmetic overflows (`overflow`). | Use smaller or more moderate values. |

**Example:**

```matlab
r = ricemath.hepspectral.apply_filter([2 -0.5 1], [1 0 0.5], [0 -1 0.25]);
fprintf('r.first = %s\n', mat2str(r.first, 12));
fprintf('r.second = %s\n', mat2str(r.second, 12));
```

Output:

```text
r.first = 2.5
r.second = 0.75
```

**Method:** Two dot products of the samples with the weights.

### `apply_filter_u`

**In plain words:** Reads the height and the time of a pulse like `apply_filter` and gives the uncertainty of each.

**Call:** `[r] = ricemath.hepspectral.apply_filter_u(samples, amplitude_weights, time_weights, std_dev)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | real vector | none | `samples` as a real vector | see Errors |
| `amplitude_weights` | real vector | none | `amplitude_weights` as a real vector | see Errors |
| `time_weights` | real vector | none | `time_weights` as a real vector | see Errors |
| `std_dev` | real vector | none | one finite, non-negative value, or one for each sample | finite |

**Result:** `r` is a struct with the fields `value` and `std_dev`. Each holds a struct with the fields `first` and `second`. `((amplitude, amplitude_times_time), (amplitude_std, time_std))`. The values have the same bits as from `apply_filter`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | as `apply_filter`, or when `std_dev` is invalid. | Give a value that follows the limits. |

**Example:**

```matlab
r = ricemath.hepspectral.apply_filter_u([2 -0.5 1], [1 0 0.5], [0 -1 0.25], 0.1);
fprintf('r.value.first = %s\n', mat2str(r.value.first, 12));
fprintf('r.value.second = %s\n', mat2str(r.value.second, 12));
fprintf('r.std_dev.first = %s\n', mat2str(r.std_dev.first, 12));
fprintf('r.std_dev.second = %s\n', mat2str(r.std_dev.second, 12));
```

Output:

```text
r.value.first = 2.5
r.value.second = 0.75
r.std_dev.first = 0.111803398875
r.std_dev.second = 0.10307764064
```

**Method:** Each variance is exactly `sum over j of (weight_j * std_dev_j)^2`.

### `smear`

**In plain words:** Blurs a curve that sits on a regular grid with a Gaussian. Use it to see what a detector with limited resolution would measure.

**Call:** `[out] = ricemath.hepspectral.smear(density, step, resolution)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | real vector | none | samples on a grid, not empty, all finite | not empty, finite |
| `step` | real scalar or array | grid units | grid spacing, finite and above 0 | finite and above 0 |
| `resolution` | real scalar or array | grid units | Gauss width in the unit of the grid, finite and not negative | finite and not negative |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out[..density.len()]` holds the blurred samples. Weight that leaves the grid is lost.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: `density`, `step` or `resolution` is not valid (`invalid`); `density` is empty or `out` or `scratch` is too short (`length`); the padded grid has more than 2^30 points (`overflow`). `out` is then unchanged. | Give a value that follows the limits. |
| `ricemath:hepspectral:length` | See the list: `density`, `step` or `resolution` is not valid (`invalid`); `density` is empty or `out` or `scratch` is too short (`length`); the padded grid has more than 2^30 points (`overflow`). `out` is then unchanged. | Give an array with the right length. |
| `ricemath:hepspectral:overflow` | See the list: `density`, `step` or `resolution` is not valid (`invalid`); `density` is empty or `out` or `scratch` is too short (`length`); the padded grid has more than 2^30 points (`overflow`). `out` is then unchanged. | Use smaller or more moderate values. |

**Example:**

```matlab
density = [0.1 0.2 0.4 0.3];
out = ricemath.hepspectral.smear(density, 0.5, 1.0);
fprintf('out = %s\n', mat2str(out, 12));
```

Output:

```text
out = [0.12297543095;0.164206168409;0.179903323997;0.160927359648]
```

**Method:** The code pads the grid with zeros, multiplies the spectrum by `exp(-(k sigma)^2 / 2)` and transforms back.

### `smear_kernel`

**In plain words:** Blurs a curve on a regular grid with a kernel that you give. Use it when the detector response is not a Gaussian.

**Call:** `[out] = ricemath.hepspectral.smear_kernel(density, kernel)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | real vector | none | samples, not empty, finite | not empty, finite |
| `kernel` | real vector | none | odd length, finite, not empty; the middle entry is the weight at distance 0 | odd length, finite, not empty |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out[i]` is the sum over `j` of `kernel[c + i - j] * density[j]`, with `c` the middle index of the kernel.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: `density` or `kernel` is not finite, or `kernel` has an even length (`invalid`); `density` or `kernel` is empty, or `out` or `scratch` is too short (`length`); the padded grid has more than 2^30 points (`overflow`). `out` is then unchanged. | Give a value that follows the limits. |
| `ricemath:hepspectral:length` | See the list: `density` or `kernel` is not finite, or `kernel` has an even length (`invalid`); `density` or `kernel` is empty, or `out` or `scratch` is too short (`length`); the padded grid has more than 2^30 points (`overflow`). `out` is then unchanged. | Give an array with the right length. |
| `ricemath:hepspectral:overflow` | See the list: `density` or `kernel` is not finite, or `kernel` has an even length (`invalid`); `density` or `kernel` is empty, or `out` or `scratch` is too short (`length`); the padded grid has more than 2^30 points (`overflow`). `out` is then unchanged. | Use smaller or more moderate values. |

**Example:**

```matlab
density = [0.1 0.2 0.4 0.3];
out = ricemath.hepspectral.smear_kernel(density, [0.25 0.5 0.25]);
fprintf('out = %s\n', mat2str(out, 12));
```

Output:

```text
out = [0.1;0.225;0.325;0.25]
```

**Method:** Linear [convolution](https://en.wikipedia.org/wiki/Convolution) by the FFT with enough zero padding.

### `smear_u`

**In plain words:** Blurs a curve like `smear` and also tells how uncertain each blurred sample is. Use it when the input samples have errors.

**Call:** `[out, out_std_dev] = ricemath.hepspectral.smear_u(density, std_dev, step, resolution)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | real vector | none | `density` as a real vector | see Errors |
| `std_dev` | real vector | none | one finite, non-negative standard uncertainty for each sample, or one value for all | finite |
| `step` | real scalar or array | grid units | grid units value | see Errors |
| `resolution` | real scalar or array | grid units | grid units value | see Errors |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out_std_dev` is a real column vector (`single` when an input is `single`). `out` has the same bits as the result of `smear`. `out_std_dev[k]` is the standard uncertainty of `out[k]`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: as `smear`, and when `std_dev` has a wrong length or a negative or non-finite value, or `out_std_dev` is too short (`length` or `invalid`). `out` and `out_std_dev` are then unchanged. | Give a value that follows the limits. |
| `ricemath:hepspectral:length` | See the list: as `smear`, and when `std_dev` has a wrong length or a negative or non-finite value, or `out_std_dev` is too short (`length` or `invalid`). `out` and `out_std_dev` are then unchanged. | Give an array with the right length. |

**Example:**

```matlab
density = [0.1 0.2 0.4 0.3];
[out, out_std_dev] = ricemath.hepspectral.smear_u(density, 0.1, 0.5, 1.0);
fprintf('out = %s\n', mat2str(out, 12));
fprintf('out_std_dev = %s\n', mat2str(out_std_dev, 12));
```

Output:

```text
out = [0.12297543095;0.164206168409;0.179903323997;0.160927359648]
out_std_dev = [0.0299344941691;0.0341176187349;0.0341176187349;0.0299344941691]
```

**Method:** The blur is linear, so the uncertainty is exact: the square root of the convolution of the squared kernel with the squared `std_dev`.

### `smear_kernel_u`

**In plain words:** Blurs a curve with your own kernel like `smear_kernel` and tells how uncertain each blurred sample is.

**Call:** `[out, out_std_dev] = ricemath.hepspectral.smear_kernel_u(density, std_dev, kernel)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | real vector | none | `density` as a real vector | see Errors |
| `std_dev` | real vector | none | one finite, non-negative value for each sample, or one for all | finite |
| `kernel` | real vector | none | `kernel` as a real vector | see Errors |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out_std_dev` is a real column vector (`single` when an input is `single`). `out` is the same as from `smear_kernel`. `out_std_dev` holds the standard uncertainty of each output. The kernel itself is exact.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | as `smear_kernel` and `smear_u`. | Give a value that follows the limits. |

**Example:**

```matlab
density = [0.1 0.2 0.4 0.3];
[out, out_std_dev] = ricemath.hepspectral.smear_kernel_u(density, 0.01, [0.25 0.5 0.25]);
fprintf('out = %s\n', mat2str(out, 12));
fprintf('out_std_dev = %s\n', mat2str(out_std_dev, 12));
```

Output:

```text
out = [0.1;0.225;0.325;0.25]
out_std_dev = [0.00559016994375;0.00612372435696;0.00612372435696;0.00559016994375]
```

**Method:** The square root of the convolution of the squared kernel with the squared `std_dev`.

### `transverse_momentum`

**In plain words:** Computes the integral that turns a function of impact distance into a function of transverse momentum, with an error estimate.

**Call:** `[r] = ricemath.hepspectral.transverse_momentum(f, q, step, terms)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | function handle | none | a closure of `b`; it must return finite values and fall off fast enough | finite values and fall off fast enough |
| `q` | real scalar or array | coordinate units | finite and above 0 | finite and above 0 |
| `step` | real scalar or array | grid units | finite and above 0 | finite and above 0 |
| `terms` | integer-valued real | count | a positive number that fits `u32` | see Errors |

**Result:** `r` is a struct with the fields `value`, `error`. An `Inverted`: the integral `integral from 0 to infinity of b f(b) J_0(q b) db` and an error estimate.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: `q`, `step`, `terms` or `f` breaks its rule (`invalid` with the name); a result does not fit (`overflow`). The caller data are not changed. | Give a value that follows the limits. |
| `ricemath:hepspectral:overflow` | See the list: `q`, `step`, `terms` or `f` breaks its rule (`invalid` with the name); a result does not fit (`overflow`). The caller data are not changed. | Use smaller or more moderate values. |

**Example:**

```matlab
r = ricemath.hepspectral.transverse_momentum(@(r) exp(-r), 1, 0.1, 50);
fprintf('r.value = %s\n', mat2str(r.value, 12));
fprintf('r.error = %s\n', mat2str(r.error, 12));
```

Output:

```text
r.value = 0.353553381451
r.error = 0.000414043984212
```

**Method:** Ogata's double exponential rule for the order-zero [Hankel transform](https://en.wikipedia.org/wiki/Hankel_transform).

### `beam_tune`

**In plain words:** Finds how many oscillations per turn a beam makes, from its position on many turns. Use it to measure the tune of a ring.

**Call:** `[r] = ricemath.hepspectral.beam_tune(turns)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `turns` | real vector | none | position readings, one for each turn; at least 4, finite, not all zero | at least 4, finite, not all zero |

**Result:** `r` is one real number (`single` when an input is `single`). The tune, in oscillations per turn, from 0 to 0.5.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | `turns` has fewer than four samples, a sample is not finite, all samples are zero, the windowed signal is zero or the length is above `u32` (`invalid` naming `turns`); `work` is too short (name `work`). | Give a value that follows the limits. |

**Example:**

```matlab
turns = [0.1 0.9 -0.4 0.3 -0.8 0.5 0.2 -0.7 0.6 -0.1 -0.3 0.8 0.4 -0.6 0.7 0];
r = ricemath.hepspectral.beam_tune(turns);
fprintf('r = %s\n', mat2str(r, 12));
```

Output:

```text
r = 0.348194493919
```

**Method:** The largest [Hann-windowed](https://en.wikipedia.org/wiki/Hann_function) Fourier line, found on a half-bin grid and then refined by a safeguarded [Newton](https://en.wikipedia.org/wiki/Newton%27s_method) search.

### `beam_tune_u`

**In plain words:** Finds the beam tune like `beam_tune` and gives its uncertainty. Use it when each turn reading has an error.

**Call:** `[r] = ricemath.hepspectral.beam_tune_u(turns, std_dev)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `turns` | real vector | none | `turns` as a real vector | see Errors |
| `std_dev` | real vector | none | one finite, non-negative value, or one for each turn | finite |

**Result:** `r` is a struct with the fields `first`, `second`. A pair `(tune, uncertainty)`. The tune has the same bits as from `beam_tune`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | as `beam_tune`, when `std_dev` is invalid, or on overflow. A peak on the boundary, or without negative curvature, names `turns`. | Give a value that follows the limits. |

**Example:**

```matlab
turns = [0.1 0.9 -0.4 0.3 -0.8 0.5 0.2 -0.7 0.6 -0.1 -0.3 0.8 0.4 -0.6 0.7 0];
r = ricemath.hepspectral.beam_tune_u(turns, 0.1);
fprintf('r.first = %s\n', mat2str(r.first, 12));
fprintf('r.second = %s\n', mat2str(r.second, 12));
```

Output:

```text
r.first = 0.348194493919
r.second = 0.00382444424744
```

**Method:** The derivative of the peak: `df/dx_j = -(d²P/df dx_j) / (d²P/df²)`, where `P` is the windowed power.

### `wiener_deconvolve`

**In plain words:** Removes a known detector response from a measured waveform and keeps the noise from growing. Use it to recover the signal before the detector blurred it.

**Call:** `[out] = ricemath.hepspectral.wiener_deconvolve(data, response, noise_power, signal_power)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real vector | none | measured samples, not empty, finite | not empty, finite |
| `response` | real vector | none | the impulse response of the detector, same length, finite | same length, finite |
| `noise_power` | real vector | none | power of the noise at each frequency, same length, not negative | same length, not negative |
| `signal_power` | real vector | none | power of the signal at each frequency, same length, above 0 | same length, above 0 |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out[..n]` holds the real part of the filtered waveform.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | See the list: a value is not finite, `noise_power` is negative, `signal_power` is not positive, or `response` makes a gain denominator zero (`invalid`); `data` is empty, input lengths differ or a buffer is short (`length`); arithmetic overflows (`overflow`). `out` is unchanged on error. | Give a value that follows the limits. |
| `ricemath:hepspectral:length` | See the list: a value is not finite, `noise_power` is negative, `signal_power` is not positive, or `response` makes a gain denominator zero (`invalid`); `data` is empty, input lengths differ or a buffer is short (`length`); arithmetic overflows (`overflow`). `out` is unchanged on error. | Give an array with the right length. |
| `ricemath:hepspectral:overflow` | See the list: a value is not finite, `noise_power` is negative, `signal_power` is not positive, or `response` makes a gain denominator zero (`invalid`); `data` is empty, input lengths differ or a buffer is short (`length`); arithmetic overflows (`overflow`). `out` is unchanged on error. | Use smaller or more moderate values. |

**Example:**

```matlab
w1 = [0.1 0.1 0.1 0.1];
w2 = [1 1 1 1];
out = ricemath.hepspectral.wiener_deconvolve([1 2 3 4], [1 0.5 0 0], w1, w2);
fprintf('out = %s\n', mat2str(out, 12));
```

Output:

```text
out = [-0.229652144546;1.93966002477;1.99257007768;2.68040076551]
```

**Method:** The Wiener gain `conj(H) / (|H|^2 + noise_power / signal_power)` applied in the Fourier domain, where `H` is the DFT of `response`.

### `wiener_deconvolve_u`

**In plain words:** Removes a known detector response like `wiener_deconvolve` and also tells how uncertain each output sample is.

**Call:** `[out, out_std_dev] = ricemath.hepspectral.wiener_deconvolve_u(data, response, noise_power, signal_power, std_dev)`. One extra output `err` gives the error form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real vector | none | `data` as a real vector | see Errors |
| `response` | real vector | none | `response` as a real vector | see Errors |
| `noise_power` | real vector | none | `noise_power` as a real vector | see Errors |
| `signal_power` | real vector | none | `signal_power` as a real vector | see Errors |
| `std_dev` | real vector | none | one finite, non-negative value, or one for each sample | finite |

**Result:** `out` is a real column vector (`single` when an input is `single`). `out_std_dev` is a real column vector (`single` when an input is `single`). `out` has the same bits as from `wiener_deconvolve`. `out_std_dev` holds the standard uncertainty of each sample.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:hepspectral:invalid` | as `wiener_deconvolve`; `std_dev` is invalid or `out_std_dev` is too short. Input errors leave both outputs unchanged. | Give a value that follows the limits. |

**Example:**

```matlab
w1 = [0.1 0.1 0.1 0.1];
w2 = [1 1 1 1];
[out, out_std_dev] = ricemath.hepspectral.wiener_deconvolve_u([1 2 3 4], [1 0.5 0 0], w1, w2, 0.1);
fprintf('out = %s\n', mat2str(out, 12));
fprintf('out_std_dev = %s\n', mat2str(out_std_dev, 12));
```

Output:

```text
out = [-0.229652144546;1.93966002477;1.99257007768;2.68040076551]
out_std_dev = [0.0977238790272;0.0977238790272;0.0977238790272;0.0977238790272]
```

**Method:** The output variance is the circular convolution of `g*g` and `std_dev^2`, where `g` is the real impulse response of the filter.

### `version`

**In plain words:** Gives the version text of the library. It equals the version of `Cargo.toml`.

**Call:** `r = ricemath.hepspectral.version()`

**Inputs:**

None.

**Result:** `r` is a character vector. The version text, for example `0.1.0`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| none | The call cannot fail. | none |
**Example:**

```matlab
r = ricemath.hepspectral.version();
fprintf('r = %s\n', r);
```

Output:

```text
r = 0.1.0
```

**Method:** The text comes from the C library.

### `functions`

**In plain words:** Gives the names of all bound functions as a cell array of character vectors.

**Call:** `names = ricemath.hepspectral.functions()`

**Inputs:**

None.

**Result:** `count` is one real number (`single` when an input is `single`). The names, one per bound function.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| none | The call cannot fail. | none |
**Example:**

```matlab
names = ricemath.hepspectral.functions();
count = numel(names);
fprintf('count = %s\n', mat2str(count, 12));
```

Output:

```text
count = 58
```

**Method:** The names come from the table of the gateway.

## Errors

A call has two forms. With as many outputs as the function has values, a C status throws an error. The identifier is `ricemath:hepspectral:<kind>`. With one output more, the last output is `err`. A C status then does not throw: the value outputs are `[]` and `err` is a struct with the fields `status`, `kind_name`, `message`, `name` and `reason`. On success `err` is `[]`.

| Identifier | Status | Cause | Fix |
|---|---|---|---|
| `ricemath:hepspectral:invalid` | 1 | An argument breaks its rule, or it is not a real numeric array. | Read the limits of the function. |
| `ricemath:hepspectral:length` | 2 | An array is empty or its length is wrong. | Check the length. |
| `ricemath:hepspectral:overflow` | 3 | A result does not fit. | Use smaller values. |
| `ricemath:hepspectral:null` | 4 | The gateway passed a null pointer. | Report it as a fault. |
| `ricemath:hepspectral:internal` | 5 | An internal check failed. | Report it as a fault. |

An error in a function handle that you give reaches you unchanged after the C call. It always throws.

## Number types

Inputs are real `double`, `single`, integer or logical arrays. A `single` input calls the `_f32` export and gives `single` results. Complex input is refused with `ricemath:hepspectral:invalid`.

## Accuracy

Each number comes from the Rust core through the C library. The Octave tests compare the bits of results with the fixture files of the Rust core. The results are bit-identical.

## Release notes

The MATLAB and Octave functions are done: every C export, the two error forms, the fixture replay, this page and the Octave package.

## Help

Type `help ricemath.hepspectral.<name>` in Octave or MATLAB. The help text names the C export and the errors.

## Technical notes

**Bits.** A result has the bits that the C library gives. The tests in `matlab/tests/` compare them as `uint64` or `uint32` words.

**Lint and tests.** `tools/gate.sh` checks that `matlab/generated/` matches the C header, runs `mh_style`, `mh_lint` and `mh_metric --ci` on `matlab/`, compiles `matlab/src/mex_core.c` with strict C warnings, builds the MEX file with `mkoctfile --mex`, and runs every `matlab/tests/test_*.m` with `matlab/tests/run_tests.m`. A lint exception is written as `% mh:ignore_style(<rule>) -- <reason>`. `test_docs.m` keeps the output of this page equal to the output of `matlab/examples/example.m`. `test_pkg.m` builds the package and installs it in a temporary folder.

**MATLAB.** The gate does not run `mex` or `checkcode`: it has no MATLAB licence.

### `thrust`

**In plain words:** Gives the thrust of an event, with its axis, the major and the minor.

**Call:** `r = ricemath.hepspectral.thrust(momenta)`. One extra output `err` gives the error form.

**Inputs:** `momenta` is a real vector of `px, py, pz` for each particle, in one momentum unit. At least one particle. Every value is finite.

**Result:** A column of 12 numbers: the thrust, its axis (3), the major, its axis (3), the minor, its axis (3). A `single` input gives `single`.

**Errors:** `ricemath:hepspectral:length` when the count of values is not a multiple of 3 or is 0. `ricemath:hepspectral:domain` when a value is not finite.

**Example:**

```matlab
m = [1 0 0 -1 0 0 0 0.5 0 0 -0.5 0];
r = ricemath.hepspectral.thrust(m);
fprintf('thrust = %s\n', mat2str(r(1), 12));
```

Output:

```text
thrust = 0.7453559925
```

### `thrust_u`

**In plain words:** Gives the thrust as `thrust` does, with its uncertainty.

**Call:** `[r, u] = ricemath.hepspectral.thrust_u(momenta, std_dev)`. One extra output `err` gives the error form.

**Inputs:** `momenta` is a real vector of `px, py, pz` for each particle, in one momentum unit. At least one particle. Every value is finite.

**Result:** `r` as for `thrust`. `u` has 1 number: the uncertainty of the thrust. `std_dev` has the length of `momenta`, each value finite and not negative.

**Errors:** `ricemath:hepspectral:length` when the count of values is not a multiple of 3 or is 0. `ricemath:hepspectral:domain` when a value is not finite.

**Example:**

```matlab
m = [1 0 0 -1 0 0 0 0.5 0 0 -0.5 0];
[r, u] = ricemath.hepspectral.thrust_u(m, 0.01 * ones(1, 12));
fprintf('u = %s\n', mat2str(u, 12));
```

Output:

```text
u = 0.00496903995
```

### `sphericity`

**In plain words:** Gives the sphericity and the aplanarity of an event, with the tensor eigenvalues and axes.

**Call:** `r = ricemath.hepspectral.sphericity(momenta)`. One extra output `err` gives the error form.

**Inputs:** `momenta` is a real vector of `px, py, pz` for each particle, in one momentum unit. At least one particle. Every value is finite.

**Result:** A column of 5 numbers. The first is the sphericity.

**Errors:** `ricemath:hepspectral:length` when the count of values is not a multiple of 3 or is 0. `ricemath:hepspectral:domain` when a value is not finite.

**Example:**

```matlab
m = [1 0 0 -1 0 0 0 0.5 0 0 -0.5 0];
r = ricemath.hepspectral.sphericity(m);
fprintf('sphericity = %s\n', mat2str(r(1), 12));
```

Output:

```text
sphericity = 0.3
```

### `sphericity_u`

**In plain words:** Gives the sphericity as `sphericity` does, with uncertainties.

**Call:** `[r, u] = ricemath.hepspectral.sphericity_u(momenta, std_dev)`. One extra output `err` gives the error form.

**Inputs:** `momenta` is a real vector of `px, py, pz` for each particle, in one momentum unit. At least one particle. Every value is finite.

**Result:** `r` as for `sphericity`. `u` has 2 numbers. `std_dev` has the length of `momenta`.

**Errors:** `ricemath:hepspectral:length` when the count of values is not a multiple of 3 or is 0. `ricemath:hepspectral:domain` when a value is not finite.

**Example:**

```matlab
m = [1 0 0 -1 0 0 0 0.5 0 0 -0.5 0];
[r, u] = ricemath.hepspectral.sphericity_u(m, 0.01 * ones(1, 12));
fprintf('%d\n', numel(u));
```

Output:

```text
2
```

### `linear_tensor`

**In plain words:** Gives the linear sphericity tensor values of an event.

**Call:** `r = ricemath.hepspectral.linear_tensor(momenta)`. One extra output `err` gives the error form.

**Inputs:** `momenta` is a real vector of `px, py, pz` for each particle, in one momentum unit. At least one particle. Every value is finite.

**Result:** A column of 5 numbers. The first is the linear sphericity.

**Errors:** `ricemath:hepspectral:length` when the count of values is not a multiple of 3 or is 0. `ricemath:hepspectral:domain` when a value is not finite.

**Example:**

```matlab
m = [1 0 0 -1 0 0 0 0.5 0 0 -0.5 0];
r = ricemath.hepspectral.linear_tensor(m);
fprintf('linear = %s\n', mat2str(r(1), 12));
```

Output:

```text
linear = 0.666666666667
```

### `linear_tensor_u`

**In plain words:** Gives the linear tensor as `linear_tensor` does, with uncertainties.

**Call:** `[r, u] = ricemath.hepspectral.linear_tensor_u(momenta, std_dev)`. One extra output `err` gives the error form.

**Inputs:** `momenta` is a real vector of `px, py, pz` for each particle, in one momentum unit. At least one particle. Every value is finite.

**Result:** `r` as for `linear_tensor`. `u` has 2 numbers.

**Errors:** `ricemath:hepspectral:length` when the count of values is not a multiple of 3 or is 0. `ricemath:hepspectral:domain` when a value is not finite.

**Example:**

```matlab
m = [1 0 0 -1 0 0 0 0.5 0 0 -0.5 0];
[r, u] = ricemath.hepspectral.linear_tensor_u(m, 0.01 * ones(1, 12));
fprintf('%d\n', numel(u));
```

Output:

```text
2
```

### `event_isotropy`

**In plain words:** Gives the distance, in radians, between an event and a uniform sphere of momentum.

**Call:** `r = ricemath.hepspectral.event_isotropy(momenta, ring_points)`. One extra output `err` gives the error form.

**Inputs:** `momenta` is a real vector of `px, py, pz` for each particle, in one momentum unit. At least one particle. Every value is finite.

**Result:** One real number: the distance in radians. `ring_points` is an integer of at least 1.

**Errors:** `ricemath:hepspectral:length` when the count of values is not a multiple of 3 or is 0. `ricemath:hepspectral:domain` when a value is not finite. `ricemath:hepspectral:overflow` when the work size is too large.

**Example:**

```matlab
m = [1 0 0 -1 0 0 0 0.5 0 0 -0.5 0];
r = ricemath.hepspectral.event_isotropy(m, 64);
fprintf('d = %s\n', mat2str(r, 12));
```

Output:

```text
d = 0.43565054376
```

### `event_isotropy_work_len`

**In plain words:** Tells you how long the work buffer of `event_isotropy` must be.

**Call:** `r = ricemath.hepspectral.event_isotropy_work_len(particles)`. One extra output `err` gives the error form.

**Inputs:** `momenta` is a real vector of `px, py, pz` for each particle, in one momentum unit. At least one particle. Every value is finite.

**Result:** One real number: two times `particles`.

**Errors:** `ricemath:hepspectral:length` when the count of values is not a multiple of 3 or is 0. `ricemath:hepspectral:domain` when a value is not finite.

**Example:**

```matlab
r = ricemath.hepspectral.event_isotropy_work_len(4);
fprintf('r = %d\n', r);
```

Output:

```text
r = 8
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
