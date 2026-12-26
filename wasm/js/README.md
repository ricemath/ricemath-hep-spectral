# @ricemath/hep-spectral

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#vb)

Spectral recipes for particle physics in JavaScript and TypeScript: resolution smearing, Landau with Gauss, pileup energy, inversion of characteristic functions, waveform deconvolution, optimal filters, event shapes, jet images and beam tune, with uncertainties. The code is the Rust crate `ricemath-hep-spectral`, built to WebAssembly. Results have the same bits as the Rust results. The package is not published yet.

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
- Counts and sizes are whole numbers from 0 to 2^32-1. No integer in this package can be above 2^53, so no `bigint` is used.
- Text is only in errors.
- Each call copies its input into the module, and gives the memory back at the end, also after an error.

## Errors

Each function throws `HepSpectralError` (a subclass of `Error`). It has `kind` (1 input, 2 length, 3 overflow, 4 null pointer, 5 internal), `argument` (the name of the argument that breaks the rule) and `reason`. The name is the JavaScript name when the wrapper finds the error, and the Rust name (for example `std_dev`, `momenta`, `limits`) when the library finds it. An exception of a callback (`phi` or `f`) goes to the caller.

## Uncertainty

A function `f` that takes measured samples takes the optional argument `stdDev`. Then it returns `{ value, stdDev }`. `fU` (for example `smearU`) always needs `stdDev`. `stdDev` is one standard uncertainty for each sample, or one value for all samples. Each value is finite and not negative; if not, the error names `std_dev`. The errors of two samples are independent. For a linear transform the variances are exact. For a function that is not linear the result uses the first derivative. The value part has the same bits as without `stdDev`; `stdDev` of zeros gives zero.

## Functions

| Function | What it does |
| --- | --- |
| `init(source?)` | Load the module. |
| `langausPdf(x, parameters, stdDev?)`, `langausPdfU` | Landau density with Gauss resolution. `parameters` is `{ location, width, sigma }`. |
| `langausCdf(x, parameters, stdDev?)`, `langausCdfU` | The distribution. |
| `langausMode(parameters)` | The mode. |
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

Only `f64` is in this package.

## Release notes

- 0.1.0: first version. Not published yet. See [the changelog](https://github.com/ricemath/ricemath-hep-spectral/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
