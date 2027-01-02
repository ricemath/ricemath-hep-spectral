# HEPSPECTRAL for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

This add-in gives the functions of the Rust library to Excel as custom functions. All functions use the namespace `HEPSPECTRAL`. They use double precision only. The functions that need a callback have no Excel form.

## Install

Install the package with `npm install hepspectral-excel`.

If the registry does not have this version, build it from the source:

Do these steps by hand on your computer.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve the folder `target/excel/dist` over HTTPS on `localhost:3000`. The URLs in `excel/manifest.xml` are placeholders: change them to your host.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose the manifest.
4. The online check `office-addin-manifest validate` is a check that you can run.

## Quick start

Put 1.5, 0.4 and 0.2 in cells A1 to C1. Then write:

```text
=HEPSPECTRAL.LANGAUS_PDF(1.2, A1:C1)
```

The cell shows 0.389312643237. A width of 0 in B1 gives `#NUM!`. The example at the end of this page shows more.

## Functions

Each function has an Excel name, its arguments and the Rust function that does the work. The names that end in `_U` also give the standard uncertainty. A range argument is a block of cells.

| Excel name | Arguments | Rust function |
| --- | --- | --- |
| `HEPSPECTRAL.LANGAUS_PDF` | x, parameters | `langaus_pdf` |
| `HEPSPECTRAL.LANGAUS_CDF` | x, parameters | `langaus_cdf` |
| `HEPSPECTRAL.LANGAUS_PDF_U` | x, parameters, std_dev | `langaus_pdf` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.LANGAUS_CDF_U` | x, parameters, std_dev | `langaus_cdf` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.LANGAUS_MODE` | parameters | `langaus_mode` |
| `HEPSPECTRAL.LANGAUS_MODE_U` | parameters, std_dev | `langaus_mode_u` with a standard uncertainty |
| `HEPSPECTRAL.FOX_WOLFRAM` | momenta | `fox_wolfram` |
| `HEPSPECTRAL.FOX_WOLFRAM_U` | momenta, std_dev | `fox_wolfram` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.THRUST` | momenta | `thrust` |
| `HEPSPECTRAL.THRUST_U` | momenta, std_dev | `thrust` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.SPHERICITY` | momenta | `sphericity` |
| `HEPSPECTRAL.SPHERICITY_U` | momenta, std_dev | `sphericity` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.LINEAR_TENSOR` | momenta | `linear_tensor` |
| `HEPSPECTRAL.LINEAR_TENSOR_U` | momenta, std_dev | `linear_tensor` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.EVENT_ISOTROPY_WORK_LEN` | particles | none (size helper of the wasm wrapper) |
| `HEPSPECTRAL.EVENT_ISOTROPY` | momenta, ring_points | `event_isotropy` |
| `HEPSPECTRAL.COMPOUND_POISSON_SCRATCH_LEN` | n, single_len | none (size helper of the wasm wrapper) |
| `HEPSPECTRAL.COMPOUND_POISSON` | mean, single, n | `compound_poisson` |
| `HEPSPECTRAL.COMPOUND_POISSON_PANJER` | mean, single, n | `compound_poisson_panjer` |
| `HEPSPECTRAL.COMPOUND_POISSON_U` | mean, single, n, std_mean, std_single | `compound_poisson` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.OPTIMAL_FILTER` | pulse, slope, covariance | `optimal_filter` |
| `HEPSPECTRAL.APPLY_FILTER` | samples, amplitude_weights, time_weights | `apply_filter` |
| `HEPSPECTRAL.APPLY_FILTER_U` | samples, amplitude_weights, time_weights, std_dev | `apply_filter` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.JET_IMAGE_FILTER` | image, kernel | `jet_image_filter` |
| `HEPSPECTRAL.JET_IMAGE_FILTER_U` | image, std_dev, kernel | `jet_image_filter` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.SMEAR_SCRATCH_LEN` | n, step, resolution | none (size helper of the wasm wrapper) |
| `HEPSPECTRAL.SMEAR_KERNEL_SCRATCH_LEN` | n, kernel_len | none (size helper of the wasm wrapper) |
| `HEPSPECTRAL.SMEAR` | density, step, resolution | `smear` |
| `HEPSPECTRAL.SMEAR_KERNEL` | density, kernel | `smear_kernel` |
| `HEPSPECTRAL.SMEAR_U` | density, std_dev, step, resolution | `smear` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.SMEAR_KERNEL_U` | density, std_dev, kernel | `smear_kernel` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.BEAM_TUNE` | turns | `beam_tune` |
| `HEPSPECTRAL.BEAM_TUNE_U` | turns, std_dev | `beam_tune` with a standard uncertainty (`std_dev`) |
| `HEPSPECTRAL.WIENER_DECONVOLVE` | data, response, noise_power, signal_power | `wiener_deconvolve` |
| `HEPSPECTRAL.WIENER_DECONVOLVE_U` | data, response, noise_power, signal_power, std_dev | `wiener_deconvolve` with a standard uncertainty (`std_dev`) |

### `HEPSPECTRAL.LANGAUS_PDF`

**In plain words:** Landau density convolved with a Gauss resolution.

**Call:** `=HEPSPECTRAL.LANGAUS_PDF(x, parameters)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `x` | number | Value of the energy loss, finite, in the unit of location. |
| `parameters` | range | One row: location (finite), width (finite, above 0), sigma (finite, 0 or more), in the unit of x. |

