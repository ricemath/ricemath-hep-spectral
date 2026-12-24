# ricemath-hep-spectral for Java

One dependency. No C library to install: the jar holds it.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-hep-spectral</artifactId>
  <version>0.0.0</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-hep-spectral:0.0.0'
```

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

Each function has a `float` form and a `double` form in `HepSpectral`.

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
