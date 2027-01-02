# ricemath-hep-spectral for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

Kotlin layer over the Java package. It does no calculation and makes no native call of its own: each function calls the Java class `HepSpectral`.

The Kotlin package is for the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

Install the Java package first, from Maven Central. It holds the class `HepSpectral` that this layer calls. Gradle:

```groovy
implementation 'com.ricemath:ricemath-hep-spectral:0.1.0'
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-hep-spectral-capi`
2. Compile the Java classes: `javac --release 22 -d build/java $(find java/src/main -name '*.java')`
3. Compile the Kotlin layer: `kotlinc -jvm-target 22 -cp build/java -d build/kotlin $(find kotlin/src/main -name '*.kt')`
4. Start the JVM with `build/kotlin`, `build/java` and `kotlin-stdlib.jar` on the class path, with `--enable-native-access=ALL-UNNAMED`, and with `-Dricemath.hep-spectral.lib=<path of the C library file>` (for example `target/release/libricemath_hep_spectral_capi.so` on Linux).

## Example

The functions are in the object `Hep` of the package `com.ricemath.hepspectral.kotlin`. Each function has a `Double` form and a `Float` form. Arguments have names, and some have default values.

```kotlin
import com.ricemath.hepspectral.kotlin.Hep
import com.ricemath.hepspectral.kotlin.HepSpectralException

fun main() {
    val density = doubleArrayOf(0.0, 0.0, 1.0, 0.0, 0.0)
    val smeared = Hep.smear(density, step = 1.0, resolution = 1.0)
    println("smeared: " + smeared.joinToString(prefix = "[", postfix = "]") { "%.6f".format(it) })
    val u = Hep.smearU(density, DoubleArray(5) { 0.1 }, step = 1.0, resolution = 1.0)
    println("uncertainty: " + u.stdDev().joinToString(prefix = "[", postfix = "]") { "%.6f".format(it) })
    println("tune: " + "%.6f".format(Hep.beamTune(doubleArrayOf(1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0, 0.0))))
    try {
        Hep.smear(density, step = 0.0, resolution = 1.0)
    } catch (e: HepSpectralException) {
        println("error: " + e.kind() + " " + e.name() + ": " + e.reason())
    }
}
```

Output:

```text
smeared: [0.053450, 0.242619, 0.398249, 0.242619, 0.053450]
uncertainty: [0.046941, 0.052840, 0.053108, 0.052840, 0.046941]
tune: 0.250000
error: INVALID step: must be finite and positive
```

## How to read an error

A bad input throws `HepSpectralException`. It has three parts: `kind()` (`INVALID` for a bad value, `LENGTH` for a wrong length), `name()` (the argument that is wrong) and `reason()` (the broken rule). In the example, `step` is 0, so the call throws with `name()` equal to `step`. An exception that your own callback throws stops the solve and is thrown again as it is.

## How to read a result with a standard deviation

A function with a name that ends in `U` takes the standard deviation of its inputs and gives a result with a standard deviation. For an array result, `value()` and `stdDev()` are two arrays of the same length. For a number result, `first()` is the value and `second()` is its standard deviation. The event shape functions give `value()` and `stdDev()`. A standard deviation of 0 for each input gives a standard deviation of 0.

## Functions

Each function has a `Double` form and a `Float` form. The `Float` form has the same name and takes `Float` and `FloatArray` in place of `Double` and `DoubleArray`; it shares the line of the `Double` form. The library has no `bulk` or `batch` call now.