**Result:** One number. The rule is in the doc comment of the Rust function: `langaus_pdf`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.LANGAUS_CDF`

**In plain words:** Cumulative distribution of the Landau density convolved with a Gauss resolution.

**Call:** `=HEPSPECTRAL.LANGAUS_CDF(x, parameters)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `x` | number | Value of the energy loss, finite, in the unit of location. |
| `parameters` | range | One row: location (finite), width (finite, above 0), sigma (finite, 0 or more), in the unit of x. |

**Result:** One number. The rule is in the doc comment of the Rust function: `langaus_cdf`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.LANGAUS_PDF_U`

**In plain words:** Langaus density with its standard uncertainty.

**Call:** `=HEPSPECTRAL.LANGAUS_PDF_U(x, parameters, std_dev)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `x` | number | Value of the energy loss, finite, in the unit of location. |
| `parameters` | range | One row: location, width, sigma, in the unit of x. |
| `std_dev` | range | One row: standard uncertainty of location, width, sigma, in the unit of x. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `langaus_pdf` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.LANGAUS_CDF_U`

**In plain words:** Langaus cumulative distribution with its standard uncertainty.

**Call:** `=HEPSPECTRAL.LANGAUS_CDF_U(x, parameters, std_dev)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `x` | number | Value of the energy loss, finite, in the unit of location. |
| `parameters` | range | One row: location, width, sigma, in the unit of x. |
| `std_dev` | range | One row: standard uncertainty of location, width, sigma, in the unit of x. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `langaus_cdf` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.LANGAUS_MODE`

**In plain words:** Mode of the Landau density convolved with a Gauss resolution.

**Call:** `=HEPSPECTRAL.LANGAUS_MODE(parameters)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `parameters` | range | One row: location (finite), width (finite, above 0), sigma (finite, 0 or more), in the unit of x. |

**Result:** One number. The rule is in the doc comment of the Rust function: `langaus_mode`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.LANGAUS_MODE_U`

**In plain words:** Mode of the Landau density convolved with a Gauss resolution, with its standard uncertainty.

**Call:** `=HEPSPECTRAL.LANGAUS_MODE_U(parameters, std_dev)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `parameters` | range | One row: location (finite), width (finite, above 0), sigma (finite, 0 or more), in the unit of the mode. |
| `std_dev` | range | One row: standard uncertainty of location, width, sigma. Each value is finite, 0 or more, in the unit of the mode. |

**Result:** One row with the mode and its standard uncertainty. The value has the same bits as `langaus_mode`. Independent parameter errors use first-order propagation. The rule is in the doc comment of `langaus_mode_u`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.FOX_WOLFRAM`

**In plain words:** Fox-Wolfram moments H0 to H6 of an event.

**Call:** `=HEPSPECTRAL.FOX_WOLFRAM(momenta)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `momenta` | range | Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `fox_wolfram`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.FOX_WOLFRAM_U`

**In plain words:** Fox-Wolfram moments with their standard uncertainty.

**Call:** `=HEPSPECTRAL.FOX_WOLFRAM_U(momenta, std_dev)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `momenta` | range | Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum. |
| `std_dev` | range | Standard uncertainty of each momentum component, same shape as momenta, in the unit of momentum. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `fox_wolfram` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.THRUST`

**In plain words:** Thrust of an event, with its major and minor and their axes.

**Call:** `=HEPSPECTRAL.THRUST(momenta)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `momenta` | range | Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `thrust`.

