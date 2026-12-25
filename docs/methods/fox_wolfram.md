# Methods: fox_wolfram

## fox_wolfram

What it calculates: the normalised Fox-Wolfram moments `H_0, H_1, ...` of the momenta of one event.

Equation: `H_l = sum over i and j of |p_i| |p_j| P_l(cos angle(i, j)) / (sum of |p_i|)^2`, with `P_l` the Legendre polynomial.

Steps: for each pair of momenta compute the cosine of the angle; evaluate the Legendre polynomials by recursion; add the weighted terms; divide by the squared total.

Range and errors: momenta `[px, py, pz]` in one unit; the result has no unit. `H_0` is 1; `H_1` is 0 when the momenta sum to 0. `momenta` and `out` are not empty, `out` has at most 65535 items, every momentum is finite and not all are 0.

Source: the formula is published in Fox and Wolfram 1978 (key fox1978; the data were checked in the Crossref register on 2026-12-25). Nobody read the paper for this repository, so the function stays in the gap list.
