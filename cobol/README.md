# hepspectral for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#vb)

hepspectral turns the measured signals of a particle-physics experiment into the numbers that a physicist wants. It smears curves like a detector, models energy loss and pileup, inverts characteristic functions, cleans waveforms, and reads pulses, jet images, event shapes and beam frequencies. Each result can come with its standard uncertainty.

The COBOL binding calls the C library of this project with `CALL`. It works with GnuCOBOL 3 or later. It has copybooks for the status codes and the structs, and one small C file (the shim). It is not published.

## Install

You need `cobc` (GnuCOBOL 3 or later), a C compiler, and the C library built with Rust. From the source folder:

```sh
cargo build --release --manifest-path capi/Cargo.toml
bash cobol/tests/run.sh
```

To use the binding in your own program, compile your program together with the shim and the static library:

```sh
cobc -x -free -I path/to/cobol/copybooks -I path/to/capi/include -o demo demo.cob \
  path/to/cobol/src/hepspectral_cobol.c path/to/target/release/libricemath_hep_spectral_capi.a -ldl -lpthread -lm
```

Why a shim? Each function of the C library takes its arguments as one struct passed by value. COBOL cannot pass a struct by value. So the shim has one function for each C function, named `hs_` and the C name without `rm_hepspectral_`. It takes plain numbers by value and arrays by reference. Each function also has a form that ends in `_f32` for float (`COMP-1`). The shim makes the work buffers of the C library for you.

The copybooks are in `cobol/copybooks/`:

- `HSSTATUS`: the status codes `HS-OK`, `HS-INVALID`, `HS-LENGTH`, `HS-OVERFLOW`, `HS-NULL` and `HS-INTERNAL`.
- `HSDETAIL`: the item `HS-DETAIL`, the struct `Detail`. Pass it as the last argument of each call.
- `HSTYPES`: the structs `Langaus64`, `Limits64`, `Pair64`, `Quad64` and `Inverted64` for `COMP-2`. `HSTYPES32` has the `COMP-1` forms.

## Example

```cobol
identification division.
program-id. basic.
data division.
working-storage section.
copy HSDETAIL.
copy HSSTATUS.
copy HSTYPES.
01 samples.
   05 sample comp-2 occurs 2.
01 amplitude.
   05 amp-w comp-2 occurs 2.
01 time-w.
   05 time-v comp-2 occurs 2.
01 two binary-double unsigned value 2.
01 st binary-long.
01 shown-first pic 9.9.
01 shown-second pic 9.9.
procedure division.
    move 2.0 to sample(1)
    move -0.5 to sample(2)
    move 1.0 to amp-w(1)
    move 0.0 to amp-w(2)
    move 0.0 to time-v(1)
    move -1.0 to time-v(2)
    call "hs_apply_filter" using by reference samples by value two by reference amplitude
        by value two by reference time-w by value two by reference hs-pair hs-detail returning st
    if st not = HS-OK
        display "error " st " " function trim(hs-name) " " function trim(hs-reason)
        move 1 to return-code
        stop run
    end-if
    compute shown-first rounded = hs-pair-first
    compute shown-second rounded = hs-pair-second
    display shown-first " " shown-second
    stop run.
```

Output:

```
2.0 0.5
```

The file is `cobol/examples/basic.cob`. The first number is the amplitude. The second is the amplitude times the time.

## Rules for the arguments

- `double` is `COMP-2`. `float` is `COMP-1`. A count or a length is `BINARY-DOUBLE UNSIGNED` (the C type `size_t`).
- A number that C takes by value goes `BY VALUE`. Give a counter as a `BINARY-DOUBLE UNSIGNED` item, not as a literal. An array or a struct goes `BY REFERENCE`.
- Each array argument is followed by its length. A list of 3-vectors (`momenta`) is a flat table of numbers. Its length is the number of vectors, not of numbers.
- Matrices are flat, row after row.
- The result of each call is the status (use `RETURNING`). Zero is success.
- A callback is a COBOL program. Set a `PROCEDURE-POINTER` to it with `SET pointer TO ENTRY "name"` and pass the pointer `BY VALUE`.

## How to read an error