**Errors:** `#NUM!` when an input breaks a limit (for the event shapes: more than 24 particles for the thrust, all momenta 0, or ring_points outside 1 to 65536). `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.THRUST_U`

**In plain words:** Thrust of an event with its standard uncertainty.

**Call:** `=HEPSPECTRAL.THRUST_U(momenta, std_dev)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `momenta` | range | Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum. |
| `std_dev` | range | Standard uncertainty of each momentum component, same shape as momenta, in the unit of momentum. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `thrust` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit (for the event shapes: more than 24 particles for the thrust, all momenta 0, or ring_points outside 1 to 65536). `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.SPHERICITY`

**In plain words:** Sphericity and aplanarity of an event, with the eigenvalues of its momentum tensor.

**Call:** `=HEPSPECTRAL.SPHERICITY(momenta)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `momenta` | range | Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `sphericity`.

**Errors:** `#NUM!` when an input breaks a limit (for the event shapes: more than 24 particles for the thrust, all momenta 0, or ring_points outside 1 to 65536). `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.SPHERICITY_U`

**In plain words:** Sphericity and aplanarity with their standard uncertainties.

**Call:** `=HEPSPECTRAL.SPHERICITY_U(momenta, std_dev)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `momenta` | range | Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum. |
| `std_dev` | range | Standard uncertainty of each momentum component, same shape as momenta, in the unit of momentum. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `sphericity` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit (for the event shapes: more than 24 particles for the thrust, all momenta 0, or ring_points outside 1 to 65536). `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.LINEAR_TENSOR`

**In plain words:** Shapes C and D of an event, from the linear momentum tensor.

**Call:** `=HEPSPECTRAL.LINEAR_TENSOR(momenta)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `momenta` | range | Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `linear_tensor`.

**Errors:** `#NUM!` when an input breaks a limit (for the event shapes: more than 24 particles for the thrust, all momenta 0, or ring_points outside 1 to 65536). `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.LINEAR_TENSOR_U`

**In plain words:** Shapes C and D with their standard uncertainties.

**Call:** `=HEPSPECTRAL.LINEAR_TENSOR_U(momenta, std_dev)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `momenta` | range | Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum. |
| `std_dev` | range | Standard uncertainty of each momentum component, same shape as momenta, in the unit of momentum. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `linear_tensor` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit (for the event shapes: more than 24 particles for the thrust, all momenta 0, or ring_points outside 1 to 65536). `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.EVENT_ISOTROPY_WORK_LEN`

**In plain words:** Length of the work space of the event isotropy.

**Call:** `=HEPSPECTRAL.EVENT_ISOTROPY_WORK_LEN(particles)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `particles` | number | Number of particles, a whole number from 0. |

**Result:** One number. The rule is in the doc comment of the Rust function: `event_isotropy`.

**Errors:** `#NUM!` when an input breaks a limit (for the event shapes: more than 24 particles for the thrust, all momenta 0, or ring_points outside 1 to 65536). `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.EVENT_ISOTROPY`

**In plain words:** Distance of the transverse momenta of an event from an even spread around the beam, on the circle.

**Call:** `=HEPSPECTRAL.EVENT_ISOTROPY(momenta, ring_points)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `momenta` | range | Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum. |
| `ring_points` | number | Number of equal weights on the ring, a whole number from 1 to 65536. |

**Result:** One number. The rule is in the doc comment of the Rust function: `event_isotropy`.

**Errors:** `#NUM!` when an input breaks a limit (for the event shapes: more than 24 particles for the thrust, all momenta 0, or ring_points outside 1 to 65536). `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.COMPOUND_POISSON_SCRATCH_LEN`

**In plain words:** Length of the work space of the compound Poisson.

**Call:** `=HEPSPECTRAL.COMPOUND_POISSON_SCRATCH_LEN(n, single_len)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `n` | number | Number of output probabilities, a whole number from 0. |
| `single_len` | number | Number of probabilities of one pulse, a whole number from 0. |

**Result:** One number. The rule is in the doc comment of the Rust function: none (size helper of the wasm wrapper).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.COMPOUND_POISSON`

**In plain words:** Compound Poisson distribution of the pileup energy by FFT.

**Call:** `=HEPSPECTRAL.COMPOUND_POISSON(mean, single, n)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `mean` | number | Mean number of pulses, finite, 0 or more. |
| `single` | range | Probabilities of one pulse, a range, each from 0 to 1. |
| `n` | number | Number of output probabilities, a whole number from 0. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `compound_poisson`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.COMPOUND_POISSON_PANJER`

