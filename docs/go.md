# Go library

**Languages:** [Rust](../README.md) | [C](c-api.md) | Go

## In plain words

This package is a pure Go port of every function of the Rust crate. It smears curves like a detector, models energy loss and pileup, and reads pulses and beam tunes from noisy samples. Many functions have a `U` form that also gives the uncertainty. The package uses the Go standard library only.

## Install

The module is `ricemath.com/hep-spectral`. The package is `hepspectral`. You need Go 1.24 or newer. The package is not published. Use it from a clone. Add a `replace` line to your `go.mod`:

```text
require ricemath.com/hep-spectral v0.1.0
replace ricemath.com/hep-spectral => ../ricemath-hep-spectral/go
```

## Quick start

The first example calls `LangausPdf` with good input. The second example gives a bad width and reads the error.

```go
parameters := hepspectral.Langaus[float64]{Location: 0, Width: 1, Sigma: 0}
density, err := hepspectral.LangausPdf(-3.0, parameters)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("density at -3: %.10g\n", density)
```

```go
parameters := hepspectral.Langaus[float64]{Location: 0, Width: 0, Sigma: 0}
_, err := hepspectral.LangausPdf(1.0, parameters)
var bad *hepspectral.InvalidInputError
if errors.Is(err, hepspectral.ErrInvalidInput) && errors.As(err, &bad) {
	fmt.Printf("argument %q: %s\n", bad.Name, bad.Reason)
	fmt.Println("text:", err)
}
```

<!-- expected output of go/example_test.go -->

```text
density at -3: 0.0006737286139
argument "width": must be finite and positive
text: width: must be finite and positive
```

## Functions

The Go name drops the package name from the front, and the Rust name is in snake case. Every function takes `float32` or `float64` through the type set `Float`.