Each function returns a status. It is 0 when the call worked. Else it is 1 (`HS-INVALID`, bad input), 2 (`HS-LENGTH`, wrong length), 3 (`HS-OVERFLOW`), 4 (`HS-NULL`, for example a missing callback) or 5 (`HS-INTERNAL`). The last argument, `HS-DETAIL`, then holds the argument at fault in `HS-NAME` and the rule in `HS-REASON`. The text ends with zero bytes, and `HS-NAME-LEN` and `HS-REASON-LEN` give the lengths. The program goes on after an error. The output tables are not changed.

```cobol
call "hs_smear" using by reference density by value n step resolution by reference out hs-detail returning st
*> with step 0.0: st is 1, hs-name starts with "step"
```

## Functions

Every function returns the status. Each function has the last argument `HS-DETAIL`. A function with `_u` at the end gives the same value as the function without it. It also takes the standard uncertainties (`std_dev`) and gives their effect on the result. `std_dev` is one finite, non-negative value for each input, or one value for all. The shim takes the form `hs_<name>`. The `_f32` forms have the same arguments with `COMP-1`.

- `hs_smear_scratch_len(n, step, resolution, result)`: how long the work space of `hs_smear` is for `n` samples. The shim makes the work space for you; use this to see its size.
- `hs_smear_kernel_scratch_len(n, kernel_len, result)`: the same for `hs_smear_kernel`.
- `hs_compound_poisson_scratch_len(n, single_len, result)`: the same for `hs_compound_poisson`.
- `hs_smear(density, n, step, resolution, out)`: blurs a curve on a regular grid with a Gaussian. `density`: `n` samples on the grid, not empty, finite. `step`: grid spacing, above 0. `resolution`: Gauss width in the unit of the grid, not negative. `out`: the `n` blurred samples. Weight that leaves the grid is lost.
- `hs_smear_u(density, n, std_dev, n_std, step, resolution, out, out_std_dev)`: the same with uncertainties.
- `hs_smear_kernel(density, n, kernel, n_kernel, out)`: blurs a curve with an odd kernel that you give. `kernel`: finite weights.
- `hs_smear_kernel_u(density, n, std_dev, n_std, kernel, n_kernel, out, out_std_dev)`: the same with uncertainties.
- `hs_langaus_pdf(x, parameters, result)`: the density of the energy that a particle loses in a thin layer after the detector blurs it (Landau with Gauss). `parameters` is `HS-LANGAUS`: location, width and sigma.
- `hs_langaus_pdf_u(x, parameters, std_dev, result)`: the same. `std_dev` is `HS-LANGAUS-STD`, one uncertainty for each parameter. `result` is `HS-PAIR`: the value and its uncertainty.
- `hs_langaus_cdf(x, parameters, result)` and `hs_langaus_cdf_u(...)`: the cumulative probability of the same law, from 0 to 1.
- `hs_langaus_mode(parameters, result)`: the place of the peak of the same law.
- `hs_compound_poisson(mean, single, n_single, n, out)`: the probabilities of the total energy when a Poisson number of particles pile up. `mean`: mean number of particles. `single`: probabilities of one deposit on a grid. `n`: how many total values to compute.
- `hs_compound_poisson_panjer(mean, single, n_single, n, out)`: the same result by the Panjer recursion, with no Fourier transform.
- `hs_compound_poisson_u(mean, single, n_single, std_mean, std_single, n_std, n, out, out_std_dev)`: the same with uncertainties. `std_single` is the uncertainty of `single`. `std_mean` is the uncertainty of `mean`.
- `hs_density_at(phi, x, limits, result)`: the probability density at `x` from a characteristic function. `phi` is a procedure pointer (see below). `limits` is `HS-LIMITS`: `tolerance`, `t_max` and `max_panels`. `result` is `HS-INVERTED`: the value and its error estimate.
- `hs_distribution_at(phi, x, limits, result)`: the cumulative probability at `x`, with the same inputs.
- `hs_wiener_deconvolve(data, n, response, n_response, noise_power, n_noise, signal_power, n_signal, out)`: undoes the blur of a detector in a waveform. All arrays have the length of `data`.
- `hs_wiener_deconvolve_u(...)`: the same with `std_dev, n_std` before `out`, and `out_std_dev` after it.
- `hs_optimal_filter(pulse, n, slope, n_slope, covariance, n_cov, amplitude_weights, time_weights, variances)`: makes the weights that read the height and the arrival time of a pulse in noisy samples. `covariance` holds the noise matrix, row after row. `variances` is `HS-PAIR`: the variance of the amplitude, then of the time. The weights have `n` elements.
- `hs_apply_filter(samples, n, amplitude_weights, n_a, time_weights, n_t, result)`: applies the weights. `result` is `HS-PAIR`: the amplitude, then the amplitude times the time.
- `hs_apply_filter_u(samples, n, amplitude_weights, n_a, time_weights, n_t, std_dev, n_std, result)`: the same. `result` is `HS-QUAD`: the two values and their two uncertainties.
- `hs_fox_wolfram(momenta, n_vectors, moments, out)`: the Fox-Wolfram moments, numbers that describe the angular shape of an event. `momenta` has three numbers for each vector. `moments`: how many moments to compute.
- `hs_fox_wolfram_u(momenta, n_vectors, std_dev, n_std_vectors, moments, out, out_std_dev)`: the same with uncertainties. `std_dev` has one vector for each particle, or one for all.
- `hs_thrust(momenta, n_vectors, out)`: the thrust of an event. `out` has 12 numbers: thrust, axis, major, major axis, minor, minor axis. `hs_thrust_u(momenta, n_vectors, std_dev, n_std_vectors, out, out_std_dev)` adds the uncertainty of the thrust (1 number). More than 24 particles give a status that is not zero.
- `hs_sphericity` and `hs_linear_tensor`, and their `_u` forms, have the same arguments; `out` has 5 numbers and `out_std_dev` has 2.
- `hs_event_isotropy(momenta, n_vectors, ring_points, out)`: the event isotropy in radians (1 number). `ring_points` is 1 to 65536. `hs_event_isotropy_work_len(particles, result)` gives `2 * particles`.
- `hs_jet_image_filter(image, rows, columns, kernel, kernel_rows, kernel_columns, out)`: filters a jet image. `image` and `kernel` are flat, row after row. Rows have zero padding and columns wrap.
- `hs_jet_image_filter_u(image, rows, columns, std_dev, n_std, kernel, kernel_rows, kernel_columns, out, out_std_dev)`: the same with uncertainties.
- `hs_beam_tune(turns, n, result)`: the tune of a beam from turn-by-turn readings, in cycles for each turn, between 0 and one half. `turns` has at least four finite samples and is not all zero.
- `hs_beam_tune_u(turns, n, std_dev, n_std, result)`: the same. `result` is `HS-PAIR`: the tune and its uncertainty.
- `hs_transverse_momentum(f, q, step, terms, result)`: the integral of `b f(b) J0(q b) db` from 0 to infinity. `f` is a procedure pointer. `q` and `step` are finite and above 0. `terms` is the number of terms. `result` is `HS-INVERTED`.

### Callbacks

A callback is a COBOL program with three arguments, all `BY REFERENCE`, of the type of the call (`COMP-2` for the plain name, `COMP-1` for `_f32`). Set a `PROCEDURE-POINTER` with `SET cb TO ENTRY "my-phi"` and pass it `BY VALUE`.

- For `hs_density_at` and `hs_distribution_at`: the arguments are `t`, then the real part and the imaginary part of the characteristic function at `t` (outputs).
- For `hs_transverse_momentum`: the arguments are `b`, then the value of `f(b)` (output), then an unused item.

The callback must return with `GOBACK`. The three functions that take a callback are not safe to call from two threads at the same time.

### Functions that COBOL cannot call directly

No function of the C library can be called without the shim, because each takes a struct by value. The functions `hs_density_at`, `hs_distribution_at` and `hs_transverse_momentum` take a C function pointer. A COBOL program cannot return a C struct, so the shim calls your COBOL program for you. Every function of the C library has a shim function. No function is left out.

## Release notes

- 0.1.0: first version. All functions of the C library, in double and float, with the `_u` forms. The binding is not published.

Source: https://github.com/ricemath/ricemath-hep-spectral/tree/main/cobol

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
