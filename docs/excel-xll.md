# Excel XLL: HEPSPECTRAL user-defined functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#vb)

The XLL is a Windows add-in for Excel. It adds functions named `HEPSPECTRAL.<ID>` to the cells of a sheet. The functions compute Landau-Gauss energy loss densities, Fox-Wolfram moments, pile-up laws, pulse filters, jet image filters, smearing, beam tune and Wiener deconvolution. They call the same C library as the other language bindings.

The XLL works with 64-bit Excel for Windows only. It is not signed and it is not published. Build it from this repository.

Use the Office.js add-in ([docs/excel.md](excel.md)) on the web, on Mac, or on Windows when you need no native file. Use the XLL on Windows desktop when you want no web server and a faster result on large sheets. Both add-ins use the same names `HEPSPECTRAL.<ID>`, so load only one of them.

## Install

Do these steps by hand on your computer.

1. Build the XLL (see Build). The file is `target/xll/ricemath_hepspectral.xll`.
2. Copy the file to a trusted folder.
3. The XLL is never code-signed. Excel or Windows SmartScreen can warn about an unsigned add-in. To clear the warning: right-click the downloaded file, choose Properties, tick Unblock, and choose OK.
4. In Excel, choose File > Options > Add-ins. In Manage, choose Excel Add-ins and choose Go. Choose Browse, select the XLL, and choose OK.
5. Type `=HEPSPECTRAL.LANGAUS_MODE({0,1,0.5})` in a cell.

The build has no signing step and no certificate placeholder.

## Quick start

Success (see Example below for the printed values):

```text
=HEPSPECTRAL.LANGAUS_PDF(0.5, {0,1,0.5})
```

Error: a width of 0 is not valid, so the cell shows `#NUM!`:

```text
=HEPSPECTRAL.LANGAUS_PDF(0.5, {0,0,0.5})
```

## Functions

| Excel name | Arguments | C function |
|---|---|---|
| `LANGAUS_PDF` | x, parameters | `rm_hepspectral_langaus_pdf` |
| `LANGAUS_CDF` | x, parameters | `rm_hepspectral_langaus_cdf` |
| `LANGAUS_PDF_U` | x, parameters, std_dev | `rm_hepspectral_langaus_pdf_u` |
| `LANGAUS_CDF_U` | x, parameters, std_dev | `rm_hepspectral_langaus_cdf_u` |
| `LANGAUS_MODE` | parameters | `rm_hepspectral_langaus_mode` |
| `FOX_WOLFRAM` | momenta, out | `rm_hepspectral_fox_wolfram` |
| `COMPOUND_POISSON_SCRATCH_LEN` | n, single_len | `rm_hepspectral_compound_poisson_scratch_len` |
| `COMPOUND_POISSON` | mean, single, out, scratch | `rm_hepspectral_compound_poisson` |
| `COMPOUND_POISSON_PANJER` | mean, single, out | `rm_hepspectral_compound_poisson_panjer` |
| `COMPOUND_POISSON_U` | mean, single, std_mean, std_single, out, out_std_dev, scratch | `rm_hepspectral_compound_poisson_u` |
| `OPTIMAL_FILTER` | pulse, slope, covariance, amplitude_weights, time_weights, work | `rm_hepspectral_optimal_filter` |
| `APPLY_FILTER` | samples, amplitude_weights, time_weights | `rm_hepspectral_apply_filter` |
| `APPLY_FILTER_U` | samples, amplitude_weights, time_weights, std_dev | `rm_hepspectral_apply_filter_u` |
| `JET_IMAGE_FILTER` | image, shape, kernel, kernel_shape, out, scratch | `rm_hepspectral_jet_image_filter` |
| `JET_IMAGE_FILTER_U` | image, std_dev, shape, kernel, kernel_shape, out, out_std_dev, scratch | `rm_hepspectral_jet_image_filter_u` |
| `FOX_WOLFRAM_U` | momenta, std_dev, out, out_std_dev | `rm_hepspectral_fox_wolfram_u` |
| `THRUST` | momenta | `rm_hepspectral_thrust` |
| `THRUST_U` | momenta, std_dev | `rm_hepspectral_thrust_u` |
| `SPHERICITY` | momenta | `rm_hepspectral_sphericity` |
| `SPHERICITY_U` | momenta, std_dev | `rm_hepspectral_sphericity_u` |
| `LINEAR_TENSOR` | momenta | `rm_hepspectral_linear_tensor` |
| `LINEAR_TENSOR_U` | momenta, std_dev | `rm_hepspectral_linear_tensor_u` |
| `EVENT_ISOTROPY_WORK_LEN` | particles | `rm_hepspectral_event_isotropy_work_len` |
| `EVENT_ISOTROPY` | momenta, ring_points | `rm_hepspectral_event_isotropy` |
| `SMEAR_SCRATCH_LEN` | n, step, resolution | `rm_hepspectral_smear_scratch_len` |
| `SMEAR_KERNEL_SCRATCH_LEN` | n, kernel_len | `rm_hepspectral_smear_kernel_scratch_len` |
| `SMEAR` | density, step, resolution, out, scratch | `rm_hepspectral_smear` |
| `SMEAR_KERNEL` | density, kernel, out, scratch | `rm_hepspectral_smear_kernel` |
| `SMEAR_U` | density, std_dev, step, resolution, out, out_std_dev, scratch | `rm_hepspectral_smear_u` |
| `SMEAR_KERNEL_U` | density, std_dev, kernel, out, out_std_dev, scratch | `rm_hepspectral_smear_kernel_u` |
| `BEAM_TUNE` | turns, work | `rm_hepspectral_beam_tune` |
| `BEAM_TUNE_U` | turns, std_dev, work | `rm_hepspectral_beam_tune_u` |
| `WIENER_DECONVOLVE` | data, response, noise_power, signal_power, out, scratch | `rm_hepspectral_wiener_deconvolve` |
| `WIENER_DECONVOLVE_U` | data, response, noise_power, signal_power, std_dev, out, out_std_dev, scratch | `rm_hepspectral_wiener_deconvolve_u` |

