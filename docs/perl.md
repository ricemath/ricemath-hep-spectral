# Perl binding: Math::RiceMath::HepSpectral

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#vb)

This page tells you how to call the hep-spectral functions from Perl.
The functions compute energy-loss curves, Fox-Wolfram moments, compound Poisson
distributions, optimal filters, jet image filters, smearing, beam tune and
Wiener deconvolution. The module `Math::RiceMath::HepSpectral` calls the C
library of this repository. Each function has a twin with the suffix `_f32`
that uses 32-bit `float` numbers.

## Install

The module is not on CPAN. Use it from the repository.

1. Build the C library: `cargo build --release -p ricemath-hep-spectral-capi`.
2. Install `FFI::Platypus` (version 2.00 or later). This is the only run-time dependency.
3. Put `perl/lib` in `@INC`: `perl -Iperl/lib your_script.pl`.

The module looks for `target/release/libricemath_hep_spectral_capi.so`. To use
another file, set the environment variable `RICEMATH_HEP_SPECTRAL_LIB` to its path.
If the file is missing, the call throws `Math::RiceMath::HepSpectral::Error::LibraryNotFound`.

## Quick start

```perl
use strict;
use warnings;
use Math::RiceMath::HepSpectral qw(langaus_mode);

my $mode = langaus_mode( { location => 0, width => 1, sigma => 0.5 } );
printf "mode: %.6f\n", $mode;

# An error is an object. Catch it with eval.
if ( !eval { langaus_mode( { location => 0, width => -1, sigma => 0 } ); 1 } ) {
    printf "error: %s, field %s\n", $@->kind_name, $@->field;
}
```

The first call prints `mode: -0.102789`. The second call prints `error: invalid, field width`.

## Functions

