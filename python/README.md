# pyrmathhepspectral

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

This package calls the C library with ctypes. It has no Python dependencies.
Python 3.10 or later is required. The wheel contains the native library and both
licences.

## Install

Install the release from PyPI:

```sh
pip install pyrmathhepspectral
```

The release on PyPI can have fewer functions than this page.

## Build from the source

Build from the repository. Rust and the cached Cargo dependencies are required. No C compiler is
needed. The builder supports Linux, macOS and Windows. It uses no network.
It uses the library in `pyrmathhepspectral/_lib/` when it is there. Else it
builds `python/native/` with Cargo.

Run these commands in the root of a fresh clone, in this order. The first command
copies `NOTICE`, which git does not track in `python/`.

```sh
cp NOTICE python/
python3 python/build_backend.py
python3 -m pip install --no-index python/dist/pyrmathhepspectral-*.whl
```

After the first command, you can also run `python3 -m pip wheel --no-deps --no-build-isolation ./python`.

## Use

```python
>>> from pyrmathhepspectral import smear
>>> smear([1.0], step=1.0, resolution=0.0)
[1.0]
>>> smear([1.0], step=1.0, resolution=0.0, std_dev=0.2)
[[1.0], [0.2]]

```

The package owns all C buffers. Functions return Python numbers and lists.
Vectors accept sequences. Images and covariance matrices use row-major order.
Momenta are sequences of three components. Landau-Gauss parameters are
`[location, width, sigma]`. Integration limits are
`[tolerance, t_max, max_panels]`. A characteristic function returns a Python complex.

Errors inherit `ValueError`. Each error has `kind`, `name` and `reason`.
`HepSpectralOverflowError` also inherits `OverflowError`.

```python
>>> from pyrmathhepspectral import HepSpectralError
>>> try:
...     smear([1.0], step=0.0, resolution=1.0)
... except HepSpectralError as error:
...     print(error.name)
step

```

## Functions

Each function has type hints and a docstring with units, errors and an example.
The `_u` functions give the same result as the optional `std_dev` form.

| Function | Result |
| --- | --- |
| `fox_wolfram(momenta, moments=7, std_dev=None)` | Dimensionless moments |
| `fox_wolfram_u(momenta, std_dev, moments=7)` | Moments and standard uncertainties |
| `thrust(momenta, std_dev=None)` | 12 numbers: thrust, axis, major, major axis, minor, minor axis (one more with `std_dev`) |
| `sphericity(momenta, std_dev=None)`, `linear_tensor(momenta, std_dev=None)` | 5 numbers each (two more with `std_dev`) |
| `thrust_u`, `sphericity_u`, `linear_tensor_u` | The same with `std_dev` |
| `event_isotropy(momenta, ring_points=64)` | Distance in radians |
| `event_isotropy_work_len(particles)` | `2 * particles` |
| `smear(density, step, resolution, std_dev=None)` | Gaussian-smeared density |
| `smear_u(density, std_dev, step, resolution)` | Density and standard uncertainties |
| `smear_kernel(density, kernel, std_dev=None)` | Density convolved with a fixed kernel |
| `smear_kernel_u(density, std_dev, kernel)` | Density and standard uncertainties |
| `smear_scratch_len(n, step, resolution)` | Native workspace size |
| `smear_kernel_scratch_len(n, kernel_len)` | Native workspace size |
| `langaus_pdf(x, parameters, std_dev=None)` | Density, in inverse x units |
| `langaus_cdf(x, parameters, std_dev=None)` | Dimensionless distribution |
| `langaus_pdf_u(x, parameters, std_dev)` | Density and standard uncertainty |
| `langaus_cdf_u(x, parameters, std_dev)` | Distribution and standard uncertainty |
| `langaus_mode(parameters)` | Mode, in x units |
| `compound_poisson(mean, single, n=40, std_dev=None, std_mean=0.0)` | n bin probabilities |
| `compound_poisson_panjer(mean, single, n=40)` | n probabilities by recursion |
| `compound_poisson_u(mean, single, std_mean, std_single, n=40)` | Probabilities and standard uncertainties |
| `compound_poisson_scratch_len(n, single_len)` | Native workspace size |
| `density_at(phi, x, limits)` | [density, integration error] |
| `distribution_at(phi, x, limits)` | [distribution, integration error] |
| `transverse_momentum(f, q, step, terms)` | [Bessel integral, truncation error] |
| `wiener_deconvolve(data, response, noise_power, signal_power, std_dev=None)` | Circular Wiener deconvolution |
| `wiener_deconvolve_u(data, response, noise_power, signal_power, std_dev)` | Values and standard uncertainties |
| `optimal_filter(pulse, slope, covariance)` | [amplitude weights, time weights, [amplitude variance, time variance]] |
| `apply_filter(samples, amplitude_weights, time_weights, std_dev=None)` | [amplitude, time] |
| `apply_filter_u(samples, amplitude_weights, time_weights, std_dev)` | Values and standard uncertainties |
| `jet_image_filter(image, shape, kernel, kernel_shape, std_dev=None)` | Filtered image |
| `jet_image_filter_u(image, std_dev, shape, kernel, kernel_shape)` | Image and standard uncertainties |
| `beam_tune(turns, std_dev=None)` | Hann-windowed peak frequency in inverse turns |
| `beam_tune_u(turns, std_dev)` | Tune and standard uncertainty |