A function whose name ends in `_U` also returns standard uncertainties. A length argument (`out`, `scratch`, `work`) is a whole number of values. A function with output values returns one row: the first buffer, then the next buffers.

### `LANGAUS_PDF`

**In plain words:** Landau density convolved with a Gauss resolution, in 1 per unit of x.

**Call:** `=HEPSPECTRAL.LANGAUS_PDF(x, parameters)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Number | in the unit of location | Energy loss, finite, in the unit of location. | finite number |
| `parameters` | Range or array | in the unit of x | One row: location, width (above 0), sigma (0 or more), in the unit of x. | finite numbers, valid size |

**Result:** Landau density convolved with a Gauss resolution, in 1 per unit of x.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.LANGAUS_PDF(x, parameters)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_langaus_pdf` and returns its result bit for bit. See [the C API](c-api.md).

### `LANGAUS_CDF`

**In plain words:** Cumulative distribution of the Landau density convolved with a Gauss resolution, between 0 and 1.

**Call:** `=HEPSPECTRAL.LANGAUS_CDF(x, parameters)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Number | in the unit of location | Energy loss, finite, in the unit of location. | finite number |
| `parameters` | Range or array | in the unit of x | One row: location, width (above 0), sigma (0 or more), in the unit of x. | finite numbers, valid size |

**Result:** Cumulative distribution of the Landau density convolved with a Gauss resolution, between 0 and 1.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.LANGAUS_CDF(x, parameters)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_langaus_cdf` and returns its result bit for bit. See [the C API](c-api.md).

### `LANGAUS_PDF_U`

**In plain words:** Langaus density with its standard uncertainty: one row, value and uncertainty, in 1 per unit of x.

**Call:** `=HEPSPECTRAL.LANGAUS_PDF_U(x, parameters, std_dev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Number | in the unit of location | Energy loss, finite, in the unit of location. | finite number |
| `parameters` | Range or array | in the unit of x | One row: location, width, sigma, in the unit of x. | finite numbers, valid size |
| `std_dev` | Range or array | in the unit of x | One row: standard uncertainty of location, width, sigma, in the unit of x. | finite numbers, valid size |

**Result:** Langaus density with its standard uncertainty: one row, value and uncertainty, in 1 per unit of x.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.LANGAUS_PDF_U(x, parameters, std_dev)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_langaus_pdf_u` and returns its result bit for bit. See [the C API](c-api.md).

