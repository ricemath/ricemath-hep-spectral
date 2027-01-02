# ricemath-hep-spectral for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

This package calls the C library of ricemath-hep-spectral from PHP, with the FFI extension of PHP. It has the recipes of the library for particle physics: smearing of a density with the detector resolution, Landau with Gauss energy loss, pileup, inversion of a characteristic function, waveform deconvolution, optimal filters for a pulse, event shapes, jet images and beam tune. Each function has a `float` form (the C type `float`) and a form with a standard deviation.

PHP 8.2 or later with the extension `ffi`. The package has no other dependency. The namespace is `RiceMath\HepSpectral`.

Build it from the source of this repository, as shown in the Install section.

## Install

1. Build the C library: `cargo build --release -p ricemath-hep-spectral-capi`. The file is `target/release/libricemath_hep_spectral_capi.so` (`.dylib` on macOS, `.dll` on Windows).
2. Copy the folder `php/` to your project, for example to `libs/hep-spectral/`.
3. Add a Composer path repository to the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "libs/hep-spectral"}],
    "require": {"ricemath/hep-spectral": "*"}
}
```

4. Run `composer update ricemath/hep-spectral`. Composer links the folder into `vendor/`. Without Composer, use `require 'libs/hep-spectral/src/autoload.php';`.
5. Tell the package where the C library is. The loader tries these places in this order:
   1. the variable `RICEMATH_HEP_SPECTRAL_LIB` (the full path of the library file),
   2. the folder `lib/` in the package (copy the library file to `libs/hep-spectral/lib/`),
   3. the search of the system (`LD_LIBRARY_PATH` or the system folders).

   When no place works, the exception names each place that it tried.

### FFI settings and web servers

The extension `ffi` must be on, and `ffi.enable` must let your program use it. The default value is `preload`: then only the command line can use `FFI::cdef`. Use one of these:

- On the command line: `php -d ffi.enable=1 program.php`.
- In `php.ini`, for a web server (PHP-FPM or Apache): `ffi.enable=1`. Set it only for the pool that needs it, because FFI can call any C function.
- To load the classes one time for all requests, give `opcache.preload` a script that requires `src/autoload.php`. The preload script does not open the C library. The library opens at the first call in a request, so `ffi.enable=1` is still needed.

## Example

The program calls three functions. The first gives a smeared density with its standard deviations, the second a mode, and the third a wrong input.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\HepSpectral\HepSpectral;
use RiceMath\HepSpectral\HepSpectralException;

// A narrow peak on a grid with a step of 1 (in MeV). The detector resolution is 0.7 MeV.
$density = [0.1, 0.5, 1.0, 0.5, 0.1];
$result = HepSpectral::smearU($density, [0.01], 1.0, 0.7);
foreach ($result->value as $i => $value) {
    printf("%d: %.6f +- %.6f\n", $i, $value, $result->stdDev[$i]);
}

// The most probable energy loss of a Landau law, in the unit of the location.
printf("mode: %.6f\n", HepSpectral::langausMode([0.0, 1.0, 0.5]));

// A wrong input throws one exception that names the argument.
try {
    HepSpectral::smear($density, 0.0, 0.7);
} catch (HepSpectralException $e) {
    printf("%s: %s: %s\n", $e->kind->name, $e->argument, $e->reason);
}
```

Output:

```text
0: 0.168421 +- 0.005954
1: 0.518515 +- 0.006342
2: 0.772609 +- 0.006341
3: 0.518515 +- 0.006342
4: 0.168421 +- 0.005954
mode: -0.102789
Invalid: step: must be finite and positive
```

## How to read an error

All errors are the one exception `RiceMath\HepSpectral\HepSpectralException`. It has three fields:

- `kind`: the enum `Kind`. `Invalid` is a value that breaks a rule, `Length` is a wrong length or shape, `Overflow` is a result that does not fit, `NullPointer` and `Internal` are faults of the call, and `Library` is a C library that did not load.
- `argument`: the name of the argument that the library rejected (for example `step`).
- `reason`: the rule that the argument breaks.

`getMessage()` gives `argument: reason`. A function that fails gives no result. An exception that your own function throws in a callback (`densityAt`, `distributionAt`, `transverseMomentum`) stops the solve and comes out of the call unchanged.

## How to read a result with a standard deviation

A function with the name of the form `nameU` gives the value and its standard uncertainty. For a list the result is `Uncertain`: its `value` is a list and its `stdDev` is a list of the same length. The values are the same as for the function without `U`. The standard uncertainty is first order, and the errors of two samples are independent. A `stdDev` of zeros gives a standard deviation of zero. A result with a pair has `first` and `second`. A `Quad` has the pair `value` and the pair `stdDev`. In the example above, each `+-` number is the standard deviation of the number before it, in the same unit.

## Functions

