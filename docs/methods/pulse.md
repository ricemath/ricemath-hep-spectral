# Methods: pulse

## optimal_filter

What it calculates: the weights that estimate the amplitude and the arrival time of a pulse in correlated noise, and the variances of the two estimates.

Equation: constraints `a.p = 1`, `a.s = 0`, `b.p = 0`, `b.s = -1` for the pulse `p` and its slope `s`; the weights minimise the variance with the covariance `C`. The result is `(a.C.a, b.C.b)`.

Steps: Cholesky factorisation of `C`; solve for `C^-1 p` and `C^-1 s`; solve the two by two constraint system; form the weights; compute the two variances.

Range and errors: `C` symmetric positive definite with `n*n` entries in row order; `work` has `n*n + 2*n` entries; all slices have the same nonzero length. Cost O(n^3). Templates and covariance are treated as exact.

Source: Gatti and Manfredi 1986 and Cleland and Stern 1994 (keys gatti1986, cleland1994). Nobody read these works here; the function stays in the gap list.

## apply_filter

What it calculates: the amplitude and the time of a pulse from samples and a pair of weights.

Equation: `amplitude = a . samples` and `time = b . samples`.

Steps: two dot products in a fixed order.

Range and errors: the slices have the same nonzero length; values finite.

Definition: the result is the pair of dot products above.