### `LANGAUS_CDF_U`

**In plain words:** Langaus cumulative distribution with its standard uncertainty: one row, value and uncertainty, without unit.

**Call:** `=HEPSPECTRAL.LANGAUS_CDF_U(x, parameters, std_dev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Number | in the unit of location | Energy loss, finite, in the unit of location. | finite number |
| `parameters` | Range or array | in the unit of x | One row: location, width, sigma, in the unit of x. | finite numbers, valid size |
| `std_dev` | Range or array | in the unit of x | One row: standard uncertainty of location, width, sigma, in the unit of x. | finite numbers, valid size |

**Result:** Langaus cumulative distribution with its standard uncertainty: one row, value and uncertainty, without unit.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.LANGAUS_CDF_U(x, parameters, std_dev)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_langaus_cdf_u` and returns its result bit for bit. See [the C API](c-api.md).

### `LANGAUS_MODE`

**In plain words:** Position of the maximum of the Langaus density, in the unit of location.

**Call:** `=HEPSPECTRAL.LANGAUS_MODE(parameters)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** Position of the maximum of the Langaus density, in the unit of location.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.LANGAUS_MODE(parameters)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_langaus_mode` and returns its result bit for bit. See [the C API](c-api.md).

### `FOX_WOLFRAM`

**In plain words:** Fox-Wolfram moments of the momenta: one row of out numbers, without unit.

**Call:** `=HEPSPECTRAL.FOX_WOLFRAM(momenta, out)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `momenta` | Number | in one unit of momentum | Momenta, 3 numbers per particle (px, py, pz), in one unit of momentum. | finite number |

**Result:** Fox-Wolfram moments of the momenta: one row of out numbers, without unit.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.FOX_WOLFRAM(momenta, out)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_fox_wolfram` and returns its result bit for bit. See [the C API](c-api.md).

### `COMPOUND_POISSON_SCRATCH_LEN`

**In plain words:** Count of scratch numbers that COMPOUND_POISSON needs, an integer.

**Call:** `=HEPSPECTRAL.COMPOUND_POISSON_SCRATCH_LEN(n, single_len)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | Number | an integer | Count of output bins, an integer. | whole number |

**Result:** Count of scratch numbers that COMPOUND_POISSON needs, an integer.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.COMPOUND_POISSON_SCRATCH_LEN(n, single_len)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_compound_poisson_scratch_len` and returns its result bit for bit. See [the C API](c-api.md).

### `COMPOUND_POISSON`

**In plain words:** Compound Poisson law by the FFT: one row of out probabilities, without unit.

**Call:** `=HEPSPECTRAL.COMPOUND_POISSON(mean, single, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | Range or array | without unit | Mean count of events (0 or more), without unit. | finite numbers, valid size |
| `single` | Number | see meaning | Law of one event: probabilities per bin. | finite number |
| `out` | Number | an integer | Count of output bins, an integer. | whole number |

**Result:** Compound Poisson law by the FFT: one row of out probabilities, without unit.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.COMPOUND_POISSON(mean, single, out, scratch)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_compound_poisson` and returns its result bit for bit. See [the C API](c-api.md).

### `COMPOUND_POISSON_PANJER`

**In plain words:** Compound Poisson law by the Panjer recursion: one row of out probabilities.

**Call:** `=HEPSPECTRAL.COMPOUND_POISSON_PANJER(mean, single, out)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | Range or array | without unit | Mean count of events (0 or more), without unit. | finite numbers, valid size |
| `single` | Number | see meaning | Law of one event: probabilities per bin. | finite number |

**Result:** Compound Poisson law by the Panjer recursion: one row of out probabilities.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.COMPOUND_POISSON_PANJER(mean, single, out)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_compound_poisson_panjer` and returns its result bit for bit. See [the C API](c-api.md).

### `COMPOUND_POISSON_U`

**In plain words:** Compound Poisson law with uncertainties: one row, out values then out_std_dev uncertainties.

