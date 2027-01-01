# Methods: energy_loss

Each section says what the function calculates, its equation, the steps of the code, its range and errors, and the source. The `_u` forms are same-as entries.

## langaus_pdf

What it calculates: the density of a Landau law with Gaussian resolution, `location + width * Landau + sigma * Normal(0, 1)`.

Equation: the characteristic function for `t > 0` is `exp(-pi t / 2 - i t ln t)` for the standard Landau law, times `exp(-(sigma t)^2 / 2)` for the Gauss part; the density is the inverse transform.

Steps: scale `x` by location and width; evaluate the inverse transform by contour quadrature; return the density per unit of `x`.

Range and errors: `x` and `location` finite; `width` finite and positive; `sigma` finite and not negative. Measured relative error below 7e-14 in f64 for the tested points. `Overflow` when a value does not fit.

Source: the formula is published in Landau 1944 and Koelbig and Schorr 1984 (register keys landau1944, koelbig1984). Nobody read these works for this repository, so the function stays in the gap list.

## langaus_cdf

What it calculates: the distribution function of the same law.

Equation: the integral of the density from minus infinity to `x`.

Steps: the same contour quadrature as the density, applied to the distribution integral.

Range and errors: as `langaus_pdf`.

Source: as `langaus_pdf`; stays in the gap list.

## langaus_mode

What it calculates: the most probable value of the law (the location is not the mode).

Equation: the zero of the derivative of the density.

Steps: with `s = sigma / width`, bisect 48 times on the standard variable in `[-1, 2 + 2 ln(1 + s)]`, keeping the upper half when the derivative of the standard density is positive; the mode is `location + width * (lo + hi) / 2`.

Range and errors: as `langaus_pdf`; `Overflow` when `sigma / width` or the result does not fit.

Source: Landau 1944 for the law (not read); stays in the gap list.

## langaus_mode_u

What it calculates: the mode and its first-order standard uncertainty for independent parameter errors.

Equation: write the mode as `location + width * m(sigma / width)`. With `s = sigma / width`, the three slopes are `1`, `m(s) - s * m'(s)` and `m'(s)`. Add the squared products of each slope and its standard deviation, then take the square root.

Steps: call `langaus_mode` for the value. Estimate `m'(s)` from the mode search with a central difference. Use a one-sided difference at zero resolution. Combine the three error terms with `hypot`.

Range and errors: as `langaus_mode`. Each standard deviation must be finite and not negative. Zero errors give zero uncertainty. Return `Overflow` if the uncertainty does not fit.

Source: same method as `langaus_mode`; stays in the gap list.