| Go function | Rust function |
|---|---|
| [`LangausPdf`](#langauspdf) | `langaus_pdf` |
| [`LangausCdf`](#langauscdf) | `langaus_cdf` |
| [`LangausPdfU`](#langauspdfu) | `langaus_pdf_u` |
| [`LangausCdfU`](#langauscdfu) | `langaus_cdf_u` |
| [`LangausMode`](#langausmode) | `langaus_mode` |
| [`FoxWolfram`](#foxwolfram) | `fox_wolfram` |
| [`FoxWolframU`](#foxwolframu) | `fox_wolfram_u` |
| [`JetImageFilter`](#jetimagefilter) | `jet_image_filter` |
| [`JetImageFilterU`](#jetimagefilteru) | `jet_image_filter_u` |
| [`DensityAt`](#densityat) | `density_at` |
| [`DistributionAt`](#distributionat) | `distribution_at` |
| [`CompoundPoisson`](#compoundpoisson) | `compound_poisson` |
| [`CompoundPoissonPanjer`](#compoundpoissonpanjer) | `compound_poisson_panjer` |
| [`CompoundPoissonScratchLen`](#compoundpoissonscratchlen) | `compound_poisson_scratch_len` |
| [`CompoundPoissonU`](#compoundpoissonu) | `compound_poisson_u` |
| [`Smear`](#smear) | `smear` |
| [`SmearKernel`](#smearkernel) | `smear_kernel` |
| [`SmearKernelScratchLen`](#smearkernelscratchlen) | `smear_kernel_scratch_len` |
| [`SmearKernelU`](#smearkernelu) | `smear_kernel_u` |
| [`SmearScratchLen`](#smearscratchlen) | `smear_scratch_len` |
| [`SmearU`](#smearu) | `smear_u` |
| [`ApplyFilter`](#applyfilter) | `apply_filter` |
| [`ApplyFilterU`](#applyfilteru) | `apply_filter_u` |
| [`OptimalFilter`](#optimalfilter) | `optimal_filter` |
| [`WienerDeconvolve`](#wienerdeconvolve) | `wiener_deconvolve` |
| [`WienerDeconvolveU`](#wienerdeconvolveu) | `wiener_deconvolve_u` |
| [`TransverseMomentum`](#transversemomentum) | `transverse_momentum` |
| [`BeamTune`](#beamtune) | `beam_tune` |
| [`BeamTuneU`](#beamtuneu) | `beam_tune_u` |
| [`ComputeThrust`](#computethrust) | `thrust` |
| [`ComputeThrustU`](#computethrustu) | `thrust_u` |
| [`ComputeSphericity`](#computesphericity) | `sphericity` |
| [`ComputeSphericityU`](#computesphericityu) | `sphericity_u` |
| [`ComputeLinearTensor`](#computelineartensor) | `linear_tensor` |
| [`ComputeLinearTensorU`](#computelineartensoru) | `linear_tensor_u` |
| [`EventIsotropyWorkLen`](#eventisotropyworklen) | `event_isotropy_work_len` |
| [`EventIsotropy`](#eventisotropy) | `event_isotropy` |

The types are `Langaus[T]` (Rust `Langaus`), `Inverted[T]`, `InversionLimits[T]`, `PulseEstimate` and the error types in the next section. The type set `Float` is the Rust trait `Float`.

### `LangausPdf`

**In plain words:** Gives the density of the Landau law with Gaussian blur at one point. (Rust `langaus_pdf`.)

**Call:** `LangausPdf(x, parameters) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | unit of x | Point of evaluation | finite |
| `parameters` | `Langaus[T]` | unit of x | Location, Width, Sigma | Width > 0, Sigma >= 0 |

**Result:** The density, in 1 / unit of x.

**Errors:** InvalidInputError (name `location`, `width`, `sigma` or `x`). Cause: an input breaks a limit above. Fix: change the input.

**Example:** Example: see Quick start. The call gives `density at -3: 0.0006737286139`.

**Method:** The steps are the steps of the Rust function `langaus_pdf`; see its doc comment in `src/`.

### `LangausCdf`

**In plain words:** Gives the probability below one point for the same law. (Rust `langaus_cdf`.)

**Call:** `LangausCdf(x, parameters) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | unit of x | Point of evaluation | finite |
| `parameters` | `Langaus[T]` | unit of x | Location, Width, Sigma | Width > 0, Sigma >= 0 |

**Result:** The probability, no unit.

**Errors:** As LangausPdf. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `langaus_cdf`; see its doc comment in `src/`.

### `LangausPdfU`

**In plain words:** Gives the density and its uncertainty from the standard deviations of the parameters. (Rust `langaus_pdf_u`.)

**Call:** `LangausPdfU(x, parameters, stdDev) (value, uncertainty T, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | unit of x | Point | finite |
| `parameters` | `Langaus[T]` | unit of x | Parameters | as LangausPdf |
| `stdDev` | `Langaus[T]` | unit of x | Standard deviation of each parameter | not negative |

**Result:** The density and its standard deviation.

**Errors:** As LangausPdf. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `langaus_pdf_u`; see its doc comment in `src/`.

### `LangausCdfU`

**In plain words:** Gives the probability and its uncertainty. (Rust `langaus_cdf_u`.)

**Call:** `LangausCdfU(x, parameters, stdDev) (value, uncertainty T, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | unit of x | Point | finite |
| `parameters` | `Langaus[T]` | unit of x | Parameters | as LangausPdf |
| `stdDev` | `Langaus[T]` | unit of x | Standard deviation of each parameter | not negative |

**Result:** The probability and its standard deviation.

**Errors:** As LangausPdf. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `langaus_cdf_u`; see its doc comment in `src/`.

### `LangausMode`

**In plain words:** Gives the place of the highest density. (Rust `langaus_mode`.)

**Call:** `LangausMode(parameters) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `parameters` | `Langaus[T]` | unit of x | Parameters | as LangausPdf |

**Result:** The mode, in the unit of x.

**Errors:** As LangausPdf. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `langaus_mode`; see its doc comment in `src/`.

### `FoxWolfram`

**In plain words:** Gives the Fox-Wolfram moments of the momenta of an event. (Rust `fox_wolfram`.)

**Call:** `FoxWolfram(momenta, out) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `momenta` | `[][3]T` | momentum | Three-vectors | at least 1 item |
| `out` | `[]T` | none | Receives the moments | length = moment count |

**Result:** The moments, in out.

**Errors:** LengthError, InvalidInputError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `fox_wolfram`; see its doc comment in `src/`.

### `FoxWolframU`

**In plain words:** Gives the moments and their uncertainty. (Rust `fox_wolfram_u`.)

**Call:** `FoxWolframU(momenta, stdDev, out, outStdDev) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `momenta` | `[][3]T` | momentum | Three-vectors |  |
| `stdDev` | `[][3]T` | momentum | Standard deviations | same length as momenta |
| `out` | `[]T` | none | Moments |  |
| `outStdDev` | `[]T` | none | Their standard deviations | same length as out |

**Result:** The moments and their standard deviations.

**Errors:** LengthError, InvalidInputError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `fox_wolfram_u`; see its doc comment in `src/`.

### `JetImageFilter`

**In plain words:** Filters a jet image with a kernel. (Rust `jet_image_filter`.)

**Call:** `JetImageFilter(image, shape, kernel, kernelShape, out, scratch) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `image` | `[]T` | image unit | Pixels, row by row | length = rows*cols |
| `shape` | `[2]int` | pixels | Rows and columns |  |
| `kernel` | `[]T` | none | Kernel pixels |  |
| `kernelShape` | `[2]int` | pixels | Kernel rows and columns |  |
| `out` | `[]T` | image unit | Receives the result |  |
| `scratch` | `[]T` | none | Work space | long enough |

**Result:** The filtered image, in out.

**Errors:** LengthError, InvalidInputError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `jet_image_filter`; see its doc comment in `src/`.

### `JetImageFilterU`

**In plain words:** Filters a jet image and its standard deviations. (Rust `jet_image_filter_u`.)

**Call:** `JetImageFilterU(image, stdDev, shape, kernel, kernelShape, out, outStdDev, scratch) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `image` | `[]T` | image unit | Pixels |  |
| `stdDev` | `[]T` | image unit | Standard deviations | same length as image |
| `shape` | `[2]int` | pixels | Rows and columns |  |
| `kernel` | `[]T` | none | Kernel pixels |  |
| `kernelShape` | `[2]int` | pixels | Kernel shape |  |
| `out, outStdDev` | `[]T` | image unit | Receive the result |  |
| `scratch` | `[]T` | none | Work space | long enough |

**Result:** The filtered image and its standard deviations.

**Errors:** LengthError, InvalidInputError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `jet_image_filter_u`; see its doc comment in `src/`.

### `DensityAt`

**In plain words:** Finds a probability density from a characteristic function. (Rust `density_at`.)

**Call:** `DensityAt(phi, x, limits) (Inverted[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | `func(T) (T, T)` | none | Characteristic function: real and imaginary part |  |
| `x` | `T` | unit of x | Point | finite |
| `limits` | `*InversionLimits[T]` | none | Limits of the integral | nil for the defaults |

**Result:** An Inverted value: the number and its error estimate.

**Errors:** InvalidInputError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `density_at`; see its doc comment in `src/`.

### `DistributionAt`

**In plain words:** Finds a cumulative probability from a characteristic function. (Rust `distribution_at`.)

**Call:** `DistributionAt(phi, x, limits) (Inverted[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | `func(T) (T, T)` | none | Characteristic function |  |
| `x` | `T` | unit of x | Point | finite |
| `limits` | `*InversionLimits[T]` | none | Limits of the integral | nil for the defaults |

**Result:** An Inverted value.

**Errors:** InvalidInputError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `distribution_at`; see its doc comment in `src/`.

### `CompoundPoisson`

**In plain words:** Gives the law of the sum of a Poisson number of deposits, by FFT. (Rust `compound_poisson`.)

**Call:** `CompoundPoisson(mean, single, out, scratch) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | `T` | count | Mean number of deposits | finite, not negative |
| `single` | `[]T` | probability | Law of one deposit on the grid 0, 1, 2, ... | not empty |
| `out` | `[]T` | probability | Receives the law | not empty |
| `scratch` | `[]T` | none | Work space | at least CompoundPoissonScratchLen |

**Result:** The probabilities, in out.

**Errors:** InvalidInputError, LengthError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `compound_poisson`; see its doc comment in `src/`.

### `CompoundPoissonPanjer`

**In plain words:** Gives the same law by the Panjer recursion, without a scratch buffer. (Rust `compound_poisson_panjer`.)

**Call:** `CompoundPoissonPanjer(mean, single, out) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | `T` | count | Mean number of deposits | finite, not negative |
| `single` | `[]T` | probability | Law of one deposit | not empty |
| `out` | `[]T` | probability | Receives the law | not empty |

**Result:** The probabilities, in out.

**Errors:** InvalidInputError, LengthError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `compound_poisson_panjer`; see its doc comment in `src/`.

### `CompoundPoissonScratchLen`

**In plain words:** Gives the scratch length that CompoundPoisson needs. (Rust `compound_poisson_scratch_len`.)

**Call:** `CompoundPoissonScratchLen(n, singleLen) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | items | Length of out | > 0 |
| `singleLen` | `int` | items | Length of single | > 0 |

**Result:** The scratch length, in items.

**Errors:** LengthError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** `hepspectral.CompoundPoissonScratchLen(40, 4)` prints `scratch length: 512`.

**Method:** The steps are the steps of the Rust function `compound_poisson_scratch_len`; see its doc comment in `src/`.

### `CompoundPoissonU`

**In plain words:** Gives the law and its uncertainty. (Rust `compound_poisson_u`.)

**Call:** `CompoundPoissonU(mean, single, stdMean, stdSingle, out, outStdDev, scratch) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | `T` | count | Mean number of deposits |  |
| `single` | `[]T` | probability | Law of one deposit |  |
| `stdMean` | `T` | count | Standard deviation of mean | not negative |
| `stdSingle` | `[]T` | probability | Standard deviations of single | same length as single |
| `out, outStdDev` | `[]T` | probability | Receive the result |  |
| `scratch` | `[]T` | none | Work space | at least CompoundPoissonScratchLen |

**Result:** The law and its standard deviations.

**Errors:** InvalidInputError, LengthError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `compound_poisson_u`; see its doc comment in `src/`.

### `Smear`

**In plain words:** Blurs a density on a grid with a Gaussian. (Rust `smear`.)

**Call:** `Smear(density, step, resolution, out, scratch) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | `[]T` | density | Samples on a grid |  |
| `step` | `T` | unit of x | Grid step | finite, > 0 |
| `resolution` | `T` | unit of x | Gaussian width | finite, not negative |
| `out` | `[]T` | density | Receives the result | same length as density |
| `scratch` | `[]T` | none | Work space | at least SmearScratchLen |

**Result:** The blurred density, in out.

**Errors:** InvalidInputError, LengthError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `smear`; see its doc comment in `src/`.

### `SmearKernel`

**In plain words:** Blurs a density with any kernel. (Rust `smear_kernel`.)

**Call:** `SmearKernel(density, kernel, out, scratch) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | `[]T` | density | Samples |  |
| `kernel` | `[]T` | none | Kernel samples |  |
| `out` | `[]T` | density | Receives the result |  |
| `scratch` | `[]T` | none | Work space | at least SmearKernelScratchLen |

**Result:** The blurred density, in out.

**Errors:** LengthError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `smear_kernel`; see its doc comment in `src/`.

### `SmearKernelScratchLen`

**In plain words:** Gives the scratch length that SmearKernel needs. (Rust `smear_kernel_scratch_len`.)

**Call:** `SmearKernelScratchLen(n, kernelLen) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | items | Length of density |  |
| `kernelLen` | `int` | items | Length of kernel |  |

**Result:** The scratch length, in items.

**Errors:** OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `smear_kernel_scratch_len`; see its doc comment in `src/`.

### `SmearKernelU`

**In plain words:** Blurs with a kernel and gives the uncertainty. (Rust `smear_kernel_u`.)

**Call:** `SmearKernelU(density, stdDev, kernel, out, outStdDev, scratch) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | `[]T` | density | Samples |  |
| `stdDev` | `[]T` | density | Standard deviations | same length as density |
| `kernel` | `[]T` | none | Kernel |  |
| `out, outStdDev` | `[]T` | density | Receive the result |  |
| `scratch` | `[]T` | none | Work space | at least SmearKernelScratchLen |

**Result:** The result and its standard deviations.

**Errors:** LengthError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `smear_kernel_u`; see its doc comment in `src/`.

### `SmearScratchLen`

**In plain words:** Gives the scratch length that Smear needs. (Rust `smear_scratch_len`.)

**Call:** `SmearScratchLen(n, step, resolution) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | items | Length of density |  |
| `step` | `T` | unit of x | Grid step | finite, > 0 |
| `resolution` | `T` | unit of x | Gaussian width | finite, not negative |

**Result:** The scratch length, in items.

**Errors:** InvalidInputError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** `hepspectral.SmearScratchLen(129, 0.25, 0.5)` prints `scratch length: 1024`.

**Method:** The steps are the steps of the Rust function `smear_scratch_len`; see its doc comment in `src/`.

### `SmearU`

**In plain words:** Blurs with a Gaussian and gives the uncertainty. (Rust `smear_u`.)

**Call:** `SmearU(density, stdDev, step, resolution, out, outStdDev, scratch) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | `[]T` | density | Samples |  |
| `stdDev` | `[]T` | density | Standard deviations | same length as density |
| `step` | `T` | unit of x | Grid step | finite, > 0 |
| `resolution` | `T` | unit of x | Gaussian width | finite, not negative |
| `out, outStdDev` | `[]T` | density | Receive the result |  |
| `scratch` | `[]T` | none | Work space | at least SmearScratchLen |

**Result:** The result and its standard deviations.

**Errors:** InvalidInputError, LengthError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `smear_u`; see its doc comment in `src/`.

### `ApplyFilter`

**In plain words:** Reads the amplitude and the time of a pulse with given weights. (Rust `apply_filter`.)

**Call:** `ApplyFilter(samples, amplitudeWeights, timeWeights) (T, T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | `[]T` | signal unit | Pulse samples |  |
| `amplitudeWeights` | `[]T` | none | Weights for the amplitude | same length as samples |
| `timeWeights` | `[]T` | none | Weights for the time | same length as samples |

**Result:** The amplitude and the time.

**Errors:** LengthError, InvalidInputError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `apply_filter`; see its doc comment in `src/`.

### `ApplyFilterU`

**In plain words:** Reads amplitude and time and gives their uncertainty. (Rust `apply_filter_u`.)

**Call:** `ApplyFilterU(samples, amplitudeWeights, timeWeights, stdDev) (amp, tm, ampStd, tmStd T, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | `[]T` | signal unit | Pulse samples |  |
| `amplitudeWeights` | `[]T` | none | Weights |  |
| `timeWeights` | `[]T` | none | Weights |  |
| `stdDev` | `[]T` | signal unit | Standard deviation of each sample | same length as samples |

**Result:** Amplitude, time and their standard deviations.

**Errors:** LengthError, InvalidInputError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `apply_filter_u`; see its doc comment in `src/`.

### `OptimalFilter`

**In plain words:** Computes the weights of the optimal filter from a pulse shape and the noise. (Rust `optimal_filter`.)

**Call:** `OptimalFilter(pulse, slope, covariance, amplitudeWeights, timeWeights, work) (T, T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pulse` | `[]T` | signal unit | Pulse shape |  |
| `slope` | `[]T` | signal unit per time | Slope of the shape | same length as pulse |
| `covariance` | `[]T` | signal unit squared | Noise covariance, row by row | n*n items |
| `amplitudeWeights, timeWeights` | `[]T` | none | Receive the weights |  |
| `work` | `[]T` | none | Work space | long enough |

**Result:** Two numbers and the weights in the output slices.

**Errors:** LengthError, InvalidInputError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `optimal_filter`; see its doc comment in `src/`.

### `WienerDeconvolve`

**In plain words:** Removes the response of a detector from a waveform. (Rust `wiener_deconvolve`.)

**Call:** `WienerDeconvolve(data, response, noisePower, signalPower, out, scratch) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | signal unit | Measured waveform |  |
| `response` | `[]T` | none | Response of the detector |  |
| `noisePower` | `[]T` | power | Noise power |  |
| `signalPower` | `[]T` | power | Signal power |  |
| `out` | `[]T` | signal unit | Receives the result |  |
| `scratch` | `[]T` | none | Work space | long enough |

**Result:** The restored waveform, in out.

**Errors:** LengthError, InvalidInputError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `wiener_deconvolve`; see its doc comment in `src/`.

### `WienerDeconvolveU`

**In plain words:** Removes the response and gives the uncertainty. (Rust `wiener_deconvolve_u`.)

**Call:** `WienerDeconvolveU(data, response, noisePower, signalPower, stdDev, out, outStdDev, scratch) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | signal unit | Measured waveform |  |
| `response` | `[]T` | none | Response |  |
| `noisePower, signalPower` | `[]T` | power | Powers |  |
| `stdDev` | `[]T` | signal unit | Standard deviations | same length as data |
| `out, outStdDev` | `[]T` | signal unit | Receive the result |  |
| `scratch` | `[]T` | none | Work space | long enough |

**Result:** The waveform and its standard deviations.

**Errors:** LengthError, InvalidInputError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `wiener_deconvolve_u`; see its doc comment in `src/`.

### `TransverseMomentum`

**In plain words:** Computes a transverse-momentum integral of a function. (Rust `transverse_momentum`.)

**Call:** `TransverseMomentum(f, q, step, terms) (Inverted[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | as f | Function to integrate |  |
| `q` | `T` | 1 / length | Transverse variable | finite |
| `step` | `T` | as f | Step | finite, > 0 |
| `terms` | `int` | count | Number of terms | > 0 |

**Result:** An Inverted value.

**Errors:** InvalidInputError, OverflowError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `transverse_momentum`; see its doc comment in `src/`.

### `BeamTune`

**In plain words:** Finds the tune of a beam from turn-by-turn readings. (Rust `beam_tune`.)

**Call:** `BeamTune(turns, work) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `turns` | `[]T` | position | One reading per turn | enough turns |
| `work` | `[]T` | none | Work space | long enough |

**Result:** The tune, in oscillations per turn.

**Errors:** LengthError, InvalidInputError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `beam_tune`; see its doc comment in `src/`.

### `BeamTuneU`

**In plain words:** Finds the tune and its uncertainty. (Rust `beam_tune_u`.)

**Call:** `BeamTuneU(turns, stdDev, work) (T, T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `turns` | `[]T` | position | Readings |  |
| `stdDev` | `[]T` | position | Standard deviations | same length as turns |
| `work` | `[]T` | none | Work space | long enough |

**Result:** The tune and its standard deviation.

**Errors:** LengthError, InvalidInputError. Cause: an input breaks a limit above. Fix: change the input.

**Example:** Call it as in the line above. Go keeps the real example outputs in `go/example_test.go` for the three functions with an example, and replays the fixture rows of the others in `go/replay_test.go`.

**Method:** The steps are the steps of the Rust function `beam_tune_u`; see its doc comment in `src/`.

### `ComputeThrust`

**In plain words:** Gives the thrust, the thrust major and the thrust minor of an event, with their axes. Each value has no unit. (Rust `thrust`.)

**Call:** `ComputeThrust(momenta) (Thrust[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `momenta` | `[][3]T` | momentum | `[px, py, pz]` of each particle, in one unit | 1 to 24 items, finite, not all 0 |

**Result:** A `Thrust[T]` record with `Thrust`, `Axis`, `Major`, `MajorAxis`, `Minor` and `MinorAxis`. For two opposite particles, the major axis is any unit vector perpendicular to the axis.

**Errors:** `LengthError` named `momenta` for an empty list. `InvalidInputError` named `momenta` for a value that is not finite, for all zero, or for more than 24 particles.

**Example:** The gate runs this code (`ExampleComputeThrust` in `go/event_shapes_example_test.go`).

```go
momenta := [][3]float64{{0, 0, 45}, {0, 0, -45}, {1, 2, 3}}
t, err := hepspectral.ComputeThrust(momenta)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("thrust %.4f major %.4f minor %.4f\n", t.Thrust, t.Major, t.Minor)
```

Output:

```text
thrust 0.9924 major 0.0462 minor 0.0000
```

**Method:** The steps are the steps of the Rust function `thrust`: an exact search over all sign choices.

### `ComputeThrustU`

**In plain words:** Gives the thrust record and the uncertainty of the thrust. (Rust `thrust_u`.)

**Call:** `ComputeThrustU(momenta, stdDev) (Thrust[T], T, error)`

**Inputs:** `momenta` as for `ComputeThrust`. `stdDev` is `[][3]T` in the momentum unit, one item for each momentum, finite and not negative.

**Result:** The record of `ComputeThrust` and the uncertainty of the thrust. The record has the same bits as the plain function.

**Errors:** Those of `ComputeThrust`. `LengthError` named `std_dev` when the lengths differ. `InvalidInputError` named `std_dev` for a negative or not finite item.

**Example:** `t, u, err := hepspectral.ComputeThrustU(momenta, stdDev)`.

**Method:** First-order propagation, as in the Rust function `thrust_u`.

### `ComputeSphericity`

**In plain words:** Gives the sphericity, the aplanarity and the three eigenvalues of the momentum tensor. (Rust `sphericity`.)

**Call:** `ComputeSphericity(momenta) (Sphericity[T], error)`

**Inputs:** `momenta` as for `ComputeThrust`, with no limit on the count.

**Result:** A `Sphericity[T]` record with `Sphericity`, `Aplanarity` and `Eigenvalues` (largest first). No unit.

**Errors:** `LengthError` named `momenta` for an empty list. `InvalidInputError` named `momenta` for a value that is not finite or for all zero.

**Example:** `s, err := hepspectral.ComputeSphericity(momenta)`. For two opposite particles, `s.Sphericity` is 0 (the test `TestEventShapesTwoOppositeParticles` checks this).

**Method:** Jacobi rotations on `sum p_a p_b / sum |p|^2`, as in the Rust function `sphericity`.

### `ComputeSphericityU`

**In plain words:** Gives the sphericity record and the uncertainties of the sphericity and the aplanarity. (Rust `sphericity_u`.)

**Call:** `ComputeSphericityU(momenta, stdDev) (Sphericity[T], [2]T, error)`

**Inputs:** As for `ComputeThrustU`.

**Result:** The record and `[sphericity, aplanarity]` uncertainties.

**Errors:** Those of `ComputeSphericity` and the `std_dev` errors of `ComputeThrustU`.

**Example:** `s, u, err := hepspectral.ComputeSphericityU(momenta, stdDev)`.

**Method:** First-order propagation, as in the Rust function `sphericity_u`.

### `ComputeLinearTensor`

**In plain words:** Gives the linear tensor values C and D and the three eigenvalues. (Rust `linear_tensor`.)

**Call:** `ComputeLinearTensor(momenta) (LinearTensor[T], error)`

**Inputs:** As for `ComputeSphericity`.

**Result:** A `LinearTensor[T]` record with `C`, `D` and `Eigenvalues`. No unit.

**Errors:** As for `ComputeSphericity`.

**Example:** `l, err := hepspectral.ComputeLinearTensor(momenta)`.

**Method:** Jacobi rotations on `sum p_a p_b / |p| / sum |p|`, as in the Rust function `linear_tensor`.

### `ComputeLinearTensorU`

**In plain words:** Gives the linear tensor record and the uncertainties of C and D. (Rust `linear_tensor_u`.)

**Call:** `ComputeLinearTensorU(momenta, stdDev) (LinearTensor[T], [2]T, error)`

**Inputs:** As for `ComputeThrustU`.

**Result:** The record and `[C, D]` uncertainties.

**Errors:** As for `ComputeSphericityU`.

**Example:** `l, u, err := hepspectral.ComputeLinearTensorU(momenta, stdDev)`.

**Method:** First-order propagation, as in the Rust function `linear_tensor_u`.

### `EventIsotropyWorkLen`

**In plain words:** Gives the length of the work slice that `EventIsotropy` needs. (Rust `event_isotropy_work_len`.)

**Call:** `EventIsotropyWorkLen(particles) int`

**Inputs:** `particles` is the number of momenta.

**Result:** `2 * particles`.

**Errors:** None.

**Example:** `work := make([]float64, hepspectral.EventIsotropyWorkLen(len(momenta)))`.

**Method:** The work slice holds the angles and the weights.

### `EventIsotropy`

**In plain words:** Gives the distance between the transverse momentum flow of an event and an even ring. The result is in radians. (Rust `event_isotropy`.)

**Call:** `EventIsotropy(momenta, ringPoints, metric, work) (T, error)`

**Inputs:** `momenta` as for `ComputeSphericity`. `ringPoints` is from 1 to 65536. `metric` is `RingMetricArc`. `work` has at least `EventIsotropyWorkLen(len(momenta))` items.

**Result:** The Wasserstein-1 distance with the arc as ground distance.

**Errors:** Those of `ComputeSphericity`. `InvalidInputError` named `ring_points` when out of range, and named `momenta` when all transverse momenta are 0. `LengthError` named `work` when `work` is short.

**Example:** `d, err := hepspectral.EventIsotropy(momenta, 8, hepspectral.RingMetricArc, work)`.

**Method:** The steps are the steps of the Rust function `event_isotropy`.

## Errors

There are 4 error types. Each has a sentinel for `errors.Is`. Use `errors.As` to read the fields.

| Sentinel | Type | Fields | Text (as the Rust `Display`) |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `name: reason` |
| `ErrLength` | `*LengthError` | `Name`, `Expected`, `Found` | `name: length 3, expected 4` |
| `ErrOverflow` | `*OverflowError` | `Function` | `function: the value does not fit` |
| `ErrWrite` | `*WriteError` | none | `the writer reported an error` |

## Number types

Use `float32` or `float64`. A type that has one of them as its underlying type also works. The unit of each value is in the tables above.

## Accuracy

The Go functions take the steps of the Rust code. But the transcendental functions of Go `math` are not the libm algorithms, and Go computes the `float32` ones in `float64`. So a Go result can differ from the Rust result in the last bits. The results are within the tolerance of each fixture row, with the same bounds as the Rust tests. They are not bit-identical to the Rust results. A product that feeds a sum is written `T(x*y) + z`, so no architecture fuses it into an FMA.

## cgo package

Next to the pure Go package, the package `hepspectralcgo` calls the Rust code itself through the C library of `capi/`. Use it when you need the exact Rust results. The import path is `ricemath.com/hep-spectral/cgo`.

Build the static library first, from the root of the repository:

```sh
cargo build --release -p ricemath-hep-spectral-capi
```

The package needs cgo and a C compiler. With `CGO_ENABLED=0` only its package comment is built. The package has the 37 functions of the C header, among them the event-shape functions `ComputeThrust`, `ComputeSphericity`, `ComputeLinearTensor`, their `U` forms, `EventIsotropyWorkLen` and `EventIsotropy`. Each has the name and the arguments of the pure Go function; the cgo `EventIsotropyWorkLen` also returns an error, and the cgo shape functions take `float64` only (the `F32` forms take `float32`). The `float32` form has the suffix `F32`, for example `LangausPdfF32`. The types and the errors are the types and the errors of `hepspectral`. A length error from the C library has no expected and found counts. A callback is a Go function. When it panics, the Rust code stops and the call panics again with the same value.

A test replays each row of `tests/fixtures/values.tsv` with both packages. The two results are inside the tolerance of the row and differ by at most twice that tolerance. The results of one run of `cd go && go test -run '^$' -bench . ./cgo/` on an Intel Xeon E5-2699 v4 are:

| Benchmark | Pure Go (ns/op) | cgo (ns/op) |
|---|---|---|
| `LangausPdf` (first good row of `langaus`) | 443221 | 428435 |
| `SmearScratchLen` (first good row of `smear`) | 30.77 | 624.7 |

Which package to choose: use the pure Go package by default. It needs no C compiler and it builds for every target. Its results are within the tolerance of the fixtures. Use the cgo package when you need the Rust results. A call costs about 600 ns more than a pure Go call, so a short function is slower and a long function takes the same time.

## Release notes

Parts 1 to 6 of the Go port are done: all 29 functions, the fixture replays, this page, and the optional cgo package.

## Help

Read the doc comment of the function in `go/`. It names the Rust function and the errors.

## Technical notes

**Tests.** `go test` replays the fixture files of `tests/fixtures/`. `tools/gate.sh` runs these Go steps: `gofumpt -l`, `goimports -l`, `go vet`, `staticcheck`, `golangci-lint run` with `go/.golangci.yml`, `go test -race`, and cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x. `TestDocsGoHoldsTheExample` keeps the code and output above equal to `go/example_test.go`.

---

https://justanyone.com

<!-- user-page -->
