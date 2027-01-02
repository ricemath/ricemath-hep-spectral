# ricemath-hep-spectral

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

See [the guide on numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) for the `_u` calls and `std_dev`.

Each function `name` takes `f64`. Its `name_f32` form takes `f32` and rounds once. Its `name_u` form takes measured numbers. Its `name_ratio` form takes integers and exact ratios. A ratio result is exact when its listed formula uses only addition, subtraction, multiplication, division, and whole powers. An integer that `f64` cannot hold gives an error. For example, `smear_scratch_len(16, 0.1, 0.07)` returns `Ok(128)`; the `f32` inputs `0.1_f32` and `0.07_f32` also return `Ok(128)`. A ratio input `(1, 3)` to `langaus_pdf_ratio` is converted once to `f64`, so its output is the rounded density. The measured form returns the value and its uncertainty. See `docs/number-forms.tsv` for the list of forms.

## In plain words

This library turns the measured signals of a particle-physics experiment into the numbers that a physicist wants. It smears curves like a real detector, models energy loss and pileup, and reads pulses and beam frequencies from noisy samples. Each result can come with an <abbr title="A number that says how far a result may be from the true value.">uncertainty</abbr>.

**Language coverage:** `tools/check_language_functions.py` checks each language folder against the C header. The exceptions are in [docs/language-coverage.md](../language-coverage.md): the XLL has the four Langaus value functions, the Excel add-in has no `density_at`, `distribution_at` or `transverse_momentum`, Fortran gives the `_u` form with the optional `std_dev` argument, and Python, WebAssembly, R, Excel and Fortran have no 32-bit (`_f32`) form.

**What you can do with it:**

