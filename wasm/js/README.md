# @ricemath/hep-spectral

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

Spectral recipes for particle physics in JavaScript and TypeScript: resolution smearing, Landau with Gauss, pileup energy, inversion of characteristic functions, waveform deconvolution, optimal filters, event shapes, jet images and beam tune, with uncertainties. The code is the Rust crate `ricemath-hep-spectral`, built to WebAssembly. Results have the same bits as the Rust results. Build it from the source of this repository.

## Install

Build the module, then load it:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-hep-spectral-wasm
cp target/wasm32-unknown-unknown/release/ricemath_hep_spectral_wasm.wasm wasm/js/hep_spectral.wasm
```

`init()` loads `hep_spectral.wasm` next to `index.js`. In a web page it uses `fetch`. In Node it reads the file. You can also give `init` a `URL`, a `Response`, bytes or a `WebAssembly.Module`. Call it once, before any function.

## Example

```js
import { init, smear } from "@ricemath/hep-spectral";

await init();
const density = [0, 0, 1, 0, 0];
console.log(smear(density, 1, 0.5, 0.1));
```

The output is an object with the smeared density in `value` and its standard uncertainty in `stdDev`. Each sample of `density` has the uncertainty 0.1, and the errors of the samples are independent.

## Values

- Lists are `number[]` or typed arrays. Results are `Float64Array`, `number` or objects.
- Counts and sizes are whole numbers from 0 to 2^32-1. A `bigint` is used only by the forms `Ratio` and `I64` (see Number types).
- Text is only in errors.
- Each call copies its input into the module, and gives the memory back at the end, also after an error.

## Errors

Each function throws `HepSpectralError` (a subclass of `Error`). It has `kind` (1 input, 2 length, 3 overflow, 4 null pointer, 5 internal), `argument` (the name of the argument that breaks the rule) and `reason`. The name is the JavaScript name when the wrapper finds the error, and the Rust name (for example `std_dev`, `momenta`, `limits`) when the library finds it. An exception of a callback (`phi` or `f`) goes to the caller.

## Uncertainty

A function `f` that takes measured samples takes the optional argument `stdDev`. Then it returns `{ value, stdDev }`. `fU` (for example `smearU`) always needs `stdDev`. `stdDev` is one standard uncertainty for each sample, or one value for all samples. Each value is finite and not negative; if not, the error names `std_dev`. The errors of two samples are independent. For a linear transform the variances are exact. For a function that is not linear the result uses the first derivative. The value part has the same bits as without `stdDev`; `stdDev` of zeros gives zero.

## Number types

A JavaScript number is a 64-bit float. Three more forms exist for the functions that take real numbers. A name ends in `F32`, `Ratio` or `I64`. Results of the plain functions do not change.

- **Single precision: `nameF32`.** Each real input is rounded with `Math.fround`. The module computes in 64 bits on these inputs, and the result is rounded again to single precision. A list result is a `Float32Array`. Counts and shapes are not rounded. A form with an uncertainty has the ending `UF32` (for example `smearUF32`). A value above the range of `f32` becomes infinite, and the library then gives an error.
- **Exact numbers: `nameRatio`.** Each real input is a `bigint` or `{ num, den }` with `bigint` parts; you can mix them. A ratio is rounded one time to `f64`. A `bigint` is an integer: one that `f64` cannot hold (for example 2^53 + 1) is an error, and is not rounded. A `bigint` outside the range of a 64-bit integer, and a denominator 0, are errors. An exact result would be `{ num, den }`; the functions here give a `number`.
- **Integers: `nameI64`.** The same function as `nameRatio`, for code that passes `bigint` values.

```js
import { init, langausPdf, langausPdfF32, langausPdfRatio, smearScratchLenRatio } from "@ricemath/hep-spectral";