| Function | Float twin | Short description |
| --- | --- | --- |
| [`langaus_pdf`](#langaus_pdf) | `langaus_pdf_f32` | Returns the Landau-Gauss density at `x` (a number). |
| [`langaus_cdf`](#langaus_cdf) | `langaus_cdf_f32` | Returns the Landau-Gauss distribution at `x`. |
| [`langaus_pdf_u`](#langaus_pdf_u) | `langaus_pdf_u_f32` | Returns the density with its standard uncertainty. |
| [`langaus_cdf_u`](#langaus_cdf_u) | `langaus_cdf_u_f32` | Returns the distribution with its standard uncertainty, as `langaus_pdf_u`. |
| [`langaus_mode`](#langaus_mode) | `langaus_mode_f32` | Returns the coordinate of the density maximum. |
| [`fox_wolfram`](#fox_wolfram) | `fox_wolfram_f32` | Returns the normalized Fox-Wolfram moments. |
| [`density_at`](#density_at) | `density_at_f32` | Returns the density at `x` by Fourier inversion. |
| [`distribution_at`](#distribution_at) | `distribution_at_f32` | Returns the distribution at `x`, as `density_at`. |
| [`compound_poisson_scratch_len`](#compound_poisson_scratch_len) | `compound_poisson_scratch_len_f32` | Returns the number of scratch elements that `compound_poisson` needs. |
| [`compound_poisson`](#compound_poisson) | `compound_poisson_f32` | Returns the compound Poisson distribution by FFT. |
| [`compound_poisson_panjer`](#compound_poisson_panjer) | `compound_poisson_panjer_f32` | Returns the compound Poisson distribution by the Panjer recursion. |
| [`compound_poisson_u`](#compound_poisson_u) | `compound_poisson_u_f32` | Returns as `compound_poisson` with standard uncertainties. |
| [`optimal_filter`](#optimal_filter) | `optimal_filter_f32` | Returns the optimal filter weights. |
| [`jet_image_filter`](#jet_image_filter) | `jet_image_filter_f32` | Filters a jet image with a kernel. |
| [`jet_image_filter_u`](#jet_image_filter_u) | `jet_image_filter_u_f32` | Filters as `jet_image_filter` with standard uncertainties. |
| [`fox_wolfram_u`](#fox_wolfram_u) | `fox_wolfram_u_f32` | Returns the Fox-Wolfram moments with standard uncertainties. |
| [`smear_scratch_len`](#smear_scratch_len) | `smear_scratch_len_f32` | Returns the number of scratch elements that `smear` needs. |
| [`smear_kernel_scratch_len`](#smear_kernel_scratch_len) | `smear_kernel_scratch_len_f32` | Returns the number of scratch elements that `smear_kernel` needs. |
| [`smear`](#smear) | `smear_f32` | Smears a density with a Gaussian resolution. |
| [`smear_kernel`](#smear_kernel) | `smear_kernel_f32` | Smears a density with a kernel. |
| [`smear_u`](#smear_u) | `smear_u_f32` | Smears as `smear` with standard uncertainties. |
| [`smear_kernel_u`](#smear_kernel_u) | `smear_kernel_u_f32` | Smears as `smear_kernel` with standard uncertainties. |
| [`transverse_momentum`](#transverse_momentum) | `transverse_momentum_f32` | Returns the transverse momentum transform at `q`. |
| [`beam_tune`](#beam_tune) | `beam_tune_f32` | Returns the beam tune from turn-by-turn samples. |
| [`beam_tune_u`](#beam_tune_u) | `beam_tune_u_f32` | Returns the beam tune with its uncertainty, as a hash ref with `first` and `second`. |
| [`wiener_deconvolve`](#wiener_deconvolve) | `wiener_deconvolve_f32` | Returns the Wiener deconvolution of `data`. |
| [`wiener_deconvolve_u`](#wiener_deconvolve_u) | `wiener_deconvolve_u_f32` | Deconvolves as `wiener_deconvolve` with standard uncertainties. |
| [`apply_filter`](#apply_filter) | `apply_filter_f32` | Returns the amplitude and the time shift of `samples`, as a hash ref with `first` and `second`. |
| [`apply_filter_u`](#apply_filter_u) | `apply_filter_u_f32` | Returns as `apply_filter` with uncertainties. |

### `langaus_pdf`

**In plain words:** Returns the Landau-Gauss density at `x` (a number). `parameters` is a hash ref with `location`, `width` and `sigma`.

**Call:** `langaus_pdf( $x, $parameters )`. The 32-bit form is `langaus_pdf_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | any | The argument `x`. | A finite real number. |
| `parameters` | hash ref | unit of x | The argument `parameters`. | Keys `location`, `width`, `sigma`. |

**Result:** A number.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** See the example at the end of this page.

**Method:** The function calls the C function `rm_hepspectral_langaus_pdf`. The Rust core does the numeric work.

### `langaus_cdf`

**In plain words:** Returns the Landau-Gauss distribution at `x`.

**Call:** `langaus_cdf( $x, $parameters )`. The 32-bit form is `langaus_cdf_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | any | The argument `x`. | A finite real number. |
| `parameters` | hash ref | unit of x | The argument `parameters`. | Keys `location`, `width`, `sigma`. |

**Result:** A number.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_langaus_cdf`. The Rust core does the numeric work.

### `langaus_pdf_u`

**In plain words:** Returns the density with its standard uncertainty. `std_dev` is a hash ref like `parameters`. It returns a hash ref with `first` (value) and `second` (uncertainty).

**Call:** `langaus_pdf_u( $x, $parameters, $std_dev )`. The 32-bit form is `langaus_pdf_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | any | The argument `x`. | A finite real number. |
| `parameters` | hash ref | unit of x | The argument `parameters`. | Keys `location`, `width`, `sigma`. |
| `std_dev` | hash ref | unit of x | The argument `std_dev`. | Keys `location`, `width`, `sigma`. |

**Result:** A hash ref with `first` and `second`.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_langaus_pdf_u`. The Rust core does the numeric work.

### `langaus_cdf_u`

**In plain words:** Returns the distribution with its standard uncertainty, as `langaus_pdf_u`.

**Call:** `langaus_cdf_u( $x, $parameters, $std_dev )`. The 32-bit form is `langaus_cdf_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | any | The argument `x`. | A finite real number. |
| `parameters` | hash ref | unit of x | The argument `parameters`. | Keys `location`, `width`, `sigma`. |
| `std_dev` | hash ref | unit of x | The argument `std_dev`. | Keys `location`, `width`, `sigma`. |

**Result:** A hash ref with `first` and `second`.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_langaus_cdf_u`. The Rust core does the numeric work.

### `langaus_mode`

**In plain words:** Returns the coordinate of the density maximum.

**Call:** `langaus_mode( $parameters )`. The 32-bit form is `langaus_mode_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `parameters` | hash ref | unit of x | The argument `parameters`. | Keys `location`, `width`, `sigma`. |

**Result:** A number.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** See the example at the end of this page.

**Method:** The function calls the C function `rm_hepspectral_langaus_mode`. The Rust core does the numeric work.

### `fox_wolfram`

**In plain words:** Returns the normalized Fox-Wolfram moments. `momenta` is an array ref of `[px, py, pz]` triples. `out` is an array ref that the call fills in place; its length is the number of moments. It returns `out`.

**Call:** `fox_wolfram( $momenta, $out )`. The 32-bit form is `fox_wolfram_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `momenta` | array ref | as the data | The argument `momenta`. | A list of `[x, y, z]` triples. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** See the example at the end of this page.

**Method:** The function calls the C function `rm_hepspectral_fox_wolfram`. The Rust core does the numeric work.

### `density_at`

**In plain words:** Returns the density at `x` by Fourier inversion. `phi` is a code ref: it takes `t` and returns the list `(re, im)` of the characteristic function. `limits` is a hash ref with `tolerance`, `t_max` and `max_panels`. It returns a hash ref with `value` and `error`. When `phi` dies, the exception is thrown again after the C call.

**Call:** `density_at( $phi, $x, $limits )`. The 32-bit form is `density_at_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phi` | code ref | none | The argument `phi`. | Takes `t`, returns the list `(re, im)`. |
| `x` | number | any | The argument `x`. | A finite real number. |
| `limits` | hash ref | none | The argument `limits`. | Keys `tolerance`, `t_max`, `max_panels`. |

**Result:** A hash ref with `value` and `error`.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_density_at`. The Rust core does the numeric work.

### `distribution_at`

**In plain words:** Returns the distribution at `x`, as `density_at`.

**Call:** `distribution_at( $phi, $x, $limits )`. The 32-bit form is `distribution_at_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phi` | code ref | none | The argument `phi`. | Takes `t`, returns the list `(re, im)`. |
| `x` | number | any | The argument `x`. | A finite real number. |
| `limits` | hash ref | none | The argument `limits`. | Keys `tolerance`, `t_max`, `max_panels`. |

**Result:** A hash ref with `value` and `error`.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_distribution_at`. The Rust core does the numeric work.

### `compound_poisson_scratch_len`

**In plain words:** Returns the number of scratch elements that `compound_poisson` needs.

**Call:** `compound_poisson_scratch_len( $n, $single_len )`. The 32-bit form is `compound_poisson_scratch_len_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | count | The argument `n`. | A whole number, 0 or more. |
| `single_len` | integer | count | The argument `single_len`. | A whole number, 0 or more. |

**Result:** A whole number.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** See the example at the end of this page.

**Method:** The function calls the C function `rm_hepspectral_compound_poisson_scratch_len`. The Rust core does the numeric work.

### `compound_poisson`

**In plain words:** Returns the compound Poisson distribution by FFT. `single`, `out` and `scratch` are array refs; the call fills `out` in place and returns it.

**Call:** `compound_poisson( $mean, $single, $out, $scratch )`. The 32-bit form is `compound_poisson_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mean` | number | any | The argument `mean`. | A finite real number. |
| `single` | array ref | as the data | The argument `single`. | A list of numbers. The call does not change it. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |
| `scratch` | array ref | as the data | The argument `scratch`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_compound_poisson`. The Rust core does the numeric work.

### `compound_poisson_panjer`

**In plain words:** Returns the compound Poisson distribution by the Panjer recursion. The call fills `out` in place and returns it.

**Call:** `compound_poisson_panjer( $mean, $single, $out )`. The 32-bit form is `compound_poisson_panjer_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mean` | number | any | The argument `mean`. | A finite real number. |
| `single` | array ref | as the data | The argument `single`. | A list of numbers. The call does not change it. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_compound_poisson_panjer`. The Rust core does the numeric work.

### `compound_poisson_u`

**In plain words:** Returns as `compound_poisson` with standard uncertainties. The call fills `out` and `out_std_dev` in place.

**Call:** `compound_poisson_u( $mean, $single, $std_mean, $std_single, $out, $out_std_dev, $scratch )`. The 32-bit form is `compound_poisson_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mean` | number | any | The argument `mean`. | A finite real number. |
| `single` | array ref | as the data | The argument `single`. | A list of numbers. The call does not change it. |
| `std_mean` | number | any | The argument `std_mean`. | A finite real number. |
| `std_single` | array ref | as the data | The argument `std_single`. | A list of numbers. The call does not change it. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |
| `out_std_dev` | array ref | as the data | The argument `out_std_dev`. | The call fills it in place. Its length sets the size. |
| `scratch` | array ref | as the data | The argument `scratch`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_compound_poisson_u`. The Rust core does the numeric work.

### `optimal_filter`

**In plain words:** Returns the optimal filter weights. The call fills `amplitude_weights` and `time_weights` in place and returns a hash ref with `first` and `second`.

**Call:** `optimal_filter( $pulse, $slope, $covariance, $amplitude_weights, $time_weights, $work )`. The 32-bit form is `optimal_filter_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pulse` | array ref | as the data | The argument `pulse`. | A list of numbers. The call does not change it. |
| `slope` | array ref | as the data | The argument `slope`. | A list of numbers. The call does not change it. |
| `covariance` | array ref | as the data | The argument `covariance`. | A list of numbers. The call does not change it. |
| `amplitude_weights` | array ref | as the data | The argument `amplitude_weights`. | The call fills it in place. Its length sets the size. |
| `time_weights` | array ref | as the data | The argument `time_weights`. | The call fills it in place. Its length sets the size. |
| `work` | array ref | as the data | The argument `work`. | The call fills it in place. Its length sets the size. |

**Result:** A hash ref with `first` and `second`.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_optimal_filter`. The Rust core does the numeric work.

### `jet_image_filter`

**In plain words:** Filters a jet image with a kernel. `shape` and `kernel_shape` are array refs `[rows, cols]`. The call fills `out` in place and returns it.

**Call:** `jet_image_filter( $image, $shape, $kernel, $kernel_shape, $out, $scratch )`. The 32-bit form is `jet_image_filter_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `image` | array ref | as the data | The argument `image`. | A list of numbers. The call does not change it. |
| `shape` | array ref | cells | The argument `shape`. | Two numbers `[rows, cols]`. |
| `kernel` | array ref | as the data | The argument `kernel`. | A list of numbers. The call does not change it. |
| `kernel_shape` | array ref | cells | The argument `kernel_shape`. | Two numbers `[rows, cols]`. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |
| `scratch` | array ref | as the data | The argument `scratch`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_jet_image_filter`. The Rust core does the numeric work.

### `jet_image_filter_u`

**In plain words:** Filters as `jet_image_filter` with standard uncertainties. The call fills `out` and `out_std_dev` in place.

**Call:** `jet_image_filter_u( $image, $std_dev, $shape, $kernel, $kernel_shape, $out, $out_std_dev, $scratch )`. The 32-bit form is `jet_image_filter_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `image` | array ref | as the data | The argument `image`. | A list of numbers. The call does not change it. |
| `std_dev` | array ref | as the data | The argument `std_dev`. | A list of numbers. The call does not change it. |
| `shape` | array ref | cells | The argument `shape`. | Two numbers `[rows, cols]`. |
| `kernel` | array ref | as the data | The argument `kernel`. | A list of numbers. The call does not change it. |
| `kernel_shape` | array ref | cells | The argument `kernel_shape`. | Two numbers `[rows, cols]`. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |
| `out_std_dev` | array ref | as the data | The argument `out_std_dev`. | The call fills it in place. Its length sets the size. |
| `scratch` | array ref | as the data | The argument `scratch`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_jet_image_filter_u`. The Rust core does the numeric work.

### `fox_wolfram_u`

**In plain words:** Returns the Fox-Wolfram moments with standard uncertainties. The call fills `out` and `out_std_dev` in place.

**Call:** `fox_wolfram_u( $momenta, $std_dev, $out, $out_std_dev )`. The 32-bit form is `fox_wolfram_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `momenta` | array ref | as the data | The argument `momenta`. | A list of `[x, y, z]` triples. |
| `std_dev` | array ref | as the data | The argument `std_dev`. | A list of `[x, y, z]` triples. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |
| `out_std_dev` | array ref | as the data | The argument `out_std_dev`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_fox_wolfram_u`. The Rust core does the numeric work.

### `smear_scratch_len`

**In plain words:** Returns the number of scratch elements that `smear` needs.

**Call:** `smear_scratch_len( $n, $step, $resolution )`. The 32-bit form is `smear_scratch_len_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | count | The argument `n`. | A whole number, 0 or more. |
| `step` | number | any | The argument `step`. | A finite real number. |
| `resolution` | number | any | The argument `resolution`. | A finite real number. |

**Result:** A whole number.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_smear_scratch_len`. The Rust core does the numeric work.

### `smear_kernel_scratch_len`

**In plain words:** Returns the number of scratch elements that `smear_kernel` needs.

**Call:** `smear_kernel_scratch_len( $n, $kernel_len )`. The 32-bit form is `smear_kernel_scratch_len_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | count | The argument `n`. | A whole number, 0 or more. |
| `kernel_len` | integer | count | The argument `kernel_len`. | A whole number, 0 or more. |

**Result:** A whole number.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_smear_kernel_scratch_len`. The Rust core does the numeric work.

### `smear`

**In plain words:** Smears a density with a Gaussian resolution. The call fills `out` in place and returns it.

**Call:** `smear( $density, $step, $resolution, $out, $scratch )`. The 32-bit form is `smear_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `density` | array ref | as the data | The argument `density`. | A list of numbers. The call does not change it. |
| `step` | number | any | The argument `step`. | A finite real number. |
| `resolution` | number | any | The argument `resolution`. | A finite real number. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |
| `scratch` | array ref | as the data | The argument `scratch`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_smear`. The Rust core does the numeric work.

### `smear_kernel`

**In plain words:** Smears a density with a kernel. The call fills `out` in place and returns it.

**Call:** `smear_kernel( $density, $kernel, $out, $scratch )`. The 32-bit form is `smear_kernel_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `density` | array ref | as the data | The argument `density`. | A list of numbers. The call does not change it. |
| `kernel` | array ref | as the data | The argument `kernel`. | A list of numbers. The call does not change it. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |
| `scratch` | array ref | as the data | The argument `scratch`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_smear_kernel`. The Rust core does the numeric work.

### `smear_u`

**In plain words:** Smears as `smear` with standard uncertainties. The call fills `out` and `out_std_dev`.

**Call:** `smear_u( $density, $std_dev, $step, $resolution, $out, $out_std_dev, $scratch )`. The 32-bit form is `smear_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `density` | array ref | as the data | The argument `density`. | A list of numbers. The call does not change it. |
| `std_dev` | array ref | as the data | The argument `std_dev`. | A list of numbers. The call does not change it. |
| `step` | number | any | The argument `step`. | A finite real number. |
| `resolution` | number | any | The argument `resolution`. | A finite real number. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |
| `out_std_dev` | array ref | as the data | The argument `out_std_dev`. | The call fills it in place. Its length sets the size. |
| `scratch` | array ref | as the data | The argument `scratch`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_smear_u`. The Rust core does the numeric work.

### `smear_kernel_u`

**In plain words:** Smears as `smear_kernel` with standard uncertainties. The call fills `out` and `out_std_dev`.

**Call:** `smear_kernel_u( $density, $std_dev, $kernel, $out, $out_std_dev, $scratch )`. The 32-bit form is `smear_kernel_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `density` | array ref | as the data | The argument `density`. | A list of numbers. The call does not change it. |
| `std_dev` | array ref | as the data | The argument `std_dev`. | A list of numbers. The call does not change it. |
| `kernel` | array ref | as the data | The argument `kernel`. | A list of numbers. The call does not change it. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |
| `out_std_dev` | array ref | as the data | The argument `out_std_dev`. | The call fills it in place. Its length sets the size. |
| `scratch` | array ref | as the data | The argument `scratch`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_smear_kernel_u`. The Rust core does the numeric work.

### `transverse_momentum`

**In plain words:** Returns the transverse momentum transform at `q`. `f` is a code ref that takes a number and returns a number. It returns a hash ref with `value` and `error`. When `f` dies, the exception is thrown again after the C call.

**Call:** `transverse_momentum( $f, $q, $step, $terms )`. The 32-bit form is `transverse_momentum_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | code ref | none | The argument `f`. | Takes a number, returns a number. |
| `q` | number | any | The argument `q`. | A finite real number. |
| `step` | number | any | The argument `step`. | A finite real number. |
| `terms` | integer | count | The argument `terms`. | A whole number, 0 or more. |

**Result:** A hash ref with `value` and `error`.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_transverse_momentum`. The Rust core does the numeric work.

### `beam_tune`

**In plain words:** Returns the beam tune from turn-by-turn samples. `work` is a scratch array ref of the same length as `turns`.

**Call:** `beam_tune( $turns, $work )`. The 32-bit form is `beam_tune_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `turns` | array ref | as the data | The argument `turns`. | A list of numbers. The call does not change it. |
| `work` | array ref | as the data | The argument `work`. | The call fills it in place. Its length sets the size. |

**Result:** A number.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** See the example at the end of this page.

**Method:** The function calls the C function `rm_hepspectral_beam_tune`. The Rust core does the numeric work.

### `beam_tune_u`

**In plain words:** Returns the beam tune with its uncertainty, as a hash ref with `first` and `second`.

**Call:** `beam_tune_u( $turns, $std_dev, $work )`. The 32-bit form is `beam_tune_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `turns` | array ref | as the data | The argument `turns`. | A list of numbers. The call does not change it. |
| `std_dev` | array ref | as the data | The argument `std_dev`. | A list of numbers. The call does not change it. |
| `work` | array ref | as the data | The argument `work`. | The call fills it in place. Its length sets the size. |

**Result:** A hash ref with `first` and `second`.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_beam_tune_u`. The Rust core does the numeric work.

### `wiener_deconvolve`

**In plain words:** Returns the Wiener deconvolution of `data`. The call fills `out` in place and returns it.

**Call:** `wiener_deconvolve( $data, $response, $noise_power, $signal_power, $out, $scratch )`. The 32-bit form is `wiener_deconvolve_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | array ref | as the data | The argument `data`. | A list of numbers. The call does not change it. |
| `response` | array ref | as the data | The argument `response`. | A list of numbers. The call does not change it. |
| `noise_power` | array ref | as the data | The argument `noise_power`. | A list of numbers. The call does not change it. |
| `signal_power` | array ref | as the data | The argument `signal_power`. | A list of numbers. The call does not change it. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |
| `scratch` | array ref | as the data | The argument `scratch`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_wiener_deconvolve`. The Rust core does the numeric work.

### `wiener_deconvolve_u`

**In plain words:** Deconvolves as `wiener_deconvolve` with standard uncertainties. The call fills `out` and `out_std_dev`.

**Call:** `wiener_deconvolve_u( $data, $response, $noise_power, $signal_power, $std_dev, $out, $out_std_dev, $scratch )`. The 32-bit form is `wiener_deconvolve_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | array ref | as the data | The argument `data`. | A list of numbers. The call does not change it. |
| `response` | array ref | as the data | The argument `response`. | A list of numbers. The call does not change it. |
| `noise_power` | array ref | as the data | The argument `noise_power`. | A list of numbers. The call does not change it. |
| `signal_power` | array ref | as the data | The argument `signal_power`. | A list of numbers. The call does not change it. |
| `std_dev` | array ref | as the data | The argument `std_dev`. | A list of numbers. The call does not change it. |
| `out` | array ref | as the data | The argument `out`. | The call fills it in place. Its length sets the size. |
| `out_std_dev` | array ref | as the data | The argument `out_std_dev`. | The call fills it in place. Its length sets the size. |
| `scratch` | array ref | as the data | The argument `scratch`. | The call fills it in place. Its length sets the size. |

**Result:** The first array ref that the call fills.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_wiener_deconvolve_u`. The Rust core does the numeric work.

### `apply_filter`

**In plain words:** Returns the amplitude and the time shift of `samples`, as a hash ref with `first` and `second`.

**Call:** `apply_filter( $samples, $amplitude_weights, $time_weights )`. The 32-bit form is `apply_filter_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `samples` | array ref | as the data | The argument `samples`. | A list of numbers. The call does not change it. |
| `amplitude_weights` | array ref | as the data | The argument `amplitude_weights`. | A list of numbers. The call does not change it. |
| `time_weights` | array ref | as the data | The argument `time_weights`. | A list of numbers. The call does not change it. |

**Result:** A hash ref with `first` and `second`.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_apply_filter`. The Rust core does the numeric work.

### `apply_filter_u`

**In plain words:** Returns as `apply_filter` with uncertainties. It returns a hash ref with `value` and `std_dev`, each a hash ref with `first` and `second`.

**Call:** `apply_filter_u( $samples, $amplitude_weights, $time_weights, $std_dev )`. The 32-bit form is `apply_filter_u_f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `samples` | array ref | as the data | The argument `samples`. | A list of numbers. The call does not change it. |
| `amplitude_weights` | array ref | as the data | The argument `amplitude_weights`. | A list of numbers. The call does not change it. |
| `time_weights` | array ref | as the data | The argument `time_weights`. | A list of numbers. The call does not change it. |
| `std_dev` | array ref | as the data | The argument `std_dev`. | A list of numbers. The call does not change it. |

**Result:** A hash ref with `value` and `std_dev`; each is a hash ref with `first` and `second`.

**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. Fix: read `field` and `reason` of the error. `::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.

**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.

**Method:** The function calls the C function `rm_hepspectral_apply_filter_u`. The Rust core does the numeric work.

### Event shapes

`thrust`, `sphericity`, `linear_tensor`, `event_isotropy` and `event_isotropy_work_len` (with the `_u` and `_f32` forms) take `momenta` as an array ref of `[px, py, pz]` items in one unit and fill an `out` array ref in place: 12 items for the thrust, 5 for the others, 1 for the isotropy (radians). `event_isotropy(momenta, ring_points, work, out)` needs a `work` array of `event_isotropy_work_len(particles)` items. An empty event, a value that is not finite or more than 24 particles for the thrust throws an error.

The names are `thrust`, `thrust_f32`, `thrust_u`, `thrust_u_f32`, `sphericity`, `sphericity_f32`, `sphericity_u`, `sphericity_u_f32`, `linear_tensor`, `linear_tensor_f32`, `linear_tensor_u`, `linear_tensor_u_f32`, `event_isotropy`, `event_isotropy_f32`, `event_isotropy_work_len` and `event_isotropy_work_len_f32`.

## Errors

A failed call throws an object of a subclass of `Math::RiceMath::HepSpectral::Error`.
Test it with `->isa`. The object has the methods `status`, `kind`, `kind_name`,
`field`, `reason`, `position` and `message`. The classes are `::Invalid` (status 1),
`::Length` (2), `::Overflow` (3), `::Null` (4) and `::Internal` (5).
`::LibraryNotFound` means that the C library is missing.
If your own callback dies, the same exception is thrown again after the C call.

## Number types

A number is a Perl number. The plain name uses `double`. The name with `_f32` uses `float`.
A result struct is a hash ref. An array that the C library writes is an array ref
that the call fills in place.

## Accuracy

The Perl binding gives the same bits, status codes and detail fields as the Rust core.
The test `perl/t/10-replay.t` replays every fixture row. See [the C API](c-api.md) for
the accuracy notes of each function.

## Release notes

The module is at the version of `Cargo.toml`. It is not on CPAN.

## Help

Read the POD of the module: `perldoc perl/lib/Math/RiceMath/HepSpectral.pm`.
Report a fault at https://justanyone.com.

## Technical notes

The binding uses FFI::Platypus records that match the C structs. Tests use `Test2::V0`.
The gate runs these steps for Perl: `perl -c` with `podchecker`, `perlcritic` at
severity 3 with `perl/.perlcriticrc`, `perltidy -st` with `perl/.perltidyrc`, and `prove -I perl/lib -r perl/t`.
Write a lint exception only as:

```perl
my $x = 1;    ## no critic (Policy::Name) -- reason
```

`perl/t/20-docs.t` keeps the example below equal to this page. `perl/t/21-dist.t` checks that
`perl Makefile.PL`, `make distcheck` and `make dist` work in a temporary copy.

### Example

The script `perl/examples/example.pl`:

```perl
package main;

use strict;
use warnings;
use Math::RiceMath::HepSpectral
    qw(langaus_mode langaus_pdf compound_poisson_scratch_len fox_wolfram beam_tune);

my $langaus = { location => 0, width => 1, sigma => 0.5 };
printf "mode: %.6f\n",  langaus_mode($langaus);
printf "pdf: %.6f\n",   langaus_pdf( 0.5, $langaus );
printf "scratch: %d\n", compound_poisson_scratch_len( 8, 3 );

my $moments = [ 0, 0, 0 ];
fox_wolfram( [ [ 1, 0, 0 ], [ -1, 0, 0 ] ], $moments );
printf "fox-wolfram: %s\n", join q{ }, map { sprintf '%.6f', $_ } @{$moments};

my $pi    = atan2( 1, 1 ) * 4;
my @turns = map { sin( 2 * $pi * 0.2 * $_ ) } 0 .. 63;
printf "tune: %.6f\n", beam_tune( \@turns, [ (0) x 64 ] );

my $bad = { location => 0, width => -1, sigma => 0 };
if ( !eval { langaus_mode($bad); 1 } ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::HepSpectral::Error') ) {
        printf "error: %s\n", $error->kind_name;
        printf "field: %s\n", $error->field;
    }
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
mode: -0.102789
pdf: 0.161774
scratch: 64
fox-wolfram: 1.000000 0.000000 1.000000
tune: 0.200000
error: invalid
field: width
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