Each function is a static method of `RiceMath\HepSpectral\HepSpectral`. All numbers are PHP floats. For the `float` form, add the last argument `single: true`. The names with `U` give a standard deviation; they share the line with the function that has no `U`. `n` and `moments` are counts. The unit of a number is the unit of the data that you give; a result has the unit of its input, unless the table says another.

| Function | Inputs | Result |
| --- | --- | --- |
| `smearScratchLen` | `n` (count), `step` (grid unit), `resolution` (grid unit) | count of the scratch values |
| `smearKernelScratchLen` | `n` (count), `kernelLen` (count) | count of the scratch values |
| `smear` and `smearU` | `density` (list, density unit), `step` (grid unit), `resolution` (grid unit); `smearU` also `stdDev` (density unit) | list, density unit (`Uncertain` for `smearU`) |
| `smearKernel` and `smearKernelU` | `density` (list), `kernel` (list, no unit); `smearKernelU` also `stdDev` (density unit) | list, density unit (`Uncertain` for `smearKernelU`) |
| `langausPdf` and `langausPdfU` | `x` (unit of the location), `parameters` (location, width, sigma, same unit); `langausPdfU` also `stdDev` (three values) | density, 1 per unit of `x` (`Pair` of value and standard deviation for `langausPdfU`) |
| `langausCdf` and `langausCdfU` | the same as `langausPdf` | probability, no unit (`Pair` for `langausCdfU`) |
| `langausMode` | `parameters` (location, width, sigma) | position of the peak, unit of the location |
| `compoundPoissonScratchLen` | `n` (count), `singleLen` (count) | count of the scratch values |
| `compoundPoisson` and `compoundPoissonU` | `mean` (number of deposits), `singleDeposit` (probabilities, no unit), `n` (count); `compoundPoissonU` also `stdMean` and `stdSingle` | `n` probabilities, no unit (`Uncertain` for `compoundPoissonU`) |
| `compoundPoissonPanjer` | `mean`, `singleDeposit`, `n` | `n` probabilities, no unit |
| `densityAt` | `phi` (function of `t` that returns `Complex`), `x` (unit of the variable), `limits` (`Limits`) | `Inverted`: density, 1 per unit of `x`, and the error estimate |
| `distributionAt` | the same as `densityAt` | `Inverted`: probability, no unit, and the error estimate |
| `wienerDeconvolve` and `wienerDeconvolveU` | `data`, `response`, `noisePower`, `signalPower` (lists of one length); `wienerDeconvolveU` also `stdDev` (unit of `data`) | list, unit of `data` (`Uncertain` for `wienerDeconvolveU`) |
| `optimalFilter` | `pulse`, `slope` (lists, signal unit), `covariance` (noise covariance, row by row, signal unit squared) | `OptimalFilterResult`: weights and variances of the amplitude and of the time |
| `applyFilter` and `applyFilterU` | `samples` (signal unit), `amplitudeWeights`, `timeWeights`; `applyFilterU` also `stdDev` (signal unit) | `Pair` of amplitude and time (`Quad` for `applyFilterU`) |
| `foxWolfram` and `foxWolframU` | `momenta` (list of three components, one unit), `moments` (count); `foxWolframU` also `stdDev` (same shape and unit) | list of moments, no unit (`Uncertain` for `foxWolframU`) |
| `jetImageFilter` and `jetImageFilterU` | `image` (pixel unit, row by row), `shape` (rows, columns), `kernel` (no unit), `kernelShape`; `jetImageFilterU` also `stdDev` (pixel unit) | list, pixel unit (`Uncertain` for `jetImageFilterU`) |
| `transverseMomentum` | `f` (function of the impact parameter), `q` (unit of transverse momentum), `step`, `terms` (count) | `Inverted`: the integral and the error estimate |
| `beamTune` and `beamTuneU` | `turns` (position on each turn, one unit); `beamTuneU` also `stdDev` (same unit) | tune, oscillations per turn (`Pair` for `beamTuneU`) |
| `thrust` and `thrustU` | `momenta` (one unit, at most 24 particles); `thrustU` also `stdDev` | `ThrustResult`: thrust, major, minor, no unit, and the axes (`ThrustU` for `thrustU`) |
| `sphericity` and `sphericityU` | `momenta`; `sphericityU` also `stdDev` | `SphericityResult`: sphericity, aplanarity, no unit, and the eigenvalues (`SphericityU` for `sphericityU`) |
| `linearTensor` and `linearTensorU` | `momenta`; `linearTensorU` also `stdDev` | `LinearTensorResult`: C, D, no unit, and the eigenvalues (`LinearTensorU` for `linearTensorU`) |
| `eventIsotropyWorkLen` | `particles` (count) | count of the work values |
| `eventIsotropy` | `momenta` (one unit), `ringPoints` (1 to 65536) | distance to an even ring, radians |

## Release notes

`langaus_pdf_batch` and `langaus_cdf_batch` need array output buffers at the C boundary.
The other languages get the batch calls with a later task.
Use `langausPdf` and `langausCdf` for each row until then.

- 0.1.0: first version, in this repository. It is not on Packagist.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
