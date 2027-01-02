# ricemath-hep-spectral for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

This library turns the measured signals of a particle-physics experiment into the numbers that a physicist wants.
It smears curves like a real detector, models energy loss and pileup, and reads pulses and beam frequencies from noisy samples.
Most functions can also return the standard uncertainty of each result.

## Install

You need .NET 10 or later. The package is `RiceMath.HepSpectral`. It uses no other package.

Install the package:

```
dotnet add package RiceMath.HepSpectral
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-hep-spectral-capi`
2. Build the project: `dotnet build csharp/src/RiceMath.HepSpectral.csproj`
3. In your project, add a reference to it: `dotnet add reference csharp/src/RiceMath.HepSpectral.csproj`
4. Set the environment variable `RICEMATH_HEP_SPECTRAL_LIB` to the path of the C library file
   (for example `target/release/libricemath_hep_spectral_capi.so` on Linux).

The package holds the C library in `runtimes/<rid>/native/` for these platforms:
`linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.
Each one is built on a real runner of that platform (`.github/workflows/nuget.yml`).
The workflow builds and tests the package. It does not upload it.
On any other platform, build the C library and set `RICEMATH_HEP_SPECTRAL_LIB`.

The assembly calls the C library `ricemath_hep_spectral_capi`. The loader looks for it in this order:

1. The file that the environment variable `RICEMATH_HEP_SPECTRAL_LIB` names.
2. The file `runtimes/<rid>/native/` next to the assembly (the package puts it there).
3. The system library path.

When none works, the error names the variable and the file name that it expected
(`libricemath_hep_spectral_capi.so` on Linux, `libricemath_hep_spectral_capi.dylib` on macOS,
`ricemath_hep_spectral_capi.dll` on Windows).

## Example

```csharp
using RiceMath.HepSpectral;

// Pileup: on average 2 particles, each deposits 1 or 2 units with equal chance.
double[] p = HepSpectral.CompoundPoisson(2.0, new double[] { 0.0, 0.5, 0.5 }, 6);
Console.WriteLine(string.Join(" ", p.Select(v => v.ToString("F4", System.Globalization.CultureInfo.InvariantCulture))));