## Forms with uncertainty that are not in this language yet

| Function | Reason |
| --- | --- |
| `langaus_mode_u` | Not exported. The Python form comes with its own task after the C form. |

## Number types

Use the same function name for each number type. With Python `float` inputs,
the function keeps its f64 result bits. An `int` or `fractions.Fraction` selects
the ratio form where the C binding has one. A Python `float` beside an exact
scalar selects f64. Each integer must fit f64 without a change in value.
For example, `2**53 + 1` raises `HepSpectralError`. Real inputs refuse `bool`.
A zero denominator is refused when Python builds the `Fraction`.
A ratio numerator and denominator must each fit a signed 64-bit integer.

```python
>>> from fractions import Fraction
>>> from pyrmathhepspectral import smear_scratch_len
>>> smear_scratch_len(4, 1.0, 0.0)
16
>>> smear_scratch_len(4, 1, 0)
16
>>> smear_scratch_len(4, Fraction(1, 2), Fraction(0))
16

```

With `numpy.float32` in all real input positions, including list and structure
fields, the function uses the f32 C entry point. Counts and shapes stay integers.
Results are Python floats and lists. The package does not import NumPy.
Mixed f32 and Python float inputs use f64. Invalid and overflowing f32 inputs
raise an input or overflow error.

```python
>>> import numpy as np
>>> smear_scratch_len(4, np.float32(1), np.float32(0))
16

```

The table has no exact-valued result for this package. Its ratio calculations
round once to f64 and return floats or workspace counts. Future exact-valued
forms must return `Fraction`, without a float conversion.

The ratio and integer forms of `apply_filter` are absent. The C binding cannot
carry converted ratio lists without a new library work buffer. The wrapper
checks integers and uses its existing f64 lists. No library allocation is added.
All other array and structure inputs keep the forms carried by the C binding.
The number-form table marks their ratio and integer forms as absent.
`density_at` and `distribution_at` have no f32 form in the table. Their ctypes
callback adapter carries f64 pairs only. Count-only workspace functions use
one integer signature; there is no real argument to select an f32 form.

## Uncertainties

`std_dev` is one finite, nonnegative value for all samples, or one per sample.
For momenta it is one scalar, one triple, or one triple per momentum.
For Landau-Gauss parameters it is one scalar or three values.
Sample errors are independent. A result with uncertainties is `[value, std_dev]`.
Both parts have the same shape and units. Zero input errors give zero output errors.
The value has the same bits as the call without uncertainties.

Smearing, image filtering, fixed-weight pulse filtering and Wiener deconvolution
propagate variances exactly. The other uncertainty functions use first derivatives.
Landau-Gauss errors describe parameters, with x fixed. Pileup errors describe
single-bin probabilities and the mean count. The tune uncertainty needs an
isolated interior peak. It does not model a change in the largest line.
All outputs are real, so a complex-output covariance helper is not needed.

The wrapper limits each buffer to 2^26 elements. Large requests raise an overflow
error. It uses per-call buffers, callbacks and error records for calls from threads.

## Release notes

- 0.1.0: first version. See [the changelog](https://github.com/ricemath/ricemath-hep-spectral/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