**In plain words:** Compound Poisson distribution of the pileup energy by the Panjer recursion.

**Call:** `=HEPSPECTRAL.COMPOUND_POISSON_PANJER(mean, single, n)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `mean` | number | Mean number of pulses, finite, 0 or more. |
| `single` | range | Probabilities of one pulse, a range, each from 0 to 1. |
| `n` | number | Number of output probabilities, a whole number from 0. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `compound_poisson_panjer`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.COMPOUND_POISSON_U`

**In plain words:** Compound Poisson distribution with its standard uncertainty.

**Call:** `=HEPSPECTRAL.COMPOUND_POISSON_U(mean, single, n, std_mean, std_single)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `mean` | number | Mean number of pulses, finite, 0 or more. |
| `single` | range | Probabilities of one pulse, a range, each from 0 to 1. |
| `n` | number | Number of output probabilities, a whole number from 0. |
| `std_mean` | number | Standard uncertainty of mean, 0 or more. |
| `std_single` | range | Standard uncertainty of single: one cell, or one cell for each probability. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `compound_poisson` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.OPTIMAL_FILTER`

**In plain words:** Optimal filter weights of a pulse for amplitude and time.

**Call:** `=HEPSPECTRAL.OPTIMAL_FILTER(pulse, slope, covariance)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `pulse` | range | Pulse shape, one value for each sample, a range. |
| `slope` | range | Time derivative of the pulse, same length as pulse, in the unit of pulse per sample. |
| `covariance` | range | Noise covariance, n by n, positive definite, in the unit of pulse squared. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `optimal_filter`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.APPLY_FILTER`

**In plain words:** Amplitude and time of samples with the filter weights.

**Call:** `=HEPSPECTRAL.APPLY_FILTER(samples, amplitude_weights, time_weights)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `samples` | range | Samples of the pulse, a range. |
| `amplitude_weights` | range | Amplitude weights, same length as samples. |
| `time_weights` | range | Time weights, same length as samples. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `apply_filter`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.APPLY_FILTER_U`

**In plain words:** Amplitude and time of samples with their standard uncertainty.

**Call:** `=HEPSPECTRAL.APPLY_FILTER_U(samples, amplitude_weights, time_weights, std_dev)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `samples` | range | Samples of the pulse, a range. |
| `amplitude_weights` | range | Amplitude weights, same length as samples. |
| `time_weights` | range | Time weights, same length as samples. |
| `std_dev` | range | Standard uncertainty of the samples: one cell, or one cell for each sample. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `apply_filter` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.JET_IMAGE_FILTER`

**In plain words:** Convolution of a jet image with a kernel.

**Call:** `=HEPSPECTRAL.JET_IMAGE_FILTER(image, kernel)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `image` | range | Image, rows by columns, finite values. |
| `kernel` | range | Kernel, rows by columns, finite values. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `jet_image_filter`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.JET_IMAGE_FILTER_U`

**In plain words:** Convolution of a jet image with a kernel, with standard uncertainty.

**Call:** `=HEPSPECTRAL.JET_IMAGE_FILTER_U(image, std_dev, kernel)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `image` | range | Image, rows by columns, finite values. |
| `std_dev` | range | Standard uncertainty of the pixels: one cell, or the shape of image. |
| `kernel` | range | Kernel, rows by columns, finite values. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `jet_image_filter` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.SMEAR_SCRATCH_LEN`

**In plain words:** Length of the work space of the Gauss smearing.

**Call:** `=HEPSPECTRAL.SMEAR_SCRATCH_LEN(n, step, resolution)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `n` | number | Number of samples, a whole number from 0. |
| `step` | number | Distance between samples, finite, above 0, in the unit of x. |
| `resolution` | number | Width sigma of the Gauss, finite, 0 or more, in the unit of x. |

**Result:** One number. The rule is in the doc comment of the Rust function: none (size helper of the wasm wrapper).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.SMEAR_KERNEL_SCRATCH_LEN`

**In plain words:** Length of the work space of the smearing with a kernel.

**Call:** `=HEPSPECTRAL.SMEAR_KERNEL_SCRATCH_LEN(n, kernel_len)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `n` | number | Number of samples, a whole number from 0. |
| `kernel_len` | number | Number of kernel values, a whole number from 0. |

**Result:** One number. The rule is in the doc comment of the Rust function: none (size helper of the wasm wrapper).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.SMEAR`

