# PLAN: ricemath-hep-spectral

Status: implemented. All planned functions are in `src/`, with fixtures, specs and the gate. Nothing is published yet. The root manifest has no `publish = false`; the release rows publish it (`docs/release-first.md`). The `capi/`, `wasm/` and `python/native/` manifests say `publish = false`.

Spectral recipes for particle physics for f32 and f64: resolution smearing, Landau with Gauss, pileup energy, inversion of characteristic functions, waveform deconvolution, optimal filters, event shapes, jet images and beam tune, with uncertainties. no_std, no allocation, bit-identical on every platform through libm.

## Functions

- `fox_wolfram`: fox_wolfram(momenta, out) (seed)
- `event_shapes`: thrust(momenta) -> Thrust, sphericity(momenta) -> Sphericity, linear_tensor(momenta) -> LinearTensor, their `_u` forms, event_isotropy(momenta, ring_points, metric, work) -> T
- `smear`: smear(density, step, resolution, out, scratch), smear_kernel(density, kernel, out, scratch), smear_u
- `energy_loss`: Langaus { location, width, sigma }, langaus_pdf(x, parameters) -> T, langaus_cdf(x, parameters) -> T, langaus_pdf_u(x, parameters, std_dev: Langaus) -> (T, T), langaus_cdf_u
- `pileup`: compound_poisson(mean, single: &[T], out, scratch), compound_poisson_panjer(mean, single, out), compound_poisson_u (std_dev of the mean and of each probability)
- `inversion`: Inverted { value, error }, density_at(phi: impl Fn(T) -> (T, T), x, limits), distribution_at(phi, x, limits)
- `waveform`: wiener_deconvolve(data, response, noise_power, signal_power, out, scratch), wiener_deconvolve_u
- `pulse`: optimal_filter(pulse, slope, covariance, amplitude_weights, time_weights, work) -> (T, T) (the variances), apply_filter(samples, amplitude_weights, time_weights) -> (T, T)
- `image`: jet_image_filter(image, shape: [usize; 2], kernel, kernel_shape: [usize; 2], out, scratch), jet_image_filter_u, fox_wolfram_u(momenta, std_dev: &[[T; 3]], out, out_std_dev)
- `transverse`: transverse_momentum(f: impl Fn(T) -> T, q, step, terms) -> Inverted
- `tune`: beam_tune(turns: &[T], work) -> T, beam_tune_u

Signatures are the short form: a function that can fail gives `Result<_, Error>`, `out` and `work` or
`scratch` are slices of the caller, and a float function is generic over the sealed trait `Float`.

## Limits of the scope

The plan builds the recipes on convolution, FFTLog, NUFFT and SHT libraries. Here each recipe has a private implementation or a direct method: Fox-Wolfram moments are the direct sum over pairs, the transverse-momentum integral uses Ogata's rule, and the convolutions use a private FFT. Each library has its own private FFT: no library of this family depends on another. Event isotropy of the transverse momenta is in: the distance to an even ring has a closed form on a circle. The isotropy on the full sphere is not in 0.1: it needs a solver for optimal transport. No adapter for awkward arrays: a batch is a list with offsets, which such arrays can give. No fit program.

## Design

- `no_std` with no allocation: the caller gives each buffer. No `unsafe`. Dependency: `libm` for each elementary function, so results have the same bits on every platform.
- An error names the argument and the rule. A function that returns an error leaves `out` unchanged where
  that costs nothing, and its doc comment says so.
- No function panics for any input. Integer results that do not fit give `Error::Overflow`.

## Uncertainty

Uncertainty parameters (the same rule in every ricemath transform library):
- Each function `f` that takes measured samples gets a second function `f_u` in Rust, C, Go and other languages with no optional arguments. In Python, JavaScript, R, MATLAB and Perl the function `f` takes the optional argument `std_dev` (JavaScript `stdDev`) and then also returns the uncertainty of each output.
- `std_dev` holds one standard uncertainty for each sample, in the unit of the sample, or one value for all samples. Each value is finite and not negative; otherwise an input error names `std_dev`. For complex samples there is one value for the real part and one for the imaginary part. The errors of two samples are independent; the documents say so.
- For a complex output y the result is three numbers for each output: the variance of Re y, the variance of Im y, and their covariance. For a real output it is the standard uncertainty. A helper gives the standard uncertainty of the amplitude and the phase from the three numbers; at an output that is zero within its uncertainty it returns an error or a flag, not a number.
- For a linear transform y = A x these variances are exact, not an approximation: var(y_k) = sum over j of (A_kj std_dev_j)^2. Where a fast method exists (the squares of a Fourier kernel are a transform at twice the frequency), use it, and test it against the direct sum. For a function that is not linear use the first derivative, say so in the document, and test the result against a Monte Carlo run with a fixed seed.
- The value part of `f_u` has the same bits as `f`. A `std_dev` of zeros gives an uncertainty of zero.

## Conventions and measurements

Measure and report in docs/, not as a pass condition: the time of one Landau-Gauss density against numeric integration at the same error (the plan asked for 10 times faster).

## Fixtures

`tests/fixtures/values.tsv` has the columns function, args, error, value, scale. Arguments have a semicolon
between them, list items a comma, and lists of lists a vertical bar. The generator uses mpmath for the characteristic functions and the event shapes, sums of the definitions for pileup and images, and numpy or mpmath linear algebra for the filters.

## Rows

1. `HEPSPECTRAL-RESOLUTION-SMEARING`: a density on a grid after the detector resolution, with uncertainties
2. `HEPSPECTRAL-LANDAU-WITH-GAUSS`: Landau density with Gauss resolution: density, distribution and uncertainties of the parameters
3. `HEPSPECTRAL-PILEUP-ENERGY`: the energy of a random number of deposits (compound Poisson)
4. `HEPSPECTRAL-CHARACTERISTIC-FUNCTION-INVERSION`: density and distribution from a characteristic function with an error value
5. `HEPSPECTRAL-WAVEFORMS-AND-OPTIMAL-FILTER`: deconvolution of detector waveforms, and filters for the amplitude and the time of a pulse
6. `HEPSPECTRAL-JET-IMAGES-AND-EVENT-SHAPE-ERRORS`: filters for jet images, and the uncertainty of the Fox-Wolfram moments
7. `HEPSPECTRAL-TRANSVERSE-MOMENTUM-AND-BEAM-TUNE`: the Bessel integral of transverse-momentum physics, and the tune of a beam
8. The C library in `capi/`, then the wasm package in `wasm/`, then the Python package in `python/`.