await init();
const parameters = { location: 0, width: 1, sigma: 0.5 };
console.log(langausPdf(0, parameters));                                // 0.1712732569239309
console.log(langausPdfF32(0, parameters));                             // 0.17127326130867004
console.log(langausPdfRatio({ num: 1n, den: 2n }, parameters));        // 0.16177393763656867
console.log(smearScratchLenRatio(4, 1n, { num: 0n, den: 1n }));        // 16
```

Functions that have `F32` and `Ratio` forms: `langausPdf`, `langausCdf` and `smearScratchLen` (`smearScratchLen` gives a count, which is not rounded). Functions with an `F32` form and no `Ratio` form, because their inputs are lists or objects that the module would have to convert to exact numbers: `langausMode`, `thrust`, `sphericity`, `linearTensor`, `eventIsotropy`, `foxWolfram`, `jetImageFilter`, `compoundPoisson`, `compoundPoissonPanjer`, `optimalFilter`, `smear`, `smearKernel`, `transverseMomentum`, `beamTune` and `wienerDeconvolve`. `applyFilter` has an `F32` form and no `Ratio` form: its inputs are lists. `langausPdfBatch` and `langausCdfBatch` are not in this package: the other languages get the batch calls with a later task. `densityAt` and `distributionAt` have neither form: they take a callback, and the callback cannot carry single precision or exact numbers.

## Functions

| Function | What it does |
| --- | --- |
| `init(source?)` | Load the module. |
| `langausPdf(x, parameters, stdDev?)`, `langausPdfU` | Landau density with Gauss resolution. `parameters` is `{ location, width, sigma }`. |
| `langausCdf(x, parameters, stdDev?)`, `langausCdfU` | The distribution. |
| `langausMode(parameters)`, `langausModeU(parameters, stdDev)` | The mode, and the mode with its uncertainty. |
| `foxWolfram(momenta, count = 7)`, `foxWolframU(momenta, stdDev, count)` | Fox-Wolfram moments of `[px, py, pz]` items. |
| `thrust(momenta)`, `thrustU(momenta, stdDev)` | Thrust, major and minor with their axes: `{ thrust, axis, major, majorAxis, minor, minorAxis }`. Up to 24 particles. `thrustU` also gives the uncertainty of the thrust. |
| `sphericity(momenta)`, `sphericityU(momenta, stdDev)` | `{ sphericity, aplanarity, eigenvalues }`. `stdDev` has one `[px, py, pz]` item for each momentum; the uncertainty is `[sphericity, aplanarity]`. |
| `linearTensor(momenta)`, `linearTensorU(momenta, stdDev)` | `{ c, d, eigenvalues }`; the uncertainty is `[c, d]`. |
| `eventIsotropy(momenta, ringPoints)`, `eventIsotropyWorkLen(particles)` | Distance in radians of the transverse flow to an even ring of 1 to 65536 points. The work buffer is made inside. |
| `jetImageFilter(image, shape, kernel, kernelShape, stdDev?)`, `jetImageFilterU` | Filter of a jet image. |
| `densityAt(phi, x, limits?)`, `distributionAt` | Density and distribution from a characteristic function `phi(t) => [re, im]`. Returns `{ value, error }`. |
| `transverseMomentum(f, q, step, terms)` | Transverse momentum integral. Returns `{ value, error }`. |
| `compoundPoissonScratchLen(n, singleLength)` | Size of the scratch of the FFT method. |
| `compoundPoisson(mean, single, n, stdDev?)`, `compoundPoissonPanjer`, `compoundPoissonU` | Energy of a random number of deposits. `stdDev` is `{ mean, single }`. |
| `optimalFilter(pulse, slope, covariance)` | Weights and variances of an optimal filter. |
| `applyFilter(samples, amplitudeWeights, timeWeights, stdDev?)`, `applyFilterU` | Amplitude and amplitude times time. |
| `smearScratchLen`, `smearKernelScratchLen` | Scratch sizes. |
| `smear(density, step, resolution, stdDev?)`, `smearU` | Smear with a Gauss resolution. |
| `smearKernel(density, kernel, stdDev?)`, `smearKernelU` | Smear with a table. |
| `beamTune(turns, stdDev?)`, `beamTuneU` | Beam tune from turn-by-turn data. |
| `wienerDeconvolve(data, response, noisePower, signalPower, stdDev?)`, `wienerDeconvolveU` | Wiener deconvolution. |
| `memoryBytes()` | Size of the module memory. |

The forms in the section Number types come with each function that the section names.

## Release notes

- 0.1.0: first version. Not published yet. See [the changelog](https://github.com/ricemath/ricemath-hep-spectral/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