**In plain words:** Smear a density with a Gauss resolution.

**Call:** `=HEPSPECTRAL.SMEAR(density, step, resolution)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `density` | range | Density, one value for each sample, a range. |
| `step` | number | Distance between samples, finite, above 0, in the unit of x. |
| `resolution` | number | Width sigma of the Gauss, finite, 0 or more, in the unit of x. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `smear`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.SMEAR_KERNEL`

**In plain words:** Smear a density with a kernel.

**Call:** `=HEPSPECTRAL.SMEAR_KERNEL(density, kernel)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `density` | range | Density, one value for each sample, a range. |
| `kernel` | range | Kernel values, a range. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `smear_kernel`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.SMEAR_U`

**In plain words:** Smear a density with a Gauss resolution, with standard uncertainty.

**Call:** `=HEPSPECTRAL.SMEAR_U(density, std_dev, step, resolution)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `density` | range | Density, one value for each sample, a range. |
| `std_dev` | range | Standard uncertainty of the density: one cell, or one cell for each sample. |
| `step` | number | Distance between samples, finite, above 0, in the unit of x. |
| `resolution` | number | Width sigma of the Gauss, finite, 0 or more, in the unit of x. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `smear` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.SMEAR_KERNEL_U`

**In plain words:** Smear a density with a kernel, with standard uncertainty.

**Call:** `=HEPSPECTRAL.SMEAR_KERNEL_U(density, std_dev, kernel)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `density` | range | Density, one value for each sample, a range. |
| `std_dev` | range | Standard uncertainty of the density: one cell, or one cell for each sample. |
| `kernel` | range | Kernel values, a range. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `smear_kernel` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.BEAM_TUNE`

**In plain words:** Tune of a beam from the turn-by-turn signal.

**Call:** `=HEPSPECTRAL.BEAM_TUNE(turns)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `turns` | range | Position at each turn, a range, finite. |

**Result:** One number. The rule is in the doc comment of the Rust function: `beam_tune`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.BEAM_TUNE_U`

**In plain words:** Tune of a beam with its standard uncertainty.

**Call:** `=HEPSPECTRAL.BEAM_TUNE_U(turns, std_dev)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `turns` | range | Position at each turn, a range, finite. |
| `std_dev` | range | Standard uncertainty of the positions: one cell, or one cell for each turn. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `beam_tune` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.WIENER_DECONVOLVE`

**In plain words:** Wiener deconvolution of a signal.

**Call:** `=HEPSPECTRAL.WIENER_DECONVOLVE(data, response, noise_power, signal_power)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `data` | range | Measured samples, a range. |
| `response` | range | Response of the system, same length as data. |
| `noise_power` | range | Noise power, same length as data, 0 or more. |
| `signal_power` | range | Signal power, same length as data, 0 or more. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `wiener_deconvolve`.

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

### `HEPSPECTRAL.WIENER_DECONVOLVE_U`

**In plain words:** Wiener deconvolution with standard uncertainty.

**Call:** `=HEPSPECTRAL.WIENER_DECONVOLVE_U(data, response, noise_power, signal_power, std_dev)`

**Inputs:**

| Name | Type | Unit and limits |
| --- | --- | --- |
| `data` | range | Measured samples, a range. |
| `response` | range | Response of the system, same length as data. |
| `noise_power` | range | Noise power, same length as data, 0 or more. |
| `signal_power` | range | Signal power, same length as data, 0 or more. |
| `std_dev` | range | Standard uncertainty of data: one cell, or one cell for each sample. |

**Result:** A range of cells (the result spills). The rule is in the doc comment of the Rust function: `wiener_deconvolve` with a standard uncertainty (`std_dev`).

**Errors:** `#NUM!` when an input breaks a limit. `#VALUE!` when a range has the wrong shape. The hover text names the argument.

## Errors

| Excel error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | The library refuses an input (kind `input`): out of range, not finite. | Change the input. |
| `#VALUE!` | A range has the wrong shape, or another library error occurs. | Use the shape that the function names. |
| `#N/A` | The add-in is not ready. | Wait for the add-in to load. |

The hover text of the cell has the argument name and the reason, for example `width: must be finite and positive`.

## Number types

All numbers are double precision. Text stays text. A whole number above 2^53 is not exact in Excel.

## Accuracy

Each function equals the wrapper function bit for bit. The wrapper agrees with the fixtures of the Rust tests at the limits of those tests.