| Function | Inputs (unit) | Result (unit) |
|---|---|---|
| `smearScratchLen` | `n` (count), `step` (grid unit), `resolution` (grid unit) | count of entries |
| `smearKernelScratchLen` | `n`, `kernelLen` (counts) | count of entries |
| `smear` | `density` (per grid unit), `step`, `resolution` (grid unit) | array, same unit as `density` |
| `smearKernel` | `density`, `kernel` (odd length, weights with no unit) | array, same unit as `density` |
| `smearU` | `density`, `stdDev` (same unit), `step`, `resolution` | `value` and `stdDev` arrays, unit of `density` |
| `smearKernelU` | `density`, `stdDev`, `kernel` | `value` and `stdDev` arrays, unit of `density` |
| `langausPdf` | `x` (energy unit), `parameters` (location, width, sigma; energy unit) | density per energy unit |
| `langausCdf` | `x`, `parameters` (as above) | probability, no unit |
| `langausPdfU` | `x`, `parameters`, `stdDev` of the parameters | `first` (density per energy unit), `second` (its standard deviation) |
| `langausCdfU` | `x`, `parameters`, `stdDev` of the parameters | `first` (probability), `second` (its standard deviation) |
| `langausMode` | `parameters` (energy unit) | position of the peak, energy unit |
| `foxWolfram` | `momenta` (rows of px, py, pz; GeV), `moments` (count) | array of moments, no unit |
| `foxWolframU` | `momenta`, `stdDev` (same shape, GeV), `moments` | `value` and `stdDev` arrays, no unit |
| `jetImageFilter` | `image` (row by row), `shape` (rows, columns), `kernel`, `kernelShape` | array, unit of `image` |
| `jetImageFilterU` | `image`, `stdDev`, `shape`, `kernel`, `kernelShape` | `value` and `stdDev` arrays, unit of `image` |
| `densityAt` | `x`, `limits`, function `phi` of `t` (complex, no unit) | `value` (per unit of `x`) and `error` |
| `distributionAt` | `x`, `limits`, function `phi` of `t` | `value` (probability) and `error` |
| `compoundPoissonScratchLen` | `n`, `singleLen` (counts) | count of entries |
| `compoundPoisson` | `mean` (count of events), `single` (probabilities), `n` | array of `n` probabilities (FFT method) |
| `compoundPoissonPanjer` | `mean`, `single`, `n` | array of `n` probabilities (Panjer method) |
| `compoundPoissonU` | `mean`, `single`, `stdMean`, `stdSingle`, `n` | `value` and `stdDev` arrays, probabilities |
| `optimalFilter` | `pulse`, `slope`, `covariance` (signal unit, squared for `covariance`) | weights, variances |
| `applyFilter` | `samples`, `amplitudeWeights`, `timeWeights` | `first` (amplitude), `second` (amplitude times time) |
| `applyFilterU` | `samples`, `amplitudeWeights`, `timeWeights`, `stdDev` (signal unit) | `value` and `stdDev`, each a pair |
| `transverseMomentum` | `q`, `step`, `terms`, function `f` of `b` | `value` and `error` |
| `beamTune` | `turns` (position per turn) | tune, turns^-1 (cycles per turn) |
| `beamTuneU` | `turns`, `stdDev` (position unit) | `first` (tune), `second` (its standard deviation) |
| `wienerDeconvolve` | `data`, `response`, `noisePower`, `signalPower` | array, unit of `data` |
| `wienerDeconvolveU` | `data`, `response`, `noisePower`, `signalPower`, `stdDev` | `value` and `stdDev` arrays, unit of `data` |
| `thrust` | `momenta` (GeV) | `thrust`, `axis`, `major`, `majorAxis`, `minor`, no unit |
| `thrustU` | `momenta`, `stdDev` (GeV) | `value` and `stdDev` (one number) |
| `sphericity` | `momenta` (GeV) | `sphericity`, `aplanarity`, `eigenvalues`, no unit |
| `sphericityU` | `momenta`, `stdDev` (GeV) | `value` and `stdDev` (a pair) |
| `linearTensor` | `momenta` (GeV) | `c`, `d`, `eigenvalues`, no unit |
| `linearTensorU` | `momenta`, `stdDev` (GeV) | `value` and `stdDev` (a pair) |
| `eventIsotropy` | `momenta` (GeV), `ringPoints` (count) | number, no unit |
| `eventIsotropyWorkLen` | `particles` (count) | count of entries |

## Release notes

`langausPdfBatch` and `langausCdfBatch` need array output buffers at the C boundary.
The other languages get the batch calls with a later task.
Use `langausPdf` and `langausCdf` for each row until then.

- 0.1.0: first version. See [the changelog](https://github.com/ricemath/ricemath-hep-spectral/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