// Most probable energy loss of the Landau-Gauss shape.
var mode = HepSpectral.LangausMode(new Langaus<double>(1.0, 0.1, 0.05));
Console.WriteLine(mode.ToString("F4", System.Globalization.CultureInfo.InvariantCulture));
```

Output:

```
0.1353 0.1353 0.2030 0.1579 0.1410 0.0914
0.9897
```

## Errors

When the library rejects an input, the method throws `HepSpectralException`. The process goes on.
The exception has three fields:

- `Kind`: `Invalid`, `Length`, `Overflow`, `Null` or `Internal`.
- `Name`: the argument that the library rejected.
- `Reason`: the reason, in plain words.

```csharp
try
{
    HepSpectral.Smear(new double[] { 1, 2, 3 }, -1.0, 0.1);
}
catch (HepSpectralException e)
{
    Console.WriteLine(e.Kind + " | " + e.Name + " | " + e.Reason);
}
```

Output:

```
Invalid | step | must be finite and positive
```

A callback that throws does not cross the C call. The solve stops and the same exception comes out of the method.

## Functions

All methods are `static` in the class `HepSpectral`. Each has a `double` form. Where the library has an
`f32` form, an overload takes `float` values and returns `float` results. A slice is a `ReadOnlySpan<double>`
(or `ReadOnlySpan<float>`). A method with `U` at the end also takes the standard uncertainty of each input
and returns the standard uncertainty of each result.

Result types are `readonly record struct` values: `Pair<T>`, `Quad<T>`, `Complex<T>`, `Inverted<T>` (value and
absolute error estimate), `Langaus<T>`, `Limits<T>` and `Uncertain<T>` (array and standard uncertainties). Event shapes use `ThrustResult<T>`, `SphericityResult<T>`, `LinearTensorResult<T>` and `WithUncertainty<TValue, TStd>`.

Each function of the C header has a method or an exclusion below.
Two C functions are not public methods of their own:
`SmearKernelScratchLen` and `CompoundPoissonScratchLen` only tell the C call how much work space to
reserve; the library does this for you, so you never call them. (They exist as public methods for the
size they return.)

- `Smear(density, step, resolution)`: blurs a curve on an evenly spaced grid with a Gaussian. `step` and `resolution` are in the unit of the grid. Returns the blurred curve. `SmearU` adds uncertainties.
- `SmearKernel(density, kernel)`: blurs a curve with a kernel that you give. `SmearKernelU` adds uncertainties.
- `LangausPdf(x, parameters)`, `LangausCdf(x, parameters)`: density and cumulative probability of the Landau-Gauss shape. `parameters` are location, width and sigma, in the unit of `x`. `LangausPdfU` and `LangausCdfU` take the standard uncertainty of the parameters and return a `Pair`.
- `LangausMode(parameters)`: the most probable value.
- `FoxWolfram(momenta, moments)`: the Fox-Wolfram moments of an event. `FoxWolframU` adds uncertainties.
- `JetImageFilter(image, shape, kernel, kernelShape)`: filters a jet image of `(Rows, Columns)` values. `JetImageFilterU` adds uncertainties.
- `DensityAt(phi, x, limits)`, `DistributionAt(phi, x, limits)`: probability density and cumulative probability at `x`, from the characteristic function `phi` (a delegate that returns `Complex<double>`). `limits` hold the tolerance, the largest argument and the largest number of panels. Returns the value and an error estimate.
- `TransverseMomentum(f, q, step, terms)`: a transverse-momentum integral of the function `f` (a delegate).
- `CompoundPoisson(mean, single, n)`, `CompoundPoissonPanjer(mean, single, n)`: probabilities of the total energy of a random number of deposits. `CompoundPoissonU` adds uncertainties.
- `OptimalFilter(pulse, slope, covariance)`: weights that read the height and the arrival time of a pulse from noisy samples.
- `ApplyFilter(samples, amplitudeWeights, timeWeights)`: applies the weights and returns amplitude and time. `ApplyFilterU` adds uncertainties and returns a `Quad`.
- `BeamTune(turns)`: the tune of a beam from turn-by-turn readings. `BeamTuneU` adds uncertainties.
- `WienerDeconvolve(data, response, noisePower, signalPower)`: undoes the blur of a detector in a waveform. `WienerDeconvolveU` adds uncertainties.
- `Thrust(momenta)`: the thrust of an event, its axis, the thrust major and the thrust minor. `momenta` holds `px, py, pz` of each particle in one unit; at most 24 particles. The thrust has no unit. Returns a `ThrustResult`. `ThrustU(momenta, stdDev)` adds the uncertainty of the thrust.
- `Sphericity(momenta)`: the sphericity, the aplanarity and the three eigenvalues of the momentum tensor (no unit). Returns a `SphericityResult`. `SphericityU` adds the uncertainty of both values as a `Pair`.
- `LinearTensor(momenta)`: the C and D parameters and the three eigenvalues of the linear momentum tensor (no unit). Returns a `LinearTensorResult`. `LinearTensorU` adds the uncertainty of C and D as a `Pair`.
- `EventIsotropy(momenta, ringPoints)`: the distance, in radians, between the transverse momentum of an event and an even ring of `ringPoints` points (1 to 65536). `EventIsotropyWorkLen` is the size of the work space of the C call; the library does this for you.

LangausPdfBatch cannot be called through this wrapper. Use `LangausPdf` for each row.
LangausCdfBatch cannot be called through this wrapper. Use `LangausCdf` for each row.
The C and Python batch calls reduce the cost of calls across the language boundary for a table.
See [the batch choice and SIMD decisions](../docs/benchmarks.md#batch-calls-and-simd).

An empty event, a `momenta` length that is not a multiple of three, a non-finite value, or more than 24 particles for the thrust throws a `HepSpectralException`.

```csharp
double[] momenta = [10, 0, 0, -10, 0, 0];
var thrust = HepSpectral.Thrust(momenta);   // thrust.Thrust is 1
double d = HepSpectral.EventIsotropy(momenta, 4);   // pi / 4
```

- `SmearScratchLen`, `SmearKernelScratchLen`, `CompoundPoissonScratchLen`: the size of the work space of the C call.

For the plain meaning of each function and its units, see the
[function reference](https://ricemath.com).

## Examples in F# and Visual Basic

F#:

```fsharp
open RiceMath.HepSpectral

let mode = HepSpectral.LangausMode(Langaus<double>(1.0, 0.1, 0.05))
printfn "%.4f" mode
```

Visual Basic:

```vb
Imports RiceMath.HepSpectral

Module Program
    Sub Main()
        Dim mode As Double = HepSpectral.LangausMode(New Langaus(Of Double)(1.0, 0.1, 0.05))
        Console.WriteLine(mode.ToString("F4", System.Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

Both print `0.9897`.

## Release notes

- 0.1.0: first release of the C# binding.

More: <https://github.com/ricemath/ricemath-hep-spectral/tree/main/csharp>

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