**Call:** `=HEPSPECTRAL.COMPOUND_POISSON_U(mean, single, std_mean, std_single, out, out_std_dev, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | Range or array | without unit | Mean count of events, without unit. | finite numbers, valid size |
| `single` | Number | see meaning | Law of one event: probabilities per bin. | finite number |
| `std_mean` | Range or array | without unit | Standard uncertainty of the mean, without unit. | finite numbers, valid size |
| `std_single` | Number | see meaning | Standard uncertainty of each bin of the single law. | finite number |
| `out` | Number | an integer | Count of output bins, an integer. | whole number |
| `out_std_dev` | Number | an integer | Count of uncertainty bins, an integer. | whole number |

**Result:** Compound Poisson law with uncertainties: one row, out values then out_std_dev uncertainties.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.COMPOUND_POISSON_U(mean, single, std_mean, std_single, out, out_std_dev, scratch)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_compound_poisson_u` and returns its result bit for bit. See [the C API](c-api.md).

### `OPTIMAL_FILTER`

**In plain words:** Optimal filter: one row of the amplitude weights, the time weights, then 2 variances.

**Call:** `=HEPSPECTRAL.OPTIMAL_FILTER(pulse, slope, covariance, amplitude_weights, time_weights, work)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pulse` | Range or array | in the unit of amplitude | Pulse shape, one number per sample, in the unit of amplitude. | finite numbers, valid size |
| `slope` | Range or array | see meaning | Slope of the pulse, one number per sample. | finite numbers, valid size |
| `covariance` | Number | see meaning | Noise covariance, n by n numbers, row by row. | finite number |
| `amplitude_weights` | Number | an integer | Count of amplitude weights, an integer. | whole number |
| `time_weights` | Number | an integer | Count of time weights, an integer. | whole number |

**Result:** Optimal filter: one row of the amplitude weights, the time weights, then 2 variances.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.OPTIMAL_FILTER(pulse, slope, covariance, amplitude_weights, time_weights, work)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_optimal_filter` and returns its result bit for bit. See [the C API](c-api.md).

### `APPLY_FILTER`

**In plain words:** Amplitude and time shift of the samples: one row of two numbers.

**Call:** `=HEPSPECTRAL.APPLY_FILTER(samples, amplitude_weights, time_weights)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | Range or array | in the unit of amplitude | Samples of the pulse, in the unit of amplitude. | finite numbers, valid size |
| `amplitude_weights` | Range or array | see meaning | Amplitude weights. | finite numbers, valid size |

