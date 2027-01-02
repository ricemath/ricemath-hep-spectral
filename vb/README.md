# ricemath-hep-spectral for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

This library turns the measured signals of a particle-physics experiment into the numbers that a physicist wants.
It smears curves like a real detector, models energy loss and pileup, and reads pulses and beam frequencies from noisy samples.
Most functions can also return the standard uncertainty of each result.

Visual Basic has no separate wrapper. A Visual Basic program calls the .NET assembly `RiceMath.HepSpectral` of the page [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md).
This page is for VB.NET with .NET 10 or newer. VBA in Office is not covered: see the page [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md).

## Install

You need .NET 10 or newer and a Rust toolchain. If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-hep-spectral-capi`
2. In your project file, add a project reference to the C# assembly:
   `<ProjectReference Include="csharp/src/RiceMath.HepSpectral.csproj" />`
3. Set the environment variable `RICEMATH_HEP_SPECTRAL_LIB` to the path of the built C library
   (for example `target/release/libricemath_hep_spectral_capi.so` on Linux).

## Example

```vb
Imports System
Imports System.Globalization
Imports RiceMath.HepSpectral

Module Program
    Sub Main()
        Dim inv As CultureInfo = CultureInfo.InvariantCulture

        ' Pileup: on average 2 particles, each deposits 1 or 2 units with equal chance.
        Dim deposits As Double() = {0.0, 0.5, 0.5}
        Dim p As Double() = HepSpectral.CompoundPoisson(2.0, deposits, 6)
        Console.WriteLine(String.Join(" ", Array.ConvertAll(p, Function(v As Double) v.ToString("F4", inv))))

        ' Most probable energy loss of the Landau-Gauss shape.
        Dim mode As Double = HepSpectral.LangausMode(New Langaus(Of Double)(1.0, 0.1, 0.05))
        Console.WriteLine(mode.ToString("F4", inv))
    End Sub
End Module
```

Output:

```text
0.1353 0.1353 0.2030 0.1579 0.1410 0.0914
0.9897
```

## Errors

When the library rejects an input, the method throws `HepSpectralException`. The process goes on.
The exception has three fields:

- `Kind`: `Invalid`, `Length`, `Overflow`, `Null` or `Internal`.
- `Name`: the argument that the library rejected.
- `Reason`: the reason, in plain words.

```vb
Try
    HepSpectral.Smear(New Double() {1.0, 2.0, 3.0}, -1.0, 0.1)
Catch e As HepSpectralException
    Console.WriteLine(e.Kind.ToString() & " | " & e.Name & " | " & e.Reason)
End Try
```

The output is `Invalid | step | must be finite and positive`.

## Results with a standard deviation

A method with `U` at the end also takes the standard deviation of each input.
It returns the value and its standard deviation together. For example, `SmearU` returns an `Uncertain(Of Double)`.
Its field `Value` is the blurred curve. Its field `StdDev` holds one standard deviation for each point of the curve.
Some methods return a `Pair` or a `WithUncertainty` value instead: the field `StdDev` or `Second` is the standard deviation.

```vb
Dim u As Uncertain(Of Double) = HepSpectral.SmearU(New Double() {0.1, 0.5, 1.0, 0.5, 0.1}, New Double() {0.01, 0.01, 0.01, 0.01, 0.01}, 1.0, 0.7)
Console.WriteLine(u.Value.Length & " " & u.StdDev.Length)
```

## Functions

All methods are `Shared` members of the class `HepSpectral`. Each has a `Double` form. Where the library has an `f32` form, an overload takes `Single` values. A method with `U` at the end adds the standard deviation. For the meaning and the units of each function, see the [function reference](https://ricemath.com) and the page [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md).

| Function | What it does |
| --- | --- |
| `Smear(density, step, resolution)` | Blurs a curve on an evenly spaced grid with a Gaussian. |
| `SmearU(density, stdDev, step, resolution)` | The same, with standard deviations. |
| `SmearKernel(density, kernel)` | Blurs a curve with a kernel that you give. |
| `SmearKernelU(density, kernel, ...)` | The same, with standard deviations. |
| `LangausPdf(x, parameters)` | Density of the Landau-Gauss shape. |
| `LangausCdf(x, parameters)` | Cumulative probability of the Landau-Gauss shape. |
| `LangausPdfU(x, parameters, ...)` | Density, with its standard deviation. |
| `LangausCdfU(x, parameters, ...)` | Cumulative probability, with its standard deviation. |
| `LangausMode(parameters)` | The most probable energy loss. |
| `FoxWolfram(momenta, moments)` | The Fox-Wolfram moments of an event. |
| `FoxWolframU(momenta, ...)` | The same, with standard deviations. |
| `JetImageFilter(image, shape, kernel, kernelShape)` | Filters a jet image. |
| `JetImageFilterU(image, ...)` | The same, with standard deviations. |
| `DensityAt(phi, x, limits)` | Probability density from a characteristic function. |
| `DistributionAt(phi, x, limits)` | Cumulative probability from a characteristic function. |
| `TransverseMomentum(f, q, step, terms)` | A transverse-momentum integral. |
| `CompoundPoisson(mean, single, n)` | Pileup probabilities, by Fourier transform. |
| `CompoundPoissonPanjer(mean, single, n)` | Pileup probabilities, by the Panjer recursion. |
| `CompoundPoissonU(mean, single, ...)` | Pileup probabilities, with standard deviations. |
| `OptimalFilter(pulse, slope, covariance)` | Weights that read the height and the arrival time of a pulse. |
| `ApplyFilter(samples, amplitudeWeights, timeWeights)` | Applies the weights to samples. |
| `ApplyFilterU(samples, ...)` | The same, with standard deviations. |
| `BeamTune(turns)` | The tune of a beam from turn-by-turn readings. |
| `BeamTuneU(turns, ...)` | The same, with standard deviations. |
| `WienerDeconvolve(data, response, noisePower, signalPower)` | Undoes the blur of a detector in a waveform. |
| `WienerDeconvolveU(data, ...)` | The same, with standard deviations. |
| `Thrust(momenta)` | The thrust of an event, its axes, the thrust major and the thrust minor. |
| `ThrustU(momenta, stdDev)` | The same, with the standard deviation of the thrust. |
| `Sphericity(momenta)` | The sphericity, the aplanarity and the eigenvalues of the momentum tensor. |
| `SphericityU(momenta, stdDev)` | The same, with standard deviations. |
| `LinearTensor(momenta)` | The C and D parameters and the eigenvalues of the linear momentum tensor. |
| `LinearTensorU(momenta, stdDev)` | The same, with standard deviations. |
| `EventIsotropy(momenta, ringPoints)` | The distance between the transverse momentum of an event and an even ring. |
| `EventIsotropyWorkLen(ringPoints)` | The size of the work space of the C call. |
| `SmearScratchLen(...)` | The size of the work space of the C call. |
| `SmearKernelScratchLen(...)` | The size of the work space of the C call. |
| `CompoundPoissonScratchLen(...)` | The size of the work space of the C call. |

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
