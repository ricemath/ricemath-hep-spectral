# hepspectral for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#vb)

hepspectral turns the measured signals of a particle-physics experiment into the numbers that a physicist wants. It smears curves like a detector, models energy loss and pileup, inverts characteristic functions, cleans waveforms, and reads pulses, jet images, event shapes and beam frequencies. Each result can come with its standard uncertainty.

The Fortran module `hepspectral` calls the f64 C library of this project through `iso_c_binding`. It needs no other Fortran package. It is not published.

## Install

You need gfortran (or another Fortran 2008 compiler), [fpm](https://fpm.fortran-lang.org), and the C library built with Rust. From the source folder:

```sh
cargo build --release --manifest-path capi/Cargo.toml
cd fortran
fpm test --link-flag "-L../target/release"
```

To use the module in your own fpm project, add this to your `fpm.toml`:

```toml
[dependencies]
hepspectral = { path = "path/to/ricemath-hep-spectral/fortran" }
```

Then build with `fpm build --link-flag "-Lpath/to/ricemath-hep-spectral/target/release"`.

## Example

```fortran
program demo
  use hepspectral
  implicit none
  real(hs_dp), allocatable :: out(:), out_sd(:)
  type(hs_error) :: err
  call hs_smear([0.0_hs_dp, 1.0_hs_dp, 0.0_hs_dp, 0.0_hs_dp], 1.0_hs_dp, 0.5_hs_dp, out, err)
  print '(4f12.8)', out
  call hs_smear([0.0_hs_dp, 1.0_hs_dp, 0.0_hs_dp, 0.0_hs_dp], 1.0_hs_dp, 0.5_hs_dp, out, err, &
                std_dev=[0.1_hs_dp], out_std_dev=out_sd)
  print '(4f12.8)', out_sd
end program demo
```

Output:

```
  0.16101665  0.70421055  0.16101665 -0.01895263
  0.07226911  0.07403543  0.07403543  0.07226911
```

A thin spike on a grid becomes a wider bump. The last number is below zero because the smoothing uses a Fourier transform on a small grid.

## How to read an error

Each routine ends with the output `err` of type `hs_error`. It has three fields: `kind`, `name` and `reason`. `kind` is 0 when the call worked. Else it is 1 (`HS_INVALID`, bad input), 2 (`HS_LENGTH`, wrong length), 3 (`HS_OVERFLOW`), 4 (`HS_NULL`) or 5 (`HS_INTERNAL`). `name` is the argument at fault. `reason` says why. The program goes on after an error. The outputs are then empty or zero.

```fortran
call hs_smear([1.0_hs_dp], 0.0_hs_dp, 1.0_hs_dp, out, err)
print *, err%kind, trim(err%name), ' ', trim(err%reason)
! 1 step must be finite and positive
```

## Functions

All reals are double precision (`hs_dp`). Each routine has the last required argument `err`. A `std_dev` argument is optional. When you give it, you must also give the matching output (`out_std_dev`, `uncertainty`, `tune_std`, `result_std`). The value is then the same as without `std_dev`. `std_dev` is one finite, non-negative value or one for each input.

- `hs_smear_scratch_len(n, step, resolution, length, err)`: how long the work space of `hs_smear` is for `n` samples.
- `hs_smear_kernel_scratch_len(n, kernel_len, length, err)`: the same for `hs_smear_kernel`.
- `hs_compound_poisson_scratch_len(n, single_len, length, err)`: the same for `hs_compound_poisson`.
- `hs_smear(density, step, resolution, out, err [, std_dev, out_std_dev])`: blurs a curve on a regular grid with a Gaussian. `density`: samples on the grid, not empty, finite. `step`: grid spacing, above 0. `resolution`: Gauss width in the unit of the grid, not negative. `out`: the blurred samples. Weight that leaves the grid is lost.
- `hs_smear_kernel(density, kernel, out, err [, std_dev, out_std_dev])`: blurs a curve with a kernel that you give. `kernel`: finite weights.
- `hs_langaus_pdf(x, parameters, value, err [, std_dev, uncertainty])`: the density of the energy that a particle loses in a thin layer after the detector blurs it (Landau with Gauss). `parameters`: location, width and sigma. `std_dev`: three uncertainties, one for each parameter.
- `hs_langaus_cdf(x, parameters, value, err [, std_dev, uncertainty])`: the cumulative probability of the same law, from 0 to 1.
- `hs_langaus_mode(parameters, mode, err)`: the place of the peak of the same law.
- `hs_compound_poisson(mean, single, n, out, err [, std_dev, std_mean, out_std_dev])`: the probabilities of the total energy when a Poisson number of particles pile up. `mean`: mean number of particles. `single`: probabilities of one deposit on a grid. `n`: how many total values to compute. `std_dev`: uncertainty of `single`. `std_mean`: uncertainty of `mean`.
- `hs_compound_poisson_panjer(mean, single, n, out, err)`: the same result by the Panjer recursion, with no Fourier transform.
- `hs_density_at(phi, x, limits, value, error, err)`: the probability density at `x` from a characteristic function. `phi` is a function `phi(t)` with a complex result (interface `hs_phi`). `limits` is of type `hs_limits`: `tolerance`, `t_max` and `max_panels`. `value` is the result and `error` is its error estimate.
- `hs_distribution_at(phi, x, limits, value, error, err)`: the cumulative probability at `x`, with the same inputs.
- `hs_wiener_deconvolve(data, response, noise_power, signal_power, out, err [, std_dev, out_std_dev])`: undoes the blur of a detector in a waveform. All arrays have the length of `data`.
- `hs_optimal_filter(pulse, slope, covariance, amplitude_weights, time_weights, variances, err)`: makes the weights that read the height and the arrival time of a pulse in noisy samples. `covariance` holds the noise matrix, row after row. `variances(1)` is the variance of the amplitude and `variances(2)` of the time.
- `hs_apply_filter(samples, amplitude_weights, time_weights, result, err [, std_dev, result_std])`: applies the weights. `result(1)` is the amplitude and `result(2)` is the time.
- `hs_fox_wolfram(momenta, moments, out, err [, std_dev, out_std_dev])`: the Fox-Wolfram moments, numbers that describe the angular shape of an event. `momenta(3, n)` has one column for each momentum vector. `std_dev` has the same shape.
- `hs_thrust(momenta, out, err [, std_dev, out_std_dev])`: the thrust of an event. `out` has 12 numbers: thrust, axis, major, major axis, minor, minor axis. `out_std_dev` has the uncertainty of the thrust. More than 24 particles give an error.
- `hs_sphericity(momenta, out, err [, std_dev, out_std_dev])` and `hs_linear_tensor(...)`: `out` has 5 numbers (two shape values and 3 eigenvalues); `out_std_dev` has 2 numbers.
- `hs_event_isotropy(momenta, ring_points, value, err)`: the event isotropy in radians; `ring_points` is 1 to 65536. `hs_event_isotropy_work_len(particles, length, err)` gives `2 * particles`.
- `hs_jet_image_filter(image, shape, kernel, kernel_shape, out, err [, std_dev, out_std_dev])`: filters a jet image. `image` and `kernel` are flat, row after row. `shape` and `kernel_shape` are `(rows, columns)`.
- `hs_beam_tune(turns, tune, err [, std_dev, tune_std])`: the tune of a beam from turn-by-turn readings. `turns` has at least four finite samples and is not all zero.
- `hs_transverse_momentum(f, q, step, terms, value, error, err)`: the integral of `b f(b) J0(q b) db` from 0 to infinity. `f` is a function `f(b)` (interface `hs_integrand`). `q` and `step` are finite and above 0. `terms` is the number of terms.

The three routines that take a function (`hs_density_at`, `hs_distribution_at`, `hs_transverse_momentum`) are not safe to call from two threads at the same time.

## Release notes

- 0.1.0: first version. All f64 functions of the C library, with the optional `std_dev` forms. The module is not published.

Source: https://github.com/ricemath/ricemath-hep-spectral/tree/main/fortran

The `_u` form is the optional `std_dev` argument of the base routine, and there is no 32-bit form. See [language coverage](../docs/language-coverage.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
