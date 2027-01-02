# ricemath-hep-spectral for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

This package gives Swift 6 programs on Linux the functions of the library. It turns the measured signals of a particle-physics experiment into numbers: it smears curves like a detector, models energy loss and pileup, and finds pulse sizes, beam tunes and event shapes. Most functions have a form that also gives a standard deviation.

The package has no dependency. It calls the C library of this project. The parts for iPhone and Mac are not in this release.

## Install

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-hep-spectral-capi`
2. Add the `swift/` folder as a path dependency in your `Package.swift`:

```swift
dependencies: [
    .package(path: "../ricemath-hep-spectral/swift")
],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathHepSpectral", package: "swift")])
]
```

3. Build with the folder of the C library on the linker command line. `target/release` is the folder where cargo put `libricemath_hep_spectral_capi.so`:

```text
swift build -Xlinker -L/path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release
```

## Example

The example smears one narrow peak, reads the standard deviation of each sample, reads one value of the energy-loss density, and then makes an error on purpose.

```swift
import Foundation
import RiceMathHepSpectral

func rounded(_ x: Double) -> Double {
    (x * 10_000).rounded() / 10_000
}

do {
    // Smear a narrow peak. The result has a standard deviation for each sample.
    let density: [Double] = [0, 0, 1, 0, 0]
    let deviation: [Double] = [0, 0, 0.1, 0, 0]
    let smeared = try HepSpectral.smearU(density, stdDev: deviation, step: 1.0, resolution: 1.0)
    print("value: \(smeared.value.map(rounded))")
    print("std dev: \(smeared.stdDev.map(rounded))")

    // One value of the Landau-Gauss density.
    let pdf = try HepSpectral.langausPdf(0.0, parameters: [0.0, 1.0, 0.5])
    print("langaus pdf: \(rounded(pdf))")

    // A width below zero is an error: it names the kind and the argument.
    _ = try HepSpectral.langausPdf(0.0, parameters: [0.0, -1.0, 0.5])
} catch let error as HepSpectralError {
    print("error: kind \(error.kind), argument \(error.name)")
}
```

Output:

```text
value: [0.0535, 0.2426, 0.3982, 0.2426, 0.0535]
std dev: [0.0053, 0.0243, 0.0398, 0.0243, 0.0053]
langaus pdf: 0.1713
error: kind invalid, argument width
```

## How to read an error

Each function that can fail has `throws`. It throws a `HepSpectralError`. The error has three parts:

- `kind`: a `HepSpectralErrorKind`. `invalid` means a value is not allowed. `length` means an array has the wrong length. `overflow` means that a result does not fit. `null` and `internalFault` should not occur.
- `name`: the name of the argument that is wrong, for example `width`.
- `reason`: a short text that says which rule the argument broke.

A closure that you give to `densityAt`, `distributionAt` or `transverseMomentum` can throw. The solve stops and your error is thrown again, unchanged.

## How to read a result with a standard deviation

A function with the letter `U` at the end takes the standard deviation of each input and gives the standard deviation of each result. An array result comes as `Uncertain` with two arrays: `value` and `stdDev`. A single result comes as `Pair` (first and second value). `applyFilterU` gives a `Quad`: `value` and `stdDev`, each a `Pair`. A standard deviation has the unit of its value.

Float forms: each function that has a real argument has a `Double` form and a `Float` form. Both forms share one name. The three length functions have no real argument. They take `precision: .double` or `precision: .float`.

## Functions

All functions are static members of `HepSpectral`. A table line shows the `Float` and the uncertain (`U`) forms with the plain form. Arrays of momenta have one row `[px, py, pz]` for each particle, in one momentum unit. Grid values use the unit of the grid.

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `smearScratchLen` | `n` (count), `step` (grid unit), `resolution` (grid unit) | count of entries |
| `smearKernelScratchLen` | `n` (count), `kernelLength` (count), `precision` | count of entries |
| `smear`, `smearU` | `density` (one unit), `stdDev` (same unit, `U` only), `step`, `resolution` (grid unit) | blurred samples, same unit as `density`; `U` adds the standard deviation |
| `smearKernel`, `smearKernelU` | `density` (one unit), `stdDev` (`U` only), `kernel` (weights, no unit) | blurred samples, same unit as `density`; `U` adds the standard deviation |
| `langausPdf`, `langausCdf` | `x` (energy), `parameters` `[location, width, sigma]` (energy) | density (1 / energy) or probability (no unit) |
| `langausPdfU`, `langausCdfU` | `x`, `parameters`, `stdDev` `[3]` (energy) | `Pair`: value and standard deviation |
| `langausMode` | `parameters` `[location, width, sigma]` (energy) | place of the maximum (energy) |
| `compoundPoissonScratchLen` | `n` (count), `singleLength` (count), `precision` | count of entries |
| `compoundPoisson`, `compoundPoissonPanjer`, `compoundPoissonU` | `mean` (count of events), `single` (probabilities, no unit), `stdMean`, `stdSingle` (`U` only), `count` | probabilities of the total, no unit; `U` adds the standard deviation |
| `densityAt`, `distributionAt` | `phi` (closure for t, 1 / x unit), `x`, `limits` | `Inverted`: value (1 / x unit, or no unit for the distribution) and an error estimate |
| `transverseMomentum` | `f` (closure for b), `q`, `step`, `terms` | `Inverted`: value and error estimate |
| `foxWolfram`, `foxWolframU` | `momenta` (momentum unit), `stdDev` (`U` only), `moments` (count) | moments, no unit; `U` adds the standard deviation |
| `thrust`, `thrustU` | `momenta` (momentum unit), `stdDev` (`U` only) | thrust, major and minor with their axes, no unit; `U` adds one standard deviation |
| `sphericity`, `sphericityU` | `momenta`, `stdDev` (`U` only) | sphericity, aplanarity and three eigenvalues, no unit; `U` adds a `Pair` |
| `linearTensor`, `linearTensorU` | `momenta`, `stdDev` (`U` only) | `c`, `d` and three eigenvalues, no unit; `U` adds a `Pair` |
| `eventIsotropyWorkLen` | `particles` (count), `precision` | count of entries |
| `eventIsotropy` | `momenta` (momentum unit), `ringPoints` (count) | isotropy, no unit |
| `jetImageFilter`, `jetImageFilterU` | `image` (pixel unit), `stdDev` (`U` only), `shape` (rows, columns), `kernel` (weights), `kernelShape` | filtered image, same unit as `image`; `U` adds the standard deviation |
| `optimalFilter` | `pulse`, `slope` (signal unit), `covariance` (signal unit squared) | `OptimalFilterResult`: weights for amplitude and time, and their variances |
| `applyFilter`, `applyFilterU` | `samples` (signal unit), `amplitudeWeights`, `timeWeights`, `stdDev` (`U` only) | `Pair`: amplitude (signal unit) and amplitude times time; `U` gives a `Quad` |
| `beamTune`, `beamTuneU` | `turns` (one position for each turn), `stdDev` (`U` only) | tune (cycles for each turn); `U` gives a `Pair` |
| `wienerDeconvolve`, `wienerDeconvolveU` | `data` (signal unit), `response`, `noisePower`, `signalPower`, `stdDev` (`U` only) | restored samples, same unit as `data`; `U` adds the standard deviation |

`langaus_pdf_batch` (`langausPdfBatch`) and `langaus_cdf_batch` (`langausCdfBatch`)
need array output buffers at the C boundary.
The other languages get the batch calls with a later task.
Use `langausPdf` and `langausCdf` for each row until then.

## Release notes

- 0.1.0: first version of the Swift package for Swift 6 on Linux. It is not published. The parts for iPhone and Mac are not in this release. See [the changelog](https://github.com/ricemath/ricemath-hep-spectral/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