## How it works

- One shared runtime page (`excel/src/functions.html`) loads the wasm module and associates each function.
- `excel/generated/functions.json` comes from the JSDoc of `excel/src/functions.ts`. The command `node excel/tools/addin.mjs functions-json --check` compares them.
- Each function calls the wrapper in `wasm/js`. The wrapper calls the Rust code compiled to WebAssembly.

## Release notes

Version 0.1.0: first form of the add-in.

## Help

Open an issue in the repository. Site: https://justanyone.com

## Example

Run the example with the wasm file: `node --experimental-strip-types excel/examples/example.ts <wasm file>`.

<!-- expected output of excel/examples/example.ts -->
```text
=HEPSPECTRAL.LANGAUS_PDF(1.2, A1:C1)         0.389312643237
=HEPSPECTRAL.LANGAUS_CDF(3, A1:C1)           0.711020938671
=HEPSPECTRAL.LANGAUS_MODE(A1:C1)             1.45888454449
=INDEX(HEPSPECTRAL.FOX_WOLFRAM(A3:C4), 3)    1.00000000000
=INDEX(HEPSPECTRAL.THRUST(A3:C4), 1)         1.00000000000
=HEPSPECTRAL.EVENT_ISOTROPY(A3:C4, 4)        0.785398163397
=HEPSPECTRAL.LANGAUS_PDF(1.2, A6:C6)         #NUM! width: must be finite and positive
=HEPSPECTRAL.LANGAUS_PDF(1.2, A1:B1)         #VALUE! parameters: a range of one row and three columns is needed
```

Source:

```ts
// Example: the table that an Excel user sees for some HEPSPECTRAL formulas.
// Run: node --experimental-strip-types excel/examples/example.ts <path of the wasm file>
import { readFileSync } from "node:fs";
import * as wrapper from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

/** Print a number with 12 significant digits. */
const digits = (x: number): string => x.toPrecision(12);

/** Show a result as an Excel cell: the value, or the error code and its message. */
function cell(run: () => number): string {
  try {
    return digits(run());
  } catch (e) {
    return e instanceof Error ? e.message : String(e);
  }
}

const path = process.argv[2];
if (path === undefined) throw new Error("usage: example.ts <path of the wasm file>");
await wrapper.init(readFileSync(path));
setEngine(wrapper);

const fit = [[1.5, 0.4, 0.2]];
const event = [
  [10, 0, 0],
  [-10, 0, 0],
];
const rows: [string, () => number][] = [
  ["=HEPSPECTRAL.LANGAUS_PDF(1.2, A1:C1)", () => fn.langausPdf(1.2, fit)],
  ["=HEPSPECTRAL.LANGAUS_CDF(3, A1:C1)", () => fn.langausCdf(3, fit)],
  ["=HEPSPECTRAL.LANGAUS_MODE(A1:C1)", () => fn.langausMode(fit)],
  ["=INDEX(HEPSPECTRAL.FOX_WOLFRAM(A3:C4), 3)", () => fn.foxWolfram(event)[2]?.[0] ?? Number.NaN],
  ["=INDEX(HEPSPECTRAL.THRUST(A3:C4), 1)", () => fn.thrust(event)[0]?.[0] ?? Number.NaN],
  ["=HEPSPECTRAL.EVENT_ISOTROPY(A3:C4, 4)", () => fn.eventIsotropy(event, 4)],
  ["=HEPSPECTRAL.LANGAUS_PDF(1.2, A6:C6)", () => fn.langausPdf(1.2, [[1.5, 0, 0.2]])],
  ["=HEPSPECTRAL.LANGAUS_PDF(1.2, A1:B1)", () => fn.langausPdf(1.2, [[1.5, 0.4]])],
];
for (const [formula, run] of rows) console.log(`${formula.padEnd(44)} ${cell(run)}`);
```

## Technical notes

The tests replay the rows of `tests/fixtures/values.tsv` through the custom functions. A custom function equals the wrapper function bit for bit.

### Lint and tests

The gate runs these Excel steps: the check of `functions.json`, `tsc`, `eslint`, `prettier`, the check of the manifest, the Node tests of `excel/tests/*.test.ts` and the build. No step needs Excel or the network.

Install the host tools once:

```text
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception has this form, with a reason:

```ts
// eslint-disable-next-line <rule> -- <reason>
```

### Example check

The test `excel/tests/docs.test.ts` keeps the example output equal to the real output.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