- Blur a curve on a grid with a Gaussian or any other kernel, to see what a detector with limited resolution would measure: [smear](#smear), [smear_kernel](#smear_kernel).
- Compute the shape of the energy that a charged particle loses in a thin layer, after the detector blurs it: [langaus_pdf](#langaus_pdf), [langaus_cdf](#langaus_cdf), [langaus_mode](#langaus_mode).
- Compute the probabilities of the total energy when several particles pile up in one event: [compound_poisson](#compound_poisson), [compound_poisson_panjer](#compound_poisson_panjer).
- Find a probability density or a cumulative probability when you know only the [characteristic function](https://en.wikipedia.org/wiki/Characteristic_function_(probability_theory)): [density_at](#density_at), [distribution_at](#distribution_at).
- Undo the blur of a detector in a measured waveform: [wiener_deconvolve](#wiener_deconvolve).
- Read the height and the arrival time of a pulse in noisy samples: [optimal_filter](#optimal_filter), [apply_filter](#apply_filter).
- Describe the angular shape of a collision event and filter a jet image: [fox_wolfram](#fox_wolfram), [jet_image_filter](#jet_image_filter).
- Find the tune of a beam from turn-by-turn readings, and compute a transverse-momentum integral: [beam_tune](#beam_tune), [transverse_momentum](#transverse_momentum).

**Who uses it:**

- Detector physicists, who need the expected shape of the energy loss in a silicon sensor or a gas chamber to fit their data.
- Analysis physicists, who must model pileup (extra energy from many collisions in one readout) and the finite resolution of a detector.
- Electronics and trigger engineers, who need the amplitude and the time of a pulse from the noisy samples of a detector channel.
- Accelerator physicists, who measure the tune of a ring from the position of the beam on many turns.

**Main topics:**

- [Landau distribution](https://en.wikipedia.org/wiki/Landau_distribution): the lopsided shape of the energy that a particle loses in a thin layer. It has a sharp peak and a long tail.
- [Convolution](https://en.wikipedia.org/wiki/Convolution): the blur that a detector adds. The library does it with the [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform).
- [Compound Poisson distribution](https://en.wikipedia.org/wiki/Compound_Poisson_distribution): the total of a random number of random deposits. This is the model of pileup.
- [Characteristic function](https://en.wikipedia.org/wiki/Characteristic_function_(probability_theory)): a transform of a probability law. The library turns it back into a density.
- [Deconvolution](https://en.wikipedia.org/wiki/Deconvolution): the reverse of a blur. The library uses the [Wiener filter](https://en.wikipedia.org/wiki/Wiener_deconvolution).
- [Matched filter](https://en.wikipedia.org/wiki/Matched_filter): a weighted sum of samples that reads a pulse with the smallest noise.
- [Jet](https://en.wikipedia.org/wiki/Jet_(particle_physics)) images and event shapes: a jet is a narrow spray of particles. An <abbr title="A set of numbers that describes the overall shape of a whole collision event.">event shape</abbr> is one set of numbers for a whole collision.
- [Hankel transform](https://en.wikipedia.org/wiki/Hankel_transform): the integral with a [Bessel function](https://en.wikipedia.org/wiki/Bessel_function) that links impact distance and <abbr title="The part of the momentum of a particle that is at right angles to the beam.">transverse momentum</abbr>.
- [Betatron oscillations](https://en.wikipedia.org/wiki/Betatron_oscillations): the sideways swing of a beam in a ring. The tune counts the swings in each turn.

**A small example.** Two particles fly in opposite directions, each with a momentum of 45 GeV. The first three <abbr title="Numbers H_0, H_1, H_2, ... that say how the momenta of an event are spread in angle.">Fox-Wolfram moments</abbr> are `[1.0, 0.0, 1.0]`. The first moment, `H_0`, is always 1. This result comes from the doc test of [fox_wolfram](#fox_wolfram).

```rust
use ricemath_hep_spectral::fox_wolfram;
let mut h = [0.0; 3];
fox_wolfram(&[[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]], &mut h).unwrap();
assert_eq!(h, [1.0, 0.0, 1.0]);
```

A second real result: for a pure Landau law with `location = 0` and `width = 1`, [langaus_mode](#langaus_mode) gives about -0.222782981256. The peak is left of the location parameter.

![A thin spike on a grid becomes a wider smooth bump after smearing.](../images/smear.svg)

The library works in `f32` and `f64`. It needs no allocation: you pass the output and `scratch` buffers. It runs without the standard library (`no_std`) and gives the same bits on every platform.

## Words to know

- **Characteristic function:** the [characteristic function](https://en.wikipedia.org/wiki/Characteristic_function_(probability_theory)) of a random variable is the average of `exp(i t X)`. It holds the same information as the density.
- **Convolution:** the [convolution](https://en.wikipedia.org/wiki/Convolution) mixes two functions. A blur is a convolution with a kernel.
- **Kernel:** the small weight pattern of a blur or filter. See [kernel](https://en.wikipedia.org/wiki/Kernel_(image_processing)).
- **Probability density:** the [probability density function](https://en.wikipedia.org/wiki/Probability_density_function) gives the chance per unit of the value.
- **Distribution function:** the [cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function) gives the chance that the value is below a point.
- **Mode:** the [mode](https://en.wikipedia.org/wiki/Mode_(statistics)) is the most probable value, the top of the peak.
- **Standard uncertainty:** the [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation) of an error. The `_u` functions give it.
- **First-order propagation:** the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) with the first derivative only. It is exact for linear functions.
- **Fast Fourier transform (FFT):** a fast way to compute the [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform).
- **Nyquist frequency:** the highest frequency that a grid can show. See [Nyquist frequency](https://en.wikipedia.org/wiki/Nyquist_frequency).
- **Pileup:** <abbr title="Extra energy in a detector from several collisions or particles in the same readout.">pileup</abbr> adds up several deposits in one readout.
- **Poisson law:** the [Poisson distribution](https://en.wikipedia.org/wiki/Poisson_distribution) gives the chance of a number of random events with a fixed mean.
- **Pseudorapidity (eta) and azimuth (phi):** the [pseudorapidity](https://en.wikipedia.org/wiki/Pseudorapidity) says how close a particle flies to the beam. The [azimuth](https://en.wikipedia.org/wiki/Azimuth) is the angle around the beam.
- **Legendre polynomial:** a family of [Legendre polynomials](https://en.wikipedia.org/wiki/Legendre_polynomials) `P_l`. The Fox-Wolfram moments use them.
- **Covariance matrix:** the [covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix) lists how the noise of the samples is linked.
- **Cholesky decomposition:** a way to solve with a [positive-definite matrix](https://en.wikipedia.org/wiki/Positive-definite_matrix). See [Cholesky decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition).
- **Hann window:** the [Hann window](https://en.wikipedia.org/wiki/Hann_function) fades the ends of a signal to zero before a Fourier transform.
- **Gauss-Legendre rule:** a [quadrature rule](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature) that integrates with few points.
- **Jet:** a [jet](https://en.wikipedia.org/wiki/Jet_(particle_physics)) is a narrow spray of particles.
- **GeV:** the [electronvolt](https://en.wikipedia.org/wiki/Electronvolt) is a unit of energy. One GeV is 10^9 electronvolts; physicists also use it as a unit of momentum (divided by the speed of light).
- **Scratch buffer:** a work array that you give to a function. The library never allocates. The `*_scratch_len` functions tell you its length.
- **`_u` function:** the same function as its plain twin, plus the standard uncertainty. The value has the same bits as the plain function.

## How the parts fit together

![A map: three steps for most functions, and seven groups of functions.](../images/map.svg)

- **The usual three steps.** (1) Ask a `*_scratch_len` function for the buffer length, when it exists. (2) Call the function. (3) Call the `_u` twin when you need uncertainties. The `_u` function gives the same values as the plain one.
- **Smearing:** [smear](#smear) blurs with a Gaussian. [smear_kernel](#smear_kernel) blurs with a kernel that you give. The lengths come from [smear_scratch_len](#smear_scratch_len) and [smear_kernel_scratch_len](#smear_kernel_scratch_len). The uncertainties come from [smear_u](#smear_u) and [smear_kernel_u](#smear_kernel_u).
- **Energy loss:** [langaus_pdf](#langaus_pdf) and [langaus_cdf](#langaus_cdf) give the curve. [langaus_mode](#langaus_mode) gives the peak. The `_u` twins are [langaus_pdf_u](#langaus_pdf_u), [langaus_cdf_u](#langaus_cdf_u) and [langaus_mode_u](#langaus_mode_u). Landau and Gauss are already combined here, so the Gaussian resolution is already in the result of [langaus_pdf](#langaus_pdf).
- **Pileup:** [compound_poisson](#compound_poisson) uses the FFT. [compound_poisson_panjer](#compound_poisson_panjer) uses a recursion with no buffer; use it for a mean below about 700. [compound_poisson_u](#compound_poisson_u) adds uncertainties. Get the buffer length from [compound_poisson_scratch_len](#compound_poisson_scratch_len).
- **Inversion:** [density_at](#density_at) and [distribution_at](#distribution_at) work for any law with a known characteristic function. Use them when no special function like [langaus_pdf](#langaus_pdf) exists.
- **Waveforms:** [wiener_deconvolve](#wiener_deconvolve) cleans a whole waveform. To read one pulse, call [optimal_filter](#optimal_filter) once for the weights, then [apply_filter](#apply_filter) for each waveform.
- **Event shapes and images:** [fox_wolfram](#fox_wolfram) describes one event. [jet_image_filter](#jet_image_filter) filters a jet image.
- **Beam and transverse momentum:** [beam_tune](#beam_tune) reads the tune. [transverse_momentum](#transverse_momentum) computes a Hankel integral and returns an error estimate with the value.

## Types and errors

- `Float` is the trait for `f32` and `f64`. All functions are generic over it.
- `Error` is the one error type. `InvalidInput` names the argument and the broken rule. `Length` names a slice with the wrong length. `Overflow` means that a result does not fit. `Write` means that a writer failed.
- `Langaus` holds `location`, `width` and `sigma` for the energy-loss functions. `Inverted` holds a `value` and an `error` estimate. `InversionLimits` holds `tolerance`, `t_max` and `max_panels`. `PulseEstimate` is a pair of numbers: the amplitude and the amplitude times time.

## Smearing

![A thin spike on a grid becomes a wider smooth bump after smearing.](../images/smear.svg)

### smear_scratch_len

**In plain words:** Tells you how long the work buffer of `smear` and `smear_u` must be. Call it before you make the buffer.

**Inputs:** `n` (count of samples), `step` (grid spacing, finite and above 0), `resolution` (Gauss width in the unit of the grid, finite and not negative).

**Result:** A count of entries: four times the padded grid length. The padded length is a power of two with room for the samples and 8 sigma on each side.

**It fails when:** `step` is not finite and positive, or `resolution` is negative or not finite (`InvalidInput`); the padded grid has more than 2^30 points (`Overflow`).

**Method:** The padded length is the smallest power of two that is at least `n + 16 * resolution / step`.

**Sources:** Method: `docs/methods/smear.md#smear_scratch_len` No outside source is cited.

**More detail:** The FFT needs a grid of a power-of-two length. The extra room on each side stops the blur from wrapping round the ends of the grid. A wider `resolution` needs more room and a longer buffer. The doc test shows that 100 samples with step 0.25 and resolution 1.0 need 4 × 256 entries.

**How it fits:** Pass the result as the length of `scratch` in [smear](#smear) or [smear_u](#smear_u). For a kernel that you choose, use [smear_kernel_scratch_len](#smear_kernel_scratch_len).

### smear_kernel_scratch_len

**In plain words:** Tells you how long the work buffer of `smear_kernel` and `smear_kernel_u` must be.

**Inputs:** `n` (count of samples), `kernel_len` (count of kernel entries).

**Result:** A count of entries: four times the padded grid length, where the padded length is a power of two with at least `n + kernel_len` points.

**It fails when:** the padded grid has more than 2^30 points (`Overflow`).

**Method:** The padded length is the smallest power of two that holds the samples and the kernel.

**Sources:** Method: `docs/methods/smear.md#smear_kernel_scratch_len` No outside source is cited.

**More detail:** The padding is long enough that the [convolution](https://en.wikipedia.org/wiki/Convolution) does not wrap round. The doc test shows that 100 samples and a kernel of 5 entries need 4 × 128 entries. The buffer holds the complex spectra of the signal and of the kernel.

**How it fits:** Pass the result as `scratch` length in [smear_kernel](#smear_kernel) or [smear_kernel_u](#smear_kernel_u). For a Gaussian use [smear_scratch_len](#smear_scratch_len).

### smear

**In plain words:** Blurs a curve that sits on a regular grid with a Gaussian. Use it to see what a detector with limited resolution would measure.

**Inputs:** `density` (samples on a grid, not empty, all finite), `step` (grid spacing, finite and above 0), `resolution` (Gauss width in the unit of the grid, finite and not negative), `out` (at least as long as `density`), `scratch` (at least the length from [smear_scratch_len](#smear_scratch_len)).

**Result:** `out[..density.len()]` holds the blurred samples. Weight that leaves the grid is lost.

**It fails when:** `density`, `step` or `resolution` is not valid (`InvalidInput`); `density` is empty or `out` or `scratch` is too short (`Length`); the padded grid has more than 2^30 points (`Overflow`). `out` is then unchanged.

**Method:** The code pads the grid with zeros, multiplies the spectrum by `exp(-(k sigma)^2 / 2)` and transforms back.

**Sources:** Method: `docs/methods/smear.md#smear` No outside source is cited.

**More detail:** A detector never measures a sharp value: it adds a random error. The result of that error on a curve is a [convolution](https://en.wikipedia.org/wiki/Convolution) with a [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution). In Fourier space a convolution is a simple product, so the code uses the [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform). If some weight moves beyond the ends of the grid, the sum of `out` is smaller than the sum of `density`. To renormalise, multiply `out` by the sum of `density` over the sum of `out`. The spectrum has a cut at the [Nyquist frequency](https://en.wikipedia.org/wiki/Nyquist_frequency), so use a `resolution` of at least 2 steps. A smaller value gives a small ripple.

**How it fits:** Size the buffer with [smear_scratch_len](#smear_scratch_len). Use [smear_u](#smear_u) for uncertainties and [smear_kernel](#smear_kernel) for a kernel that is not a Gaussian.

### smear_kernel

**In plain words:** Blurs a curve on a regular grid with a kernel that you give. Use it when the detector response is not a Gaussian.

**Inputs:** `density` (samples, not empty, finite), `kernel` (odd length, finite, not empty; the middle entry is the weight at distance 0), `out` (at least as long as `density`), `scratch` (at least [smear_kernel_scratch_len](#smear_kernel_scratch_len)).

**Result:** `out[i]` is the sum over `j` of `kernel[c + i - j] * density[j]`, with `c` the middle index of the kernel.

**It fails when:** `density` or `kernel` is not finite, or `kernel` has an even length (`InvalidInput`); `density` or `kernel` is empty, or `out` or `scratch` is too short (`Length`); the padded grid has more than 2^30 points (`Overflow`). `out` is then unchanged.

**Method:** Linear [convolution](https://en.wikipedia.org/wiki/Convolution) by the FFT with enough zero padding.

**Sources:** Method: `docs/methods/smear.md#smear_kernel` No outside source is cited.

**More detail:** Each output sample is a weighted sum of the nearby input samples. The kernel is the answer of the detector to a single spike. Because the padding is long enough, nothing wraps round. Weight beyond the grid is lost, as in [smear](#smear). The doc test uses a spike and the kernel `[0.25, 0.5, 0.25]`: the output repeats the kernel.

**How it fits:** Size the buffer with [smear_kernel_scratch_len](#smear_kernel_scratch_len). For a Gaussian kernel, [smear](#smear) builds it for you. [smear_kernel_u](#smear_kernel_u) adds uncertainties.

### smear_u

**In plain words:** Blurs a curve like `smear` and also tells how uncertain each blurred sample is. Use it when the input samples have errors.

**Inputs:** the inputs of [smear](#smear), plus `std_dev` (one finite, non-negative standard uncertainty for each sample, or one value for all) and `out_std_dev` (at least as long as `density`). The order is `density`, `std_dev`, `step`, `resolution`, `out`, `out_std_dev`, `scratch`.

**Result:** `out` has the same bits as the result of [smear](#smear). `out_std_dev[k]` is the standard uncertainty of `out[k]`.

**It fails when:** as [smear](#smear), and when `std_dev` has a wrong length or a negative or non-finite value, or `out_std_dev` is too short (`Length` or `InvalidInput`). `out` and `out_std_dev` are then unchanged.

**Method:** The blur is linear, so the uncertainty is exact: the square root of the convolution of the squared kernel with the squared `std_dev`.

**Sources:** Same method as `smear`.

**More detail:** The errors of two samples are independent. Each output sample mixes many input samples, and its uncertainty adds their errors in quadrature with the squared kernel weights. In the doc test the input samples are 1.0 with an uncertainty of 0.5; the middle output has an uncertainty above 0 and below 0.5, because the blur averages the errors. A `std_dev` of zeros gives zeros.

**How it fits:** It gives the same values as [smear](#smear). Size `scratch` with [smear_scratch_len](#smear_scratch_len). For your own kernel use [smear_kernel_u](#smear_kernel_u).

### smear_kernel_u

**In plain words:** Blurs a curve with your own kernel like `smear_kernel` and tells how uncertain each blurred sample is.

**Inputs:** the inputs of [smear_kernel](#smear_kernel), plus `std_dev` (one finite, non-negative value for each sample, or one for all) and `out_std_dev` (at least as long as `density`). The order is `density`, `std_dev`, `kernel`, `out`, `out_std_dev`, `scratch`.

**Result:** `out` is the same as from [smear_kernel](#smear_kernel). `out_std_dev` holds the standard uncertainty of each output. The kernel itself is exact.

**It fails when:** as [smear_kernel](#smear_kernel) and [smear_u](#smear_u).

**Method:** The square root of the convolution of the squared kernel with the squared `std_dev`.

**Sources:** Same method as `smear_kernel`.

**More detail:** The result is exact for independent sample errors, because the blur is linear. In the doc test four samples of 1.0 have an uncertainty of 1.0 and the kernel is `[0.5, 0.5, 0.5]`. The second output sample has an uncertainty of `0.5 * sqrt(3)`: three input samples each add `(0.5 * 1.0)^2`.

**How it fits:** Size `scratch` with [smear_kernel_scratch_len](#smear_kernel_scratch_len). For a Gaussian use [smear_u](#smear_u).

## Energy loss: Landau with Gauss

![A skewed curve with a sharp peak and a long tail to the right. The peak lies a little left of the location parameter.](../images/landau.svg)

A charged particle that crosses a thin layer loses a random amount of energy. The [Landau distribution](https://en.wikipedia.org/wiki/Landau_distribution) describes it: a sharp peak and a long tail. The detector then adds a Gaussian error. The functions below take a `Langaus` value: `location`, `width` (Landau scale, above 0) and `sigma` (Gaussian standard deviation, 0 for a pure Landau law), all in the unit of `x`. The `location` is the location of the standard Landau variable. It is not the peak: use [langaus_mode](#langaus_mode) for the peak.

### langaus_pdf

**In plain words:** Gives the probability density of the energy loss after the detector blurs it. Use it as the shape to fit to energy-loss data.

**Inputs:** `x` (finite; the energy, in the unit of `location`), `parameters` (a `Langaus` with finite `location`, finite `width` above 0, finite `sigma` not below 0).

**Result:** The density at `x`, per unit of `x`.

**It fails when:** `x` or `location` is not finite, `width` is not finite and positive, or `sigma` is not finite or is negative (`InvalidInput` with the name); standardisation or the density does not fit (`Overflow`).

**Method:** The density is the inverse transform of the characteristic function `exp(-pi t/2 - i t ln t)` times the Gauss factor `exp(-(sigma t)^2 / 2)`, computed by contour quadrature.

**Sources:** Method: `docs/methods/energy_loss.md#langaus_pdf` Landau 1944, On the energy loss of fast particles by ionization (formula, locator missing): nobody read it. Koelbig and Schorr 1984, A program package for the Landau distribution (formula, locator missing): nobody read it. Gap: published; the work was not read (read: none).

**More detail:** The law is the sum of a Landau variable and a Gaussian error. The [characteristic function](https://en.wikipedia.org/wiki/Characteristic_function_(probability_theory)) of a sum is the product of the two functions, so the Gauss factor just multiplies the Landau one. The code keeps the right tail through standard `x = 1000`. On the tested grid (`x = 20, 50, 100, 300, 1000` and `sigma/width = 0, 0.5, 2`) the relative density error in `f64` is below 7e-14. In `f32` the tested bound is four machine epsilons. The doc test shows that the pure Landau density at its location is between 0.17 and 0.19.

**How it fits:** [langaus_cdf](#langaus_cdf) gives the probability below `x`. [langaus_mode](#langaus_mode) gives the peak. [langaus_pdf_u](#langaus_pdf_u) adds uncertainties. For any other law with a known characteristic function use [density_at](#density_at).

### langaus_cdf

**In plain words:** Gives the probability that the energy loss is below a value. Use it for cuts and efficiencies.

**Inputs:** the same as [langaus_pdf](#langaus_pdf): `x` and a `Langaus`.

**Result:** The distribution function at `x`.

**It fails when:** as [langaus_pdf](#langaus_pdf).

**Method:** The same contour quadrature as the density, for the distribution integral.

**Sources:** Method: `docs/methods/energy_loss.md#langaus_cdf` Landau 1944, On the energy loss of fast particles by ionization (formula, locator missing): nobody read it. Koelbig and Schorr 1984, A program package for the Landau distribution (formula, locator missing): nobody read it. Gap: published; the work was not read (read: none).

**More detail:** This is the area under the density to the left of `x`. It rises from 0 to 1. The doc test shows that the pure Landau distribution at its location is between 0.28 and 0.29. So about 28 % of the particles lose less than the location value. See [cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function).

**How it fits:** It is the integral of [langaus_pdf](#langaus_pdf). [langaus_cdf_u](#langaus_cdf_u) adds uncertainties. [distribution_at](#distribution_at) does the same job for any characteristic function.

### langaus_pdf_u

**In plain words:** Gives the density and how much it can change when the three parameters are uncertain. Use it to draw an error band around a fit.

**Inputs:** `x`, `parameters` as in [langaus_pdf](#langaus_pdf), and `std_dev` (a `Langaus` whose fields are the standard uncertainties of `location`, `width` and `sigma`, each finite and not negative, in their own units).

**Result:** A pair `(density, uncertainty)`. The density has the same bits as [langaus_pdf](#langaus_pdf).

**It fails when:** as [langaus_pdf](#langaus_pdf); a field of `std_dev` is negative or not finite (name `std_dev`); the uncertainty does not fit (`Overflow`).

**Method:** First-order [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) from the derivatives of the density.

**Sources:** Same method as `langaus_pdf`.

**More detail:** The three parameter errors are independent. The coordinate `x` is exact. The derivative with respect to `x` is the negative of the derivative with respect to `location`. Zero errors give zero uncertainty. The code uses no list or buffer.

**How it fits:** For the distribution use [langaus_cdf_u](#langaus_cdf_u). The value is the same as from [langaus_pdf](#langaus_pdf).

### langaus_cdf_u

**In plain words:** Gives the probability below a value and how much it can change when the three parameters are uncertain.

**Inputs:** the same as [langaus_pdf_u](#langaus_pdf_u).

**Result:** A pair `(probability, uncertainty)`. The probability has the same bits as [langaus_cdf](#langaus_cdf).

**It fails when:** with the errors of [langaus_cdf](#langaus_cdf) and [langaus_pdf_u](#langaus_pdf_u).

**Method:** First-order propagation with the derivatives of the distribution.

**Sources:** Same method as `langaus_cdf`.

**More detail:** The rules are those of [langaus_pdf_u](#langaus_pdf_u): independent parameter errors, exact `x`, zero errors give zero uncertainty. The result is local: it holds for small parameter errors.

**How it fits:** See [langaus_pdf_u](#langaus_pdf_u) for the density.


### langaus_mode_u

**In plain words:** Gives the most probable energy loss and how much it can change when the three parameters are uncertain.

**Inputs:** the same as [langaus_pdf_u](#langaus_pdf_u), without `x`.

**Result:** A pair `(mode, uncertainty)`. The mode has the same bits as [langaus_mode](#langaus_mode).

**It fails when:** with the errors of [langaus_mode](#langaus_mode), or when a field of `std_dev` is negative or not finite.

**Method:** First-order propagation. The mode is `location + width * m(sigma / width)`; the slope of `m` comes from a central difference of the mode search.

**Sources:** Same method as `langaus_mode`.

**Precision:** The value has the same bits as `langaus_mode`. The uncertainty uses slopes computed in `f64`, then rounds once to the caller's number type. It is a local first-order estimate for small input errors.

**More detail:** The three parameter errors are independent. Zero errors give zero uncertainty.

**How it fits:** For the density use [langaus_pdf_u](#langaus_pdf_u).

### langaus_mode

**In plain words:** Gives the most probable energy loss, the top of the peak. Use it when you need the peak and not the location parameter.

**Inputs:** `parameters` (a `Langaus`, as for [langaus_pdf](#langaus_pdf)).

**Result:** The position of the peak, in the unit of `location`.

**It fails when:** a parameter is invalid (as [langaus_pdf](#langaus_pdf)), or the standardised resolution or the result does not fit (`Overflow`).

**Method:** Bisection on the zero of the derivative of the density.

**Sources:** Method: `docs/methods/energy_loss.md#langaus_mode` Landau 1944, On the energy loss of fast particles by ionization (formula, locator missing): nobody read it. Koelbig and Schorr 1984, A program package for the Landau distribution (formula, locator missing): nobody read it. Gap: published; the work was not read (read: none).

**More detail:** The [mode](https://en.wikipedia.org/wiki/Mode_(statistics)) is where the density is largest. The standard Landau peak lies below the location. For `location = 0`, `width = 1` and `sigma = 0` the doc test gives -0.222782981256. A Gaussian resolution changes the mode. The [bisection method](https://en.wikipedia.org/wiki/Bisection_method) halves an interval around the zero until it is small.

**How it fits:** It uses the density of [langaus_pdf](#langaus_pdf). The `location` that you fit is not this value.

## Pileup

When many particles hit a detector in one readout, their energies add up. If the number of particles is [Poisson](https://en.wikipedia.org/wiki/Poisson_distribution) with a mean, and each deposit has its own discrete law, the total follows a [compound Poisson distribution](https://en.wikipedia.org/wiki/Compound_Poisson_distribution). The deposits live on the grid `0, 1, 2, ...`.

### compound_poisson_scratch_len

**In plain words:** Tells you how long the work buffer of `compound_poisson` and `compound_poisson_u` must be.

**Inputs:** `n` (count of output probabilities, at least 1), `single_len` (count of single-deposit probabilities, at least 1).

**Result:** A count of entries: two times the padded length. The padded length is a power of two of at least four times the longer of `n` and `single_len`.

**It fails when:** `n` or `single_len` is 0 (`Length`); the padded grid has more than 2^30 points (`Overflow`).

**Method:** Doubling a power of two until it is at least `4 * max(n, single_len)`.

**Sources:** Method: `docs/methods/pileup.md#compound_poisson_scratch_len` No outside source is cited.

**More detail:** The extra room keeps the part of the sum above the grid from wrapping round. The doc test shows that 40 outputs and 4 probabilities need 2 × 256 entries.

**How it fits:** Pass the result as `scratch` in [compound_poisson](#compound_poisson) or [compound_poisson_u](#compound_poisson_u). [compound_poisson_panjer](#compound_poisson_panjer) needs no buffer.

### compound_poisson

**In plain words:** Gives the probability of each total energy when a random Poisson number of particles each deposit energy. Use it to model pileup.

**Inputs:** `mean` (mean number of deposits, finite and not negative), `single` (probabilities of one deposit on the grid 0, 1, 2, ..., not empty, finite, not negative; they need not sum to 1), `out` (not empty), `scratch` (at least [compound_poisson_scratch_len](#compound_poisson_scratch_len)).

**Result:** `out[k]` is the probability that the total is `k`. Probability above `out.len()` is not returned.

**It fails when:** `mean` or `single` is invalid (`InvalidInput`); `out` or `single` is empty, or `scratch` is too short (`Length`); the padded grid is too large (`Overflow`).

**Method:** The transform of the total is `exp(mean (phi - 1))`; the code uses an FFT on a padded grid with an exponential tilt.

**Sources:** Method: `docs/methods/pileup.md#compound_poisson` Panjer 1981, Recursive evaluation of a family of compound distributions (formula, locator missing): nobody read it. Gap: published; the work was not read (read: none).

**More detail:** The sum has no upper end, but the FFT grid does. Without care, the part above the grid wraps round into the result. The code multiplies the input by `exp(-8 k / m)`, where `m` is the padded length, and removes this factor after the inverse transform. The wrapped part is then at most `exp(-8)` times the probability above the padded length. The tilt costs at most a factor `exp(2)` in rounding error. The doc test uses a deposit of exactly 1: the total is then a Poisson number, and `out[1]` equals `exp(-1)` within 1e-12.

**How it fits:** [compound_poisson_panjer](#compound_poisson_panjer) gives the same law by a recursion and needs no buffer. [compound_poisson_u](#compound_poisson_u) adds uncertainties. Size `scratch` with [compound_poisson_scratch_len](#compound_poisson_scratch_len).

### compound_poisson_panjer

**In plain words:** Gives the same pileup probabilities as `compound_poisson`, with a simple recursion and no work buffer.

**Inputs:** `mean` (finite, not negative), `single` (not empty, finite, not negative), `out` (not empty).

**Result:** `out[k]` is the probability that the total is `k`.

**It fails when:** `mean` or `single` is invalid (`InvalidInput`); `out` or `single` is empty (`Length`).

**Method:** The [Panjer recursion](https://en.wikipedia.org/wiki/Panjer_recursion): `g_0 = exp(mean (p_0 - 1))` and `g_k = (mean / k) * sum over j of j p_j g_(k-j)`.

**Sources:** Method: `docs/methods/pileup.md#compound_poisson_panjer` Panjer 1981, Recursive evaluation of a family of compound distributions (formula, locator missing): nobody read it. Gap: published; the work was not read (read: none).

**More detail:** Each probability follows from the earlier ones, so no [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform) is needed. The start value `exp(mean (p_0 - 1))` can underflow when the mean is above about 700; then use [compound_poisson](#compound_poisson). The doc test shows that for a deposit of 1 and a mean of 1, `out[2]` is `exp(-1) / 2`.

**How it fits:** Use it for small means and short outputs; use [compound_poisson](#compound_poisson) for a large mean. There is no `_u` twin: [compound_poisson_u](#compound_poisson_u) gives uncertainties.

### compound_poisson_u

**In plain words:** Gives the pileup probabilities and an uncertainty for each. Use it when the mean or the single-deposit probabilities have errors.

**Inputs:** the inputs of [compound_poisson](#compound_poisson), plus `std_mean` (standard uncertainty of `mean`), `std_single` (one value for each probability, or one for all) and `out_std_dev` (at least as long as `out`). The order is `mean`, `single`, `std_mean`, `std_single`, `out`, `out_std_dev`, `scratch`.

**Result:** `out` is the same as from [compound_poisson](#compound_poisson). `out_std_dev[k]` is the standard uncertainty of `out[k]`.

**It fails when:** as [compound_poisson](#compound_poisson); a standard uncertainty is negative or not finite, or `std_single` has a wrong length (`InvalidInput` or `Length`); `out_std_dev` is too short (`Length`).

**Method:** First-order propagation with the derivative `mean * g_(k-j)` for a probability `p_j`. For the mean the derivative is the convolution of `single - delta_0` with the result.

**Sources:** Same method as `compound_poisson`.

**More detail:** The errors of the mean and of each probability are independent. The result is not linear in the inputs, so the variance is a first-order value. A zero error gives zero uncertainty. In the doc test all errors are 0, and so all uncertainties are 0.

**How it fits:** See [compound_poisson](#compound_poisson) for the values and [compound_poisson_scratch_len](#compound_poisson_scratch_len) for the buffer.

## Inversion of characteristic functions

Sometimes you know the [characteristic function](https://en.wikipedia.org/wiki/Characteristic_function_(probability_theory)) of a law but not its density. The two functions below turn it back into a density or a distribution. The caller gives `phi(t)` as a closure that returns `(Re, Im)` for `t >= 0`. `Inverted` holds the `value` and an `error` estimate that is never negative. `InversionLimits` holds `tolerance` (finite and above 0), `t_max` (finite and above 0) and `max_panels` (at least 1).

### density_at

**In plain words:** Computes the probability density at one point from the characteristic function. It also gives an error value.

**Inputs:** `phi` (closure from `t >= 0` to `(Re, Im)` of the characteristic function), `x` (finite), `limits` (`InversionLimits`).

**Result:** An `Inverted` with the density and an estimate of the largest absolute error.

**It fails when:** `x` is not finite (`InvalidInput`, name `x`); a limit breaks its rule (name `limits`); `phi` returns a value that is not finite (name `phi`).

**Method:** The Gil-Pelaez formula `f(x) = 1/pi * integral from 0 to infinity of Re(exp(-i t x) phi(t)) dt`, with Gauss-Legendre panels.

**Sources:** Method: `docs/methods/inversion.md#density_at` Gil-Pelaez 1951, Note on the inversion theorem (formula, locator missing): nobody read it. Gap: published; the work was not read (read: none).

**More detail:** The integral is cut into panels. Each panel is at most `6 / |x|` wide, so it holds a bounded phase. A 16-point [Gauss-Legendre](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature) rule runs on each panel. The error value of a panel is the gap between the rule on the whole panel and the rule on its two halves. The error value also adds a rounding term and an estimate of the cut tail, with a safety factor of 2. The tail estimate assumes that `|phi|` falls like a power or faster. When `max_panels` or `t_max` ends the run, you still get the result with its error value. The doc test uses the standard normal law at 0: the value is 0.3989422804014327 within the error value.

**How it fits:** [distribution_at](#distribution_at) gives the probability below a point. [langaus_pdf](#langaus_pdf) is a special case for the Landau law.

### distribution_at

**In plain words:** Computes the probability that the variable is below a point, from the characteristic function. It also gives an error value.

**Inputs:** the same as [density_at](#density_at).

**Result:** An `Inverted` with the distribution value and an error estimate.

**It fails when:** as [density_at](#density_at).

**Method:** The Gil-Pelaez formula `F(x) = 1/2 - 1/pi * integral from 0 to infinity of Im(exp(-i t x) phi(t)) / t dt`.

**Sources:** Method: `docs/methods/inversion.md#distribution_at` Gil-Pelaez 1951, Note on the inversion theorem (formula, locator missing): nobody read it. Gap: published; the work was not read (read: none).

**More detail:** The panels, the rule and the error value are those of [density_at](#density_at). The doc test uses the standard normal law: the distribution at 0 is 0.5 within the error value.

**How it fits:** [density_at](#density_at) gives the density. [langaus_cdf](#langaus_cdf) is a special case for the Landau law.

## Waveforms and pulse filters

A detector channel gives a list of samples in time. The functions below clean a whole waveform, or read the height and the time of one pulse.

### wiener_deconvolve

**In plain words:** Removes a known detector response from a measured waveform and keeps the noise from growing. Use it to recover the signal before the detector blurred it.

**Inputs:** `data` (measured samples, not empty, finite), `response` (the impulse response of the detector, same length, finite), `noise_power` (power of the noise at each frequency, same length, not negative), `signal_power` (power of the signal at each frequency, same length, above 0), `out` (at least `n` entries), `scratch` (at least `6 * n` entries). The powers are in DFT order.

**Result:** `out[..n]` holds the real part of the filtered waveform.

**It fails when:** a value is not finite, `noise_power` is negative, `signal_power` is not positive, or `response` makes a gain denominator zero (`InvalidInput`); `data` is empty, input lengths differ or a buffer is short (`Length`); arithmetic overflows (`Overflow`). `out` is unchanged on error.

**Method:** The Wiener gain `conj(H) / (|H|^2 + noise_power / signal_power)` applied in the Fourier domain, where `H` is the DFT of `response`.

**Sources:** Method: `docs/methods/waveform.md#wiener_deconvolve` No outside source is cited. Gap: no source named in the spec; derivation not written.

**More detail:** A plain division by `H` would blow up the noise at frequencies where the response is small. The Wiener gain gives up a little signal there. See [Wiener deconvolution](https://en.wikipedia.org/wiki/Wiener_deconvolution). The data are treated as circular. Lengths that are a power of two use the [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform); other lengths use the direct [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform). The response and both powers are treated as exact. The doc test uses the response `[1, 0]` (no blur), and the data `[2, 4]` come back as `[1, 2]` because noise power equals signal power and halves them.

**How it fits:** [wiener_deconvolve_u](#wiener_deconvolve_u) adds uncertainties. To read one pulse use [optimal_filter](#optimal_filter) and [apply_filter](#apply_filter). A blur like the one that this function removes is made by [smear_kernel](#smear_kernel).

### wiener_deconvolve_u

**In plain words:** Removes a known detector response like `wiener_deconvolve` and also tells how uncertain each output sample is.

**Inputs:** the inputs of [wiener_deconvolve](#wiener_deconvolve), plus `std_dev` (one finite, non-negative value, or one for each sample) and `out_std_dev` (at least `n` entries). The order is `data`, `response`, `noise_power`, `signal_power`, `std_dev`, `out`, `out_std_dev`, `scratch`.

**Result:** `out` has the same bits as from [wiener_deconvolve](#wiener_deconvolve). `out_std_dev` holds the standard uncertainty of each sample.

**It fails when:** as [wiener_deconvolve](#wiener_deconvolve); `std_dev` is invalid or `out_std_dev` is too short. Input errors leave both outputs unchanged.

**Method:** The output variance is the circular convolution of `g*g` and `std_dev^2`, where `g` is the real impulse response of the filter.

**Sources:** Same method as `wiener_deconvolve`.

**More detail:** The filter is linear, so the uncertainty is exact when the sample errors are independent. The response and the spectra have no uncertainty. The code uses Fourier transforms with the same length rule as the value. In the doc test each sample has an error of 0.2. The filter halves each sample, so the first output has an uncertainty of 0.1.

**How it fits:** See [wiener_deconvolve](#wiener_deconvolve) for the values.

### optimal_filter

**In plain words:** Builds the best weights to read the height and the arrival time of a pulse in noisy samples. Call it once for each detector channel.

**Inputs:** `pulse` (template of the pulse shape, at least 2 samples, finite), `slope` (template of its derivative, same length, finite), `covariance` (`n * n` entries in row order: a symmetric positive definite matrix), `amplitude_weights` and `time_weights` (`n` entries each, output), `work` (at least `n * n + 2 * n` entries).

**Result:** A pair of variances `(a.C.a, b.C.b)`: the variance of the amplitude estimate and the variance of the amplitude-times-time estimate. The two weight lists hold the filter.

**It fails when:** a template or the covariance is not finite, the covariance is not symmetric positive definite, or the templates are dependent (`InvalidInput`); `pulse` has fewer than 2 samples, lengths differ or a buffer is short (`Length`); arithmetic overflows (`Overflow`). The weights are unchanged on error.

**Method:** Constrained minimum variance: a [Cholesky](https://en.wikipedia.org/wiki/Cholesky_decomposition) solve gives `C^-1 p` and `C^-1 s`, then a two by two constraint solve gives the weights.

**Sources:** Method: `docs/methods/pulse.md#optimal_filter` Gatti and Manfredi 1986, Processing the signals from solid-state detectors in elementary-particle physics (formula, locator missing): nobody read it. Cleland and Stern 1994, Signal processing considerations for liquid ionization calorimeters in a high rate environment (formula, locator missing): nobody read it. Gap: published; the work was not read (read: none).

**More detail:** The weights `a` and `b` obey `a.p = 1`, `a.s = 0`, `b.p = 0` and `b.s = -1`. Among all weights that obey these rules, the code picks the ones with the smallest variance for the noise [covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix). To first order in a small pulse shift `t`, `apply_filter(A*(p - t*s), a, b)` gives `(A, A*t)`. Templates whose normalised Gram determinant is at most machine epsilon count as dependent. The work grows as `n^3`. The doc test uses `pulse = [1, 0]`, `slope = [0, 1]` and covariance diagonal `[1, 4]`: the variances are `(1, 4)`.

**How it fits:** Give the weights to [apply_filter](#apply_filter) or [apply_filter_u](#apply_filter_u). The idea is close to a [matched filter](https://en.wikipedia.org/wiki/Matched_filter).

### apply_filter

**In plain words:** Reads the height and the arrival time of a pulse from measured samples, with weights that you already have.

**Inputs:** `samples` (measured values, not empty, finite), `amplitude_weights` and `time_weights` (same length as `samples`, finite).

**Result:** A pair `(a.samples, b.samples)`. With weights from [optimal_filter](#optimal_filter) these are the amplitude and the amplitude times the time shift.

**It fails when:** an argument is not finite (`InvalidInput` with its name); `samples` is empty or a weight list has another length (`Length`); arithmetic overflows (`Overflow`).

**Method:** Two dot products of the samples with the weights.

**Sources:** Method: `docs/methods/pulse.md#apply_filter` No outside source is cited.

**More detail:** Both estimates are linear in the samples. To get the time shift, divide the second number by the first. The weights are treated as exact. The doc test uses the samples `[2.0, -0.5]` with simple weights and gets `(2.0, 0.5)`.

**How it fits:** Get the weights from [optimal_filter](#optimal_filter). [apply_filter_u](#apply_filter_u) adds uncertainties.

### apply_filter_u

**In plain words:** Reads the height and the time of a pulse like `apply_filter` and gives the uncertainty of each.

**Inputs:** the inputs of [apply_filter](#apply_filter), plus `std_dev` (one finite, non-negative value, or one for each sample).

**Result:** `((amplitude, amplitude_times_time), (amplitude_std, time_std))`. The values have the same bits as from [apply_filter](#apply_filter).

**It fails when:** as [apply_filter](#apply_filter), or when `std_dev` is invalid.

**Method:** Each variance is exactly `sum over j of (weight_j * std_dev_j)^2`.

**Sources:** Same method as `apply_filter`.

**More detail:** The sample errors are independent and the weights are exact. This is a diagonal noise rule. For a full covariance, use the variances that [optimal_filter](#optimal_filter) returns. The second uncertainty belongs to the second number, which is the amplitude times the time. The doc test gets `(2.0, 0.5)` with the uncertainties `(0.2, 0.2)`.

**How it fits:** See [apply_filter](#apply_filter) for the values and [optimal_filter](#optimal_filter) for the weights.

## Event shapes and jet images

### fox_wolfram

**In plain words:** Measures how the momenta of one collision event are spread in angle. Use it to tell a pencil-like event from a round one.

**Inputs:** `momenta` (a list of `[px, py, pz]` in one unit, for example GeV; not empty, finite, not all zero), `out` (from 1 to 65535 entries).

**Result:** `out[l]` is the normalised moment `H_l`, with no unit. `H_0` is 1. `H_1` is 0 when the momenta sum to 0.

**It fails when:** `momenta` or `out` is empty, or `out` has more than 65535 entries (`Length`); a momentum is not finite or all are 0 (`InvalidInput`). `out` is then unchanged.

**Method:** The direct sum over all pairs: `H_l = sum over i and j of |p_i| |p_j| P_l(cos angle(i, j)) / (sum of |p_i|)^2`.

**Sources:** Method: `docs/methods/fox_wolfram.md#fox_wolfram` Fox and Wolfram 1978, Observables for the Analysis of Event Shapes in e+e- Annihilation and Other Processes (formula, locator missing): nobody read it. Gap: published; the work was not read (read: none).

**More detail:** Each pair of particles adds a term that depends on the angle between them, through a [Legendre polynomial](https://en.wikipedia.org/wiki/Legendre_polynomials) `P_l`. A division by the squared total size makes the moments unit-free. Two particles that fly back to back give `H_0 = 1`, `H_1 = 0`, `H_2 = 1` (the doc test). The cost grows as the square of the number of particles.

**How it fits:** [fox_wolfram_u](#fox_wolfram_u) gives uncertainties. A [jet](https://en.wikipedia.org/wiki/Jet_(particle_physics)) image of the same event can be filtered with [jet_image_filter](#jet_image_filter).

### fox_wolfram_u

**In plain words:** Measures the angular spread of an event like `fox_wolfram` and gives an uncertainty for each moment.

**Inputs:** `momenta` as in [fox_wolfram](#fox_wolfram), `std_dev` (the standard uncertainty of each component `[px, py, pz]` of each momentum, or one item for all), `out`, `out_std_dev` (at least as long as `out`).

**Result:** `out` has the same bits as from [fox_wolfram](#fox_wolfram). `out_std_dev[l]` is the standard uncertainty of `H_l`.

**It fails when:** as [fox_wolfram](#fox_wolfram); `std_dev` has a wrong length or a negative or non-finite value; `out_std_dev` is shorter than `out`; an uncertainty is not finite (`Overflow`). Nothing is written then.

**Method:** First-order propagation: `sqrt(sum of (dH_l / dp_ia * std_dev_ia)^2)`, with the derivative of the total in the denominator included.

**Sources:** Same method as `fox_wolfram`.

**More detail:** The moments are not linear in the momenta, so the result is a first-order estimate for small errors. The errors of the components are independent. A momentum that is zero has no direction, so its derivative counts as 0. The cost is `O(n^2 l^2)` for `n` momenta and `l` moments. A `std_dev` of zeros gives zeros.

**How it fits:** See [fox_wolfram](#fox_wolfram) for the values.

### jet_image_filter

**In plain words:** Filters a small picture of a jet, a grid of energy pixels, with a kernel that you give. Use it to blur, sharpen or find edges.

**Inputs:** `image` (the pixels, stored by rows: `image[i * n_phi + j]`), `shape` (`[n_eta, n_phi]`, no size 0), `kernel` (finite), `kernel_shape` (odd sizes, no size 0), `out` (at least `n_eta * n_phi`), `scratch` (at least `n_phi` entries).

**Result:** `out` holds the filtered image: `out[i, j]` is the sum over `p, q` of `kernel[p, q] * image[i - (p - a/2), j - (q - b/2)]`, with `[a, b] = kernel_shape`.

**It fails when:** a size is 0, a kernel size is even or 0, or `image` or `kernel` is not finite (`InvalidInput`); `image` or `kernel` has a length that does not match its shape, or `out` or `scratch` is too short (`Length`); a result is not finite (`Overflow`). `out` is unchanged, except for `Overflow`.

**Method:** The direct sum, row by row.

**Sources:** Method: `docs/methods/image.md#jet_image_filter` No outside source is cited.

**More detail:** This is a two-dimensional [convolution](https://en.wikipedia.org/wiki/Convolution). The kernel centre is its middle entry. The second index is the azimuth [phi](https://en.wikipedia.org/wiki/Azimuth), which is an angle, so it wraps round. The first index is the [pseudorapidity](https://en.wikipedia.org/wiki/Pseudorapidity) eta, which does not wrap: pixels outside the image count as zero. In the doc test a kernel with 1 in the middle and 0 elsewhere copies the image.

**How it fits:** [jet_image_filter_u](#jet_image_filter_u) adds uncertainties. [smear_kernel](#smear_kernel) does the same sum for a one-dimensional curve. [fox_wolfram](#fox_wolfram) describes the whole event with a few numbers.

### jet_image_filter_u

**In plain words:** Filters a jet image like `jet_image_filter` and gives the uncertainty of each output pixel.

**Inputs:** `image`, then `std_dev` (one standard uncertainty for each pixel, in the order of `image`, or one for all pixels), then `shape`, `kernel`, `kernel_shape`, `out`, `out_std_dev` (at least as long as `out`) and `scratch`.

**Result:** `out` has the same bits as from [jet_image_filter](#jet_image_filter). `out_std_dev[i, j]` is the square root of the sum of `(kernel[p, q] * std_dev)^2` over the pixels that the filter reads.

**It fails when:** as [jet_image_filter](#jet_image_filter), or when `std_dev` has a wrong length or a negative or non-finite value, or `out_std_dev` is too short. `out` and `out_std_dev` are unchanged, except for `Overflow`.

**Method:** The exact variance of a linear filter with independent pixel errors.

**Sources:** Same method as `jet_image_filter`.

**More detail:** The kernel has no uncertainty. A `std_dev` of zeros gives zeros. In the doc test one row of three pixels of 1.0 has an uncertainty of 2.0 and the kernel is `[0.5, 0.5, 0.5]`; the first output is 1.5 and its uncertainty is `sqrt(3)` times 1.0, because three pixels with `0.5 * 2.0` add in quadrature.

**How it fits:** See [jet_image_filter](#jet_image_filter) for the values.

## Thrust, sphericity and event isotropy

All functions here take `momenta` as `[px, py, pz]` items in one unit (for example `GeV`). The results have no unit, except the isotropy (radians). Each function fails with `Length` for an empty `momenta` and with `InvalidInput` for a value that is not finite or for momenta that are all 0.

### thrust

**In plain words:** Tells how much of the momentum of an event lies along one axis.

**Inputs:** `momenta` (1 to 24 particles).

**Result:** A `Thrust` with `thrust` (1/2 to 1), `axis`, `major`, `major_axis`, `minor`, `minor_axis`.

**It fails when:** the input rules above break, or there are more than 24 particles.

**Method:** An exact search over all sign choices (`2^(n - 1)` signed sums, by a Gray code) of `|sum s_i p_i| / sum |p_i|`. The major repeats it for the momenta projected perpendicular to the axis.

**Sources:** Method: `docs/methods/event_shapes.md#thrust` No outside source is cited.

**Example:**
```rust
use ricemath_hep_spectral::thrust;
let t = thrust(&[[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]])?;
assert_eq!(t.thrust, 1.0);
# Ok::<(), ricemath_hep_spectral::Error>(())
```

### thrust_u

**In plain words:** The thrust and the standard uncertainty of its value.

**Inputs:** `momenta`, `std_dev` (one `[px, py, pz]` uncertainty for each momentum).

**Result:** `(Thrust, uncertainty of thrust)`. The value part has the same bits as `thrust`.

**It fails when:** as `thrust`; `std_dev` has another length, or a value that is negative or not finite.

**Method:** First derivative with the signs of the best axis fixed. No uncertainty for the major and minor: their axes change in jumps.

**Sources:** Same method as `thrust`.

**Example:**
```rust
use ricemath_hep_spectral::thrust_u;
let m = [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
let (t, std) = thrust_u(&m, &[[0.0; 3]; 2])?;
assert_eq!((t.thrust, std), (1.0, 0.0));
# Ok::<(), ricemath_hep_spectral::Error>(())
```

### sphericity

**In plain words:** Tells how round an event is, from its momentum tensor.

**Inputs:** `momenta`.

**Result:** A `Sphericity` with `sphericity` (0 to 1), `aplanarity` (0 to 1/2) and the three `eigenvalues`.

**It fails when:** the input rules above break.

**Method:** The eigenvalues of `sum p_a p_b / sum |p|^2` by Jacobi rotations.

**Sources:** Method: `docs/methods/event_shapes.md#sphericity` No outside source is cited.

**Example:**
```rust
use ricemath_hep_spectral::sphericity;
let s = sphericity(&[[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]])?;
assert_eq!(s.sphericity, 0.0);
# Ok::<(), ricemath_hep_spectral::Error>(())
```

### sphericity_u

**In plain words:** The sphericity and the aplanarity with their standard uncertainties.

**Inputs:** `momenta`, `std_dev`.

**Result:** `(Sphericity, [uncertainty of sphericity, uncertainty of aplanarity])`.

**It fails when:** as `sphericity`; `std_dev` is wrong as in `thrust_u`.

**Method:** First derivative of the eigenvalues. Not valid where two eigenvalues are equal.

**Sources:** Same method as `sphericity`.

**Example:**
```rust
use ricemath_hep_spectral::sphericity_u;
let m = [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
let (s, std) = sphericity_u(&m, &[[0.0; 3]; 2])?;
assert_eq!((s.sphericity, std), (0.0, [0.0, 0.0]));
# Ok::<(), ricemath_hep_spectral::Error>(())
```

### linear_tensor

**In plain words:** The C and D parameters of the linear momentum tensor.

**Inputs:** `momenta`.

**Result:** A `LinearTensor` with `c`, `d` and the three `eigenvalues` (their sum is 1).

**It fails when:** the input rules above break.

**Method:** The eigenvalues of `sum p_a p_b / |p| / sum |p|`; `C = 3 (m1 m2 + m1 m3 + m2 m3)`, `D = 27 m1 m2 m3`.

**Sources:** Method: `docs/methods/event_shapes.md#linear_tensor` No outside source is cited.

**Example:**
```rust
use ricemath_hep_spectral::linear_tensor;
let t = linear_tensor(&[[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]])?;
assert_eq!((t.c, t.d), (0.0, 0.0));
# Ok::<(), ricemath_hep_spectral::Error>(())
```

### linear_tensor_u

**In plain words:** C and D with their standard uncertainties.

**Inputs:** `momenta`, `std_dev`.

**Result:** `(LinearTensor, [uncertainty of C, uncertainty of D])`.

**It fails when:** as `linear_tensor`; `std_dev` is wrong as in `thrust_u`.

**Method:** First derivative of the eigenvalues, combined with the derivatives of C and D. Not valid where two eigenvalues are equal.

**Sources:** Same method as `linear_tensor`.

**Example:**
```rust
use ricemath_hep_spectral::linear_tensor_u;
let m = [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
let (t, std) = linear_tensor_u(&m, &[[0.0; 3]; 2])?;
assert_eq!((t.c, std), (0.0, [0.0, 0.0]));
# Ok::<(), ricemath_hep_spectral::Error>(())
```

### event_isotropy_work_len

**In plain words:** The length of the `work` slice for `event_isotropy`.

**Inputs:** `particles`, the number of momenta.

**Result:** `2 * particles`.

**It fails when:** never.

**Example:**
```rust
use ricemath_hep_spectral::event_isotropy_work_len;
assert_eq!(event_isotropy_work_len(5), 10);
```

### event_isotropy

**In plain words:** Tells how evenly the transverse momentum of an event spreads around the beam. 0 is even.

**Inputs:** `momenta`; `ring_points` (1 to 65536); `metric` (`RingMetric::default()`, the arc length, is the plain choice); `work` (at least `event_isotropy_work_len(momenta.len())` items).

**Result:** The Wasserstein-1 distance in radians between the event (weights `pT / sum pT` at the angles of the particles) and a ring of `ring_points` equal weights at the angles `2 pi k / ring_points`.

**It fails when:** the input rules above break, all transverse momenta are 0, `ring_points` is out of range, or `work` is too short (`Length`).

**Method:** The distance on a circle equals the least value over `c` of the integral of `|F - G - c|`, with `F` and `G` the cumulative weights along the angle. A 60-step search finds `c`. The isotropy on the full sphere is not in this function. No uncertainty version: the result depends on the median of a step function, which has no useful first-order rule.

**Sources:** Method: `docs/methods/event_shapes.md#event_isotropy` No outside source is cited.

**Example:**
```rust
use ricemath_hep_spectral::{event_isotropy, RingMetric};
let m = [[10.0, 0.0, 0.0], [-10.0, 0.0, 0.0]];
let mut work = [0.0; 4];
let d = event_isotropy(&m, 4, RingMetric::default(), &mut work)?;
assert!((d - core::f64::consts::PI / 4.0).abs() < 1e-12);
# Ok::<(), ricemath_hep_spectral::Error>(())
```

### Event shapes in other languages

Every language of the library has `thrust`, `sphericity`, `linear_tensor`, `event_isotropy`, their `_u` forms (not `event_isotropy`) and `event_isotropy_work_len`. Call the plain form first; add `std_dev` (one `[px, py, pz]` item for each momentum) when you need the uncertainty. The `_f32` forms exist in C, C#, Perl and MATLAB (a single input calls them).

| Language | Names | Result of `thrust` |
|---|---|---|
| C | `rm_hepspectral_thrust`, `rm_hepspectral_sphericity`, `rm_hepspectral_linear_tensor`, `rm_hepspectral_event_isotropy` | `out`: 12 numbers |
| C# | `HepSpectral.Thrust`, `Sphericity`, `LinearTensor`, `EventIsotropy` | `ThrustResult` |
| Java | `HepSpectral.thrust`, `sphericity`, `linearTensor`, `eventIsotropy` | result object |
| Python | `thrust`, `sphericity`, `linear_tensor`, `event_isotropy` | list of 12 numbers |
| Perl | `thrust`, `sphericity`, `linear_tensor`, `event_isotropy` | `out` array of 12 numbers |
| MATLAB, Octave | `ricemath.hepspectral.thrust` and the same names | column of 12 numbers |
| R | `thrust`, `sphericity`, `linear_tensor`, `event_isotropy` | vector of 12 numbers |
| Fortran | `hs_thrust`, `hs_sphericity`, `hs_linear_tensor`, `hs_event_isotropy` | `out(12)` |
| COBOL | `hs_thrust`, `hs_sphericity`, `hs_linear_tensor`, `hs_event_isotropy` | table of 12 `COMP-2` |
| Excel | `HEPSPECTRAL.THRUST`, `SPHERICITY`, `LINEAR_TENSOR`, `EVENT_ISOTROPY` | one row of 12 numbers |

The 12 numbers of `thrust` are the thrust, its axis (3), the major, its axis (3), the minor and its axis (3). `sphericity` and `linear_tensor` give 5 numbers: two shape values and 3 eigenvalues. `sphericity_u` and `linear_tensor_u` add 2 uncertainties; `thrust_u` adds 1. The same rules and errors apply as in Rust: an empty event, a value that is not finite, or more than 24 particles for the thrust, is an error in each language. Each language page lists the exact call.

**Example** (Python; the other languages give the same values):
```python
from pyrmathhepspectral import thrust, sphericity, event_isotropy_work_len
moms = [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]]
print("thrust =", thrust(moms)[0])
print("sphericity =", sphericity(moms)[0])
print("event_isotropy_work_len(2) =", event_isotropy_work_len(2))
```
<!-- expected output of the event shape example -->
```text
thrust = 1.0
sphericity = 0.0
event_isotropy_work_len(2) = 4
```

### In Rust, Go, Ada, WebAssembly and Excel

Rust, Go, Ada, WebAssembly (JavaScript) and the Excel add-in have these functions now. The JavaScript names are `thrust`, `sphericity`, `linearTensor`, `eventIsotropy`, `eventIsotropyWorkLen` and the `U` forms (see the [WebAssembly page](../../wasm/js/README.md)); a result with several values is an object. The Go names are `ComputeThrust`, `ComputeThrustU`, `ComputeSphericity`, `ComputeSphericityU`, `ComputeLinearTensor`, `ComputeLinearTensorU`, `EventIsotropyWorkLen` and `EventIsotropy`. A result with several values is a Go struct. The [Go page](../go.md) has the inputs and an example that the tests check. The Ada names are `Thrust`, `Thrust_U`, `Sphericity`, `Sphericity_U`, `Linear_Tensor`, `Linear_Tensor_U`, `Event_Isotropy_Work_Len` and `Event_Isotropy`, in the package `Ricemath_Hep_Spectral.Event_Shapes`; a result with several values is an Ada record, and an error is an `Error_Value` (see the [Ada page](../ada.md)). The Excel names are `HEPSPECTRAL.THRUST`, `THRUST_U`, `SPHERICITY`, `SPHERICITY_U`, `LINEAR_TENSOR`, `LINEAR_TENSOR_U`, `EVENT_ISOTROPY_WORK_LEN` and `EVENT_ISOTROPY`; a result with several values is one row of cells (see the [Excel page](../excel.md)).

## Beam tune and transverse momentum

### beam_tune

**In plain words:** Finds how many oscillations per turn a beam makes, from its position on many turns. Use it to measure the tune of a ring.

**Inputs:** `turns` (position readings, one for each turn; at least 4, finite, not all zero), `work` (at least `turns.len()` entries).

**Result:** The tune, in oscillations per turn, from 0 to 0.5.

**It fails when:** `turns` has fewer than four samples, a sample is not finite, all samples are zero, the windowed signal is zero or the length is above `u32` (`InvalidInput` naming `turns`); `work` is too short (name `work`).

**Method:** The largest [Hann-windowed](https://en.wikipedia.org/wiki/Hann_function) Fourier line, found on a half-bin grid and then refined by a safeguarded [Newton](https://en.wikipedia.org/wiki/Newton%27s_method) search.

**Sources:** Method: `docs/methods/tune.md#beam_tune` Laskar 1990, The chaotic motion of the solar system: a numerical estimate of the size of the chaotic zones (formula, locator missing): nobody read it. Gap: published; the work was not read (read: none).

**More detail:** The tune is the [frequency](https://en.wikipedia.org/wiki/Fourier_transform) with the largest power in the readings. The window fades the ends of the data. No mean is removed, so a dominant constant offset can return 0. Nearby lines that the data cannot separate can move the peak. This is a peak estimate, not a fit of single modes. The work takes `O(n^2)` operations. The doc test uses 64 readings of a cosine with a tune of 0.25 and finds it within 1e-6.

**How it fits:** [beam_tune_u](#beam_tune_u) adds an uncertainty. For another function that works on a series of samples in time, see [wiener_deconvolve](#wiener_deconvolve).

### beam_tune_u

**In plain words:** Finds the beam tune like `beam_tune` and gives its uncertainty. Use it when each turn reading has an error.

**Inputs:** `turns`, `std_dev` (one finite, non-negative value, or one for each turn), `work`.

**Result:** A pair `(tune, uncertainty)`. The tune has the same bits as from [beam_tune](#beam_tune).

**It fails when:** as [beam_tune](#beam_tune), when `std_dev` is invalid, or on overflow. A peak on the boundary, or without negative curvature, names `turns`.

**Method:** The derivative of the peak: `df/dx_j = -(d²P/df dx_j) / (d²P/df²)`, where `P` is the windowed power.

**Sources:** Same method as `beam_tune`.

**More detail:** The variance is the sum of the squared derivatives times the sample variances. The sample errors are independent. The estimate is local: it assumes an isolated peak and small errors, and it does not cover a change of the largest line. Zero errors give zero uncertainty.

**How it fits:** See [beam_tune](#beam_tune) for the value.

### transverse_momentum

**In plain words:** Computes the integral that turns a function of impact distance into a function of transverse momentum, with an error estimate.

**Inputs:** `f` (a closure of `b`; it must return finite values and fall off fast enough), `q` (finite and above 0), `step` (finite and above 0), `terms` (a positive number that fits `u32`).

**Result:** An `Inverted`: the integral `integral from 0 to infinity of b f(b) J_0(q b) db` and an error estimate.

**It fails when:** `q`, `step`, `terms` or `f` breaks its rule (`InvalidInput` with the name); a result does not fit (`Overflow`). The caller data are not changed.

**Method:** Ogata's double exponential rule for the order-zero [Hankel transform](https://en.wikipedia.org/wiki/Hankel_transform).

**Sources:** Method: `docs/methods/transverse.md#transverse_momentum` Ogata 2005, Numerical integration formulas based on the Bessel functions (formula, locator missing): nobody read it. Gap: published; the work was not read (read: none).

**More detail:** The kernel `J_0` is a [Bessel function](https://en.wikipedia.org/wiki/Bessel_function). The code runs two sums, one with `step` and one with `step / 2`, each with at most `terms` nodes, and returns the finer. The error estimate adds the gap between them, the absolute last eight terms and a rounding term. This is not a bound for any callback: check convergence with a smaller `step` and more `terms`. The work is in `f64`. The doc test integrates `exp(-b^2/2)` with `q = 1`, `step = 0.001` and `terms = 4096`, and gets `exp(-1/2)` within 1e-9.

**How it fits:** It returns an `Inverted`, like [density_at](#density_at) and [distribution_at](#distribution_at). It does not need a buffer.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
