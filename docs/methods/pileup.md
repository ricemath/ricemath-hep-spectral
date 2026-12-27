# Methods: pileup

Each section says what the function calculates, its equation, the steps of the code, its range and errors, and the source.

## compound_poisson_scratch_len

What it calculates: the length of the `scratch` buffer of `compound_poisson`.

Equation: the smallest power of two that is at least `4 * max(n, single_len)`; the result is that length.

Steps: start at 1 and double until the bound is reached; stop with `Overflow` when the padded grid would have more than 2^30 points.

Range and errors: `Overflow` as above.

Definition: a count of slots, defined by the line above.

## compound_poisson

What it calculates: the probabilities of the total energy of a Poisson number of independent deposits.

Equation: the transform of the total is `exp(mean (phi - 1))`, with `phi` the transform of `single`.

Steps: zero-pad `single` to the padded length; tilt it with `exp(-8 k / m)`; FFT; apply `exp(mean (phi - 1))`; inverse FFT; remove the tilt; copy to `out`.

Range and errors: `mean` finite and not negative; `single` not empty, finite and not negative. The wrapped part is at most `exp(-8)` times the probability above the padded length.

Source: Panjer 1981 (key panjer1981) for the family of compound distributions. Not read; stays in the gap list.

## compound_poisson_panjer

What it calculates: the same probabilities by recursion.

Equation: `g_0 = exp(mean (p_0 - 1))` and `g_k = (mean / k) * sum over j of j p_j g_(k-j)`.

Steps: compute `g_0`; return `Overflow` if it is zero. Then set `out[0]`. For each `k` up to the output length sum the products; store `g_k`.

Range and errors: for `p_0 < 1`, the largest supported mean is the largest value for which `exp(mean * (p_0 - 1))` is nonzero in the float type. A larger mean returns `Overflow` and leaves `out` unchanged. Nonzero subnormal starts are accepted. Use `compound_poisson` when the start rounds to zero.

Source: Panjer 1981 (not read); stays in the gap list.
