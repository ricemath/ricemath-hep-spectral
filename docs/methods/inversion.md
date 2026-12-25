# Methods: inversion

Each section says what the function calculates, its equation, the steps of the code, its range and errors, and the source.

## density_at

What it calculates: the density at `x` of a law that is given by its characteristic function, with an error value.

Equation: `f(x) = 1/pi * integral from 0 to infinity of Re(exp(-i t x) phi(t)) dt`.

Steps: cut the integral into panels of at most `6/|x|` width; run a 16-point Gauss-Legendre rule on each panel; the panel error is the gap between the rule on the whole panel and on its two halves; stop at `max_panels` or `t_max` or when the tail estimate is small; the error value has a safety factor of 2.

Range and errors: `phi(t)` gives `(Re, Im)` for `t >= 0`, finite; `x` finite. The tail estimate assumes that `|phi|` falls like a power or faster.

Source: the Gil-Pelaez formula, key gilpelaez1951. Not read; stays in the gap list.

## distribution_at

What it calculates: the distribution function at `x`, with an error value.

Equation: `F(x) = 1/2 - 1/pi * integral from 0 to infinity of Im(exp(-i t x) phi(t)) / t dt`.

Steps: as `density_at`, with the integrand above.

Range and errors: as `density_at`.

Source: Gil-Pelaez 1951 (not read); stays in the gap list.
