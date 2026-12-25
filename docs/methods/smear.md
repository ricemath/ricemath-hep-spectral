# Methods: smear

Each section says what the function calculates, its equation, the steps of the code, its range and errors, and where the method comes from. The `_u` forms are in `docs/bibliography/functions.toml` as same-as.

## smear_scratch_len

What it calculates: the length of the `scratch` buffer of `smear` and `smear_u`.

Equation: `L = 2^ceil(log2(n + 16 * resolution / step))`, and the result is `4 * L`.

Steps: check `step` and `resolution`; add the padding `16 * resolution / step` (8 sigma on each side) to `n`; round up to a power of two; multiply by 4.

Range and errors: `InvalidInput` when `step` is not finite and positive or `resolution` is negative or not finite. `Overflow` above 2^30 points.

Definition: the result is the number of f64-sized slots that `smear` uses (four arrays of the padded length). It is a count, not a physical quantity.

## smear_kernel_scratch_len

What it calculates: the length of the `scratch` buffer of `smear_kernel` and `smear_kernel_u`.

Equation: `L = 2^ceil(log2(n + kernel_len - 1))`, and the result is `4 * L`.

Steps: add the sample count and the kernel length; round up to a power of two; multiply by 4.

Range and errors: `Overflow` above 2^30 points; `Length` for an empty kernel or an even kernel length where the code requires odd.

Definition: the result is a count of slots; the padded length holds the full linear convolution.

## smear

What it calculates: a density on a regular grid after a Gaussian detector resolution.

Equation: `out = density * N(0, sigma)` with `sigma = resolution`, a convolution on the grid. In the Fourier domain: `Y_k = X_k * exp(-(k sigma)^2 / 2)`, with `k` the angular frequency in units of the grid.

Steps: copy `density` into a zero-padded buffer of the padded length (at least 8 sigma on each side); transform with the private FFT; multiply each line by the Gauss factor; transform back; copy the first `n` samples to `out`.

Range and errors: weight that leaves the grid is lost. Use `resolution` of at least 2 steps, or a small ripple from the Nyquist cut remains. Errors as `smear_scratch_len`, and `Length` for an empty `density` or short `out` or `scratch`; `out` is then unchanged.

Derivation: start from two equations. (1) The convolution theorem: the Fourier transform of `f * g` is the product of the transforms. (2) The Fourier transform of the normal density with standard deviation sigma is `exp(-(sigma k)^2 / 2)`, because `integral exp(-x^2 / (2 sigma^2)) exp(-i k x) dx / (sigma sqrt(2 pi)) = exp(-sigma^2 k^2 / 2)` by completing the square. A detector error that is Gaussian and independent of the value turns the density into the convolution with that normal density; (1) and (2) give the multiplication of the spectrum above. The discrete form is exact for a periodic grid, and the padding makes the wrapped part negligible.

## smear_kernel

What it calculates: a density on a grid after a convolution with a kernel that the caller gives.

Equation: `out[i] = sum over j of kernel[c + i - j] * density[j]`, with `c` the middle index of the kernel (odd length).

Steps: zero-pad `density` and `kernel` to the padded length; FFT both; multiply the spectra; transform back; copy the first `n` samples.

Range and errors: odd kernel length; finite values; weight that leaves the grid is lost. `Length` and `InvalidInput` name the argument.

Definition: the function is the discrete linear convolution, written above. The FFT is the way to compute it, not part of the definition.