**Result:** Amplitude and time shift of the samples: one row of two numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.APPLY_FILTER(samples, amplitude_weights, time_weights)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_apply_filter` and returns its result bit for bit. See [the C API](c-api.md).

### `APPLY_FILTER_U`

**In plain words:** Amplitude and time shift with uncertainties: one row of four numbers.

**Call:** `=HEPSPECTRAL.APPLY_FILTER_U(samples, amplitude_weights, time_weights, std_dev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | Range or array | in the unit of amplitude | Samples of the pulse, in the unit of amplitude. | finite numbers, valid size |
| `amplitude_weights` | Range or array | see meaning | Amplitude weights. | finite numbers, valid size |
| `time_weights` | Range or array | see meaning | Time weights. | finite numbers, valid size |

**Result:** Amplitude and time shift with uncertainties: one row of four numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.APPLY_FILTER_U(samples, amplitude_weights, time_weights, std_dev)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_apply_filter_u` and returns its result bit for bit. See [the C API](c-api.md).

### `JET_IMAGE_FILTER`

**In plain words:** Filter of a jet image by a kernel: one row of out numbers, row by row.

**Call:** `=HEPSPECTRAL.JET_IMAGE_FILTER(image, shape, kernel, kernel_shape, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `image` | Range or array | see meaning | Pixels of the image, row by row. | finite numbers, valid size |
| `shape` | Range or array | see meaning | One row: rows and columns of the image, integers. | whole number |
| `kernel` | Range or array | see meaning | Pixels of the kernel, row by row. | finite numbers, valid size |
| `kernel_shape` | Number | see meaning | One row: rows and columns of the kernel, integers. | whole number |
| `out` | Number | an integer | Count of output pixels, an integer. | whole number |

**Result:** Filter of a jet image by a kernel: one row of out numbers, row by row.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.JET_IMAGE_FILTER(image, shape, kernel, kernel_shape, out, scratch)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_jet_image_filter` and returns its result bit for bit. See [the C API](c-api.md).

### `JET_IMAGE_FILTER_U`

**In plain words:** Jet image filter with uncertainties: one row, out values then out_std_dev uncertainties.

**Call:** `=HEPSPECTRAL.JET_IMAGE_FILTER_U(image, std_dev, shape, kernel, kernel_shape, out, out_std_dev, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `image` | Range or array | see meaning | Pixels of the image, row by row. | finite numbers, valid size |
| `std_dev` | Range or array | see meaning | Standard uncertainty of each pixel. | finite numbers, valid size |
| `shape` | Range or array | see meaning | One row: rows and columns of the image, integers. | whole number |
| `kernel` | Range or array | see meaning | Pixels of the kernel, row by row. | finite numbers, valid size |
| `kernel_shape` | Number | see meaning | One row: rows and columns of the kernel, integers. | whole number |
| `out` | Number | an integer | Count of output pixels, an integer. | whole number |
| `out_std_dev` | Number | an integer | Count of output uncertainties, an integer. | whole number |

**Result:** Jet image filter with uncertainties: one row, out values then out_std_dev uncertainties.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.JET_IMAGE_FILTER_U(image, std_dev, shape, kernel, kernel_shape, out, out_std_dev, scratch)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_jet_image_filter_u` and returns its result bit for bit. See [the C API](c-api.md).

### `FOX_WOLFRAM_U`

**In plain words:** Fox-Wolfram moments with uncertainties: one row, out values then out_std_dev uncertainties.

**Call:** `=HEPSPECTRAL.FOX_WOLFRAM_U(momenta, std_dev, out, out_std_dev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `momenta` | Range or array | in one unit of momentum | Momenta, 3 numbers per particle, in one unit of momentum. | finite numbers, valid size |
| `std_dev` | Number | see meaning | Standard uncertainty of each momentum number. | finite number |
| `out` | Number | an integer | Count of moments, an integer. | whole number |

**Result:** Fox-Wolfram moments with uncertainties: one row, out values then out_std_dev uncertainties.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.FOX_WOLFRAM_U(momenta, std_dev, out, out_std_dev)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_fox_wolfram_u` and returns its result bit for bit. See [the C API](c-api.md).

### `SMEAR_SCRATCH_LEN`

**In plain words:** Count of scratch numbers that SMEAR needs, an integer.

**Call:** `=HEPSPECTRAL.SMEAR_SCRATCH_LEN(n, step, resolution)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | Number | an integer | Count of bins, an integer. | whole number |
| `step` | Number | in the unit of x | Bin width, above 0, in the unit of x. | finite number |

**Result:** Count of scratch numbers that SMEAR needs, an integer.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.SMEAR_SCRATCH_LEN(n, step, resolution)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_smear_scratch_len` and returns its result bit for bit. See [the C API](c-api.md).

### `SMEAR_KERNEL_SCRATCH_LEN`

**In plain words:** Count of scratch numbers that SMEAR_KERNEL needs, an integer.

**Call:** `=HEPSPECTRAL.SMEAR_KERNEL_SCRATCH_LEN(n, kernel_len)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | Number | an integer | Count of bins, an integer. | whole number |

**Result:** Count of scratch numbers that SMEAR_KERNEL needs, an integer.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.SMEAR_KERNEL_SCRATCH_LEN(n, kernel_len)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_smear_kernel_scratch_len` and returns its result bit for bit. See [the C API](c-api.md).

### `SMEAR`

**In plain words:** Density convolved with a Gauss resolution: one row of out numbers, in the unit of density.

**Call:** `=HEPSPECTRAL.SMEAR(density, step, resolution, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | Number | see meaning | Density per bin. | finite number |
| `step` | Number | in the unit of x | Bin width, above 0, in the unit of x. | finite number |
| `resolution` | Number | in the unit of x | Gauss width, 0 or more, in the unit of x. | finite number |
| `out` | Number | an integer | Count of output bins, an integer. | whole number |

**Result:** Density convolved with a Gauss resolution: one row of out numbers, in the unit of density.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.SMEAR(density, step, resolution, out, scratch)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_smear` and returns its result bit for bit. See [the C API](c-api.md).

### `SMEAR_KERNEL`

**In plain words:** Density convolved with a kernel: one row of out numbers, in the unit of density.

**Call:** `=HEPSPECTRAL.SMEAR_KERNEL(density, kernel, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | Range or array | see meaning | Density per bin. | finite numbers, valid size |
| `kernel` | Number | see meaning | Kernel numbers. | finite number |
| `out` | Number | an integer | Count of output bins, an integer. | whole number |

**Result:** Density convolved with a kernel: one row of out numbers, in the unit of density.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.SMEAR_KERNEL(density, kernel, out, scratch)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_smear_kernel` and returns its result bit for bit. See [the C API](c-api.md).

### `SMEAR_U`

**In plain words:** Smeared density with uncertainties: one row, out values then out_std_dev uncertainties.

**Call:** `=HEPSPECTRAL.SMEAR_U(density, std_dev, step, resolution, out, out_std_dev, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | Range or array | see meaning | Density per bin. | finite numbers, valid size |
| `std_dev` | Number | see meaning | Standard uncertainty per bin. | finite number |
| `step` | Number | in the unit of x | Bin width, above 0, in the unit of x. | finite number |
| `resolution` | Number | in the unit of x | Gauss width, 0 or more, in the unit of x. | finite number |
| `out` | Number | an integer | Count of output bins, an integer. | whole number |
| `out_std_dev` | Number | an integer | Count of output uncertainties, an integer. | whole number |

**Result:** Smeared density with uncertainties: one row, out values then out_std_dev uncertainties.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.SMEAR_U(density, std_dev, step, resolution, out, out_std_dev, scratch)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_smear_u` and returns its result bit for bit. See [the C API](c-api.md).

### `SMEAR_KERNEL_U`

**In plain words:** Kernel-smeared density with uncertainties: one row, out values then out_std_dev uncertainties.

**Call:** `=HEPSPECTRAL.SMEAR_KERNEL_U(density, std_dev, kernel, out, out_std_dev, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `density` | Range or array | see meaning | Density per bin. | finite numbers, valid size |
| `std_dev` | Range or array | see meaning | Standard uncertainty per bin. | finite numbers, valid size |
| `kernel` | Number | see meaning | Kernel numbers. | finite number |
| `out` | Number | an integer | Count of output bins, an integer. | whole number |
| `out_std_dev` | Number | an integer | Count of output uncertainties, an integer. | whole number |

**Result:** Kernel-smeared density with uncertainties: one row, out values then out_std_dev uncertainties.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.SMEAR_KERNEL_U(density, std_dev, kernel, out, out_std_dev, scratch)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_smear_kernel_u` and returns its result bit for bit. See [the C API](c-api.md).

### `BEAM_TUNE`

**In plain words:** Fractional betatron tune of the turn-by-turn signal, in turns, between 0 and 0.5.

**Call:** `=HEPSPECTRAL.BEAM_TUNE(turns, work)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `turns` | Number | in one unit of length | Position per turn, in one unit of length. | finite number |

**Result:** Fractional betatron tune of the turn-by-turn signal, in turns, between 0 and 0.5.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.BEAM_TUNE(turns, work)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_beam_tune` and returns its result bit for bit. See [the C API](c-api.md).

### `BEAM_TUNE_U`

**In plain words:** Tune with its standard uncertainty: one row of two numbers, in turns.

**Call:** `=HEPSPECTRAL.BEAM_TUNE_U(turns, std_dev, work)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `turns` | Range or array | in one unit of length | Position per turn, in one unit of length. | finite numbers, valid size |
| `std_dev` | Number | see meaning | Standard uncertainty per turn, same unit. | finite number |

**Result:** Tune with its standard uncertainty: one row of two numbers, in turns.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.BEAM_TUNE_U(turns, std_dev, work)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_beam_tune_u` and returns its result bit for bit. See [the C API](c-api.md).

### `WIENER_DECONVOLVE`

**In plain words:** Wiener deconvolution: one row of out numbers, in the unit of data.

**Call:** `=HEPSPECTRAL.WIENER_DECONVOLVE(data, response, noise_power, signal_power, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | Range or array | see meaning | Measured data. | finite numbers, valid size |
| `response` | Range or array | see meaning | Response of the instrument. | finite numbers, valid size |
| `noise_power` | Range or array | see meaning | Noise power per frequency. | finite numbers, valid size |
| `signal_power` | Number | see meaning | Signal power per frequency. | finite number |
| `out` | Number | an integer | Count of output numbers, an integer. | whole number |

**Result:** Wiener deconvolution: one row of out numbers, in the unit of data.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.WIENER_DECONVOLVE(data, response, noise_power, signal_power, out, scratch)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_wiener_deconvolve` and returns its result bit for bit. See [the C API](c-api.md).

### `WIENER_DECONVOLVE_U`

**In plain words:** Wiener deconvolution with uncertainties: one row, out values then out_std_dev uncertainties.

**Call:** `=HEPSPECTRAL.WIENER_DECONVOLVE_U(data, response, noise_power, signal_power, std_dev, out, out_std_dev, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | Range or array | see meaning | Measured data. | finite numbers, valid size |
| `response` | Range or array | see meaning | Response of the instrument. | finite numbers, valid size |
| `noise_power` | Range or array | see meaning | Noise power per frequency. | finite numbers, valid size |
| `signal_power` | Range or array | see meaning | Signal power per frequency. | finite numbers, valid size |
| `std_dev` | Number | see meaning | Standard uncertainty of the data. | finite number |
| `out` | Number | an integer | Count of output numbers, an integer. | whole number |
| `out_std_dev` | Number | an integer | Count of output uncertainties, an integer. | whole number |

**Result:** Wiener deconvolution with uncertainties: one row, out values then out_std_dev uncertainties.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The input is not valid for the C function. | Check the limits in the Inputs table. |
| `#VALUE!` | An argument has the wrong shape or type. | Give numbers in a range or array of the right size. |

**Example:** `=HEPSPECTRAL.WIENER_DECONVOLVE_U(data, response, noise_power, signal_power, std_dev, out, out_std_dev, scratch)` with your own data.

**Method:** The XLL passes the cells to `rm_hepspectral_wiener_deconvolve_u` and returns its result bit for bit. See [the C API](c-api.md).

## Errors

The XLL returns an Excel error, never a text. `#NUM!` means the C library refused the values (status invalid). `#VALUE!` means the shape or the type of an argument is wrong, or a buffer length is not a whole number. An integer argument above 2^53 returns `#NUM!`.

## Number types

All numbers are 64-bit floating point. A length is a whole number held in a double.

## Accuracy

The XLL returns the same bits as the C library. The harness checks every fixture row under wine.

## Release notes

Part 3: this document and its harness check.

## Help

Open an issue in the repository. See `README.md`.

## Example

<!-- expected output of the XLL harness example -->
```text
=HEPSPECTRAL.LANGAUS_PDF(0.5, {0,1,0.5}) = 0.161773937637
=HEPSPECTRAL.SMEAR_SCRATCH_LEN(16, 0.5, 0.25) = 128
=HEPSPECTRAL.COMPOUND_POISSON_SCRATCH_LEN(16, 4) = 128
=HEPSPECTRAL.LANGAUS_PDF(0.5, {0,0,0.5}) = #NUM!
```

## Technical notes

### Build

The gate builds the XLL with mingw-w64 and the Rust `x86_64-pc-windows-gnu` target:

```text
cargo build --release --target x86_64-pc-windows-gnu -p ricemath-hep-spectral-capi
x86_64-w64-mingw32-gcc -std=c11 -O2 -shared -static-libgcc excel-xll/src/xll.c <static library> -o target/xll/ricemath_hepspectral.xll
```

Run `tools/gate.sh`. The output is `target/xll/ricemath_hepspectral.xll`.

### The declarations

The Excel C API declarations are our own text in `excel-xll/src/xll_abi.h`, written from the public reference. No Microsoft SDK file is in the tree or fetched. We chose own declarations so the licence of the SDK does not apply. The size checks in the code pin the layout of the structures.

### Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Werror` and more (see `tools/gate.sh`).
- `clang-tidy` with `excel-xll/.clang-tidy` and `cppcheck` check the sources and the harness.
- The harness `excel-xll/tests/harness.c` plays the part of Excel under wine. It loads the XLL, checks the registration, replays every fixture row, and checks this document.
- The wine prefix is `target/xll/wine`. The DLL overrides are `WINEDLLOVERRIDES="mscoree,mshtml="`.
- A lint exception has the form `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

### Example check

The harness prints three UDF results of different modules and one `#NUM!` case with 12 significant digits. It compares them with the block in Example.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
