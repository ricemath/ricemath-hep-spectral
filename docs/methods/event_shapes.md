# Methods: event_shapes

## event_isotropy_work_len

What it calculates: the `work` length of `event_isotropy`.

Equation: `2 * particles`.

Steps: multiply, with an overflow check.

Range and errors: `Overflow` when the product does not fit.

Definition: twice the particle count, as the code stores one angle and one weight for each particle.

## thrust

What it calculates: thrust `T`, its axis, and the major and minor.

Equation: `T = max over n of sum |p_i . n| / sum |p_i|`. The major is the same maximum for axes perpendicular to the thrust axis; the minor uses the third axis.

Steps: for the best sign choice the axis is `sum s_i p_i`; search all `2^(n - 1)` sign choices with a Gray code; normalise; repeat on the momenta projected perpendicular to the axis for the major.

Range and errors: at most 24 particles (`MAX_THRUST_PARTICLES`). Thrust in 1/2 to 1; major and minor in 0 to 1.

Definition: thrust, major and minor are defined by the maximum above. The Gray-code search is an exact way to find it.

## sphericity

What it calculates: sphericity and aplanarity.

Equation: `S_ab = sum p_a p_b / sum |p|^2` with eigenvalues `l1 >= l2 >= l3`; sphericity `3 (l2 + l3) / 2`; aplanarity `3 l3 / 2`.

Steps: form the symmetric tensor; find the eigenvalues by Jacobi rotations; sort; combine.

Range and errors: as named in the doc comment of the function.

Definition: both numbers are defined by the formulas above.

## linear_tensor

What it calculates: the C and D parameters from the linear momentum tensor.

Equation: `Theta_ab = sum p_a p_b / |p| / sum |p|` with eigenvalues `m1 >= m2 >= m3`; `C = 3 (m1 m2 + m1 m3 + m2 m3)`; `D = 27 m1 m2 m3`.

Steps: as `sphericity`, with the weight `1/|p|`; a zero momentum has no weight.

Range and errors: as named in the doc comment of the function.

Definition: C and D are defined by the formulas above.

## event_isotropy

What it calculates: the distance on a circle between the transverse-momentum flow of an event and an even ring.

Equation: `phi_i = atan2(py, px)` with weights `pT_i / sum pT`, against `ring_points` points at angles `2 pi k / ring_points` with weight `1 / ring_points`. The distance is the minimum over `c` of the integral of `|F - G - c|`, with `F` and `G` the cumulative weights along the angle.

Steps: take each angle in `[0, 2 pi)` and each weight `pT / max pT`, skipping a particle with no transverse momentum; keep them sorted by angle (insertion) in `work` and divide the weights by their sum; bisect 60 times on `c` in `[-1, 1]`, moving the lower bound when the total arc length where `F - G` is below the trial value is less than `pi` (half of the circle); then integrate `|F - G - c|`.

Range and errors: result in radians, 0 for an even event; `pi / 2` for one particle on a very fine ring. `ring_points` is 1 to 65536; `pz` is not used; a particle with `px = py = 0` has no weight. `work` content is not kept.

Definition: the distance is defined by the minimum above. The 60-step search finds it.
