# ricemath-hep-spectral for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

One dependency. The released jar holds the C library, so you install no other file.

Install the package with Maven:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-hep-spectral</artifactId>
  <version>0.1.0</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-hep-spectral:0.1.0'
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-hep-spectral-capi`
2. Compile the classes: `javac --release 22 -d java/classes $(find java/src/main/java -name '*.java')`
3. Make the jar: `jar --create --file ricemath-hep-spectral.jar -C java/classes .`
4. Start the JVM with the jar on the class path and the system property
   `-Dricemath.hep-spectral.lib=<path of the C library file>`
   (for example `target/release/libricemath_hep_spectral_capi.so` on Linux).

Start the JVM with `--enable-native-access=ALL-UNNAMED`. Java 22 or later.

## Platforms

The jar holds `native/<os>-<arch>/<file>` for these platforms:

- linux-x86_64, linux-aarch64
- macos-x86_64, macos-aarch64
- windows-x86_64, windows-aarch64

The loader writes the file to a private temporary folder and removes it at exit.
For a platform that the jar does not hold, the error names the platform and the
system property `ricemath.hep-spectral.lib`. Set that property (or the variable
`RICEMATH_HEP_SPECTRAL_LIB`) to the path of your own library.

## Functions

Each scalar function has a `float` form and a `double` form in `HepSpectral`.

- `langausPdf`
- `langausCdf`
- `langausPdfU`
- `langausCdfU`
- `langausMode`
- `foxWolfram`
- `jetImageFilter`
- `jetImageFilterU`
- `foxWolframU`
- `densityAt`
- `distributionAt`
- `compoundPoissonScratchLen`
- `compoundPoisson`
- `compoundPoissonPanjer`
- `compoundPoissonU`
- `optimalFilter`
- `applyFilter`
- `applyFilterU`
- `smearScratchLen`
- `smearKernelScratchLen`
- `thrust`
- `thrustU`
- `sphericity`
- `sphericityU`
- `linearTensor`
- `linearTensorU`
- `eventIsotropyWorkLen`
- `eventIsotropy`
- `smear`
- `smearKernel`
- `smearU`
- `smearKernelU`
- `transverseMomentum`
- `beamTune`
- `beamTuneU`
- `wienerDeconvolve`
- `wienerDeconvolveU`

`langausPdfBatch` and `langausCdfBatch` take a `double[]` of points, one parameter
set and a caller result array of the same length. Each makes one C call per table.
An invalid row gets NaN. The other rows are written before the scalar error is thrown.
A length error leaves the result array unchanged. These calls have only a `double` form.
See [the SIMD decisions](../docs/benchmarks.md#batch-calls-and-simd).

## Release notes

- 0.1.0: first version. See [the changelog](https://github.com/ricemath/ricemath-hep-spectral/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
