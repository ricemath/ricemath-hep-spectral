# ricemath-hep-spectral for Java

One dependency. The released jar holds the C library, so you install no other file.

The package is not on Maven Central yet. When the package is on Maven Central, this command installs it:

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

To use the source today:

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
