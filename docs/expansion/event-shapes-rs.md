# Event shapes in Rust: note for the other languages

Module `src/event_shapes/mod.rs`. Method: `read: none`, `locator: missing`. Each rule follows from the definition of the shape; no paper and no other library was read. No fitted constant is used.

`T` is `f32` or `f64`. `momenta: &[[T; 3]]` holds `[px, py, pz]` in one unit. Each result is scale free, except the isotropy (radians). `Error` is the crate error.

## New signatures

```rust
pub const MAX_THRUST_PARTICLES: usize = 24;
pub const MAX_RING_POINTS: usize = 65536;

pub struct Thrust<T> { pub thrust: T, pub axis: [T; 3], pub major: T, pub major_axis: [T; 3], pub minor: T, pub minor_axis: [T; 3] }
pub struct Sphericity<T> { pub sphericity: T, pub aplanarity: T, pub eigenvalues: [T; 3] }
pub struct LinearTensor<T> { pub c: T, pub d: T, pub eigenvalues: [T; 3] }
#[non_exhaustive] pub enum RingMetric { Arc }   // Default: Arc

pub fn thrust<T: Float>(momenta: &[[T; 3]]) -> Result<Thrust<T>, Error>;
pub fn thrust_u<T: Float>(momenta: &[[T; 3]], std_dev: &[[T; 3]]) -> Result<(Thrust<T>, T), Error>;
pub fn sphericity<T: Float>(momenta: &[[T; 3]]) -> Result<Sphericity<T>, Error>;
pub fn sphericity_u<T: Float>(momenta: &[[T; 3]], std_dev: &[[T; 3]]) -> Result<(Sphericity<T>, [T; 2]), Error>;
pub fn linear_tensor<T: Float>(momenta: &[[T; 3]]) -> Result<LinearTensor<T>, Error>;
pub fn linear_tensor_u<T: Float>(momenta: &[[T; 3]], std_dev: &[[T; 3]]) -> Result<(LinearTensor<T>, [T; 2]), Error>;
pub fn event_isotropy_work_len(particles: usize) -> usize;   // 2 * particles
pub fn event_isotropy<T: Float>(momenta: &[[T; 3]], ring_points: usize, metric: RingMetric, work: &mut [T]) -> Result<T, Error>;
```

`_u` results: `thrust_u` gives the uncertainty of the thrust; `sphericity_u` gives `[sphericity, aplanarity]`; `linear_tensor_u` gives `[C, D]`. `std_dev` has one `[px, py, pz]` item for each momentum (no broadcast of one item). The value part has the same bits as the plain function.

## Rules

- Thrust: exact search over all sign choices with a Gray code, at most 24 particles (`2^23` steps). More particles give `InvalidInput` for `momenta`. The thrust major repeats the search for the momenta projected perpendicular to the axis. For two opposite particles the major axis is any unit vector perpendicular to the axis.
- Sphericity and aplanarity: `3 (l2 + l3) / 2` and `3 l3 / 2` of the eigenvalues of `sum p_a p_b / sum |p|^2`. C and D: `3 (m1 m2 + m1 m3 + m2 m3)` and `27 m1 m2 m3` for `sum p_a p_b / |p| / sum |p|`. Eigenvalues come from Jacobi rotations (16 sweeps).
- Isotropy: the momenta are scaled by the largest transverse momentum; weights `pT / sum pT` at `atan2(py, px)`; the ring has `ring_points` equal weights at `2 pi k / ring_points`. The result is the Wasserstein-1 distance with the arc as ground distance, found as the minimum over `c` of the integral of `|F - G - c|` (60 bisection steps on the median). `ring_points` is from 1 to 65536. `work` has `2 * particles` items.

## Measured accuracy

The tests compare with `tests/fixtures/event_shapes.tsv`, made by `tools/oracle/gen_event_shapes.py` (mpmath at 50 digits for thrust and the tensors; an exact rational simplex for the isotropy). The limits in the tests are 256 machine epsilons of the type for thrust, sphericity and C, D, and 1024 for the isotropy; both `f64` and `f32` pass. Thrust is also checked against the brute force for 3 to 12 particles in the generator, and `thrust_u`, `sphericity_u` and `linear_tensor_u` against a central difference of the functions.

## Left out

- The isotropy on the full sphere: it needs a solver for optimal transport on a sphere.
- Other ground distances (`RingMetric` is `non_exhaustive`, so a variant can be added): the closed form holds for the arc length only.
- `event_isotropy_u`: the distance depends on a median of a step function; it has no useful first-order rule.
- Uncertainties of thrust major and minor, and the axes of sphericity: the axes change in jumps.

## Languages that have these functions now

C (`capi/`), C#, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and the Excel XLL. Each has the plain form, the `_u` forms and `event_isotropy_work_len`; the tests replay `tests/fixtures/event_shapes.tsv` and test one invalid input. A callback is not used by these functions.


Also:

- Rust: all functions.
- Go: all functions (`go/event_shapes.go`), as `ComputeThrust`, `ComputeSphericity`, `ComputeLinearTensor`, `EventIsotropy` and their `U` forms.
- WebAssembly and JavaScript: all functions (`wasm/src/exports.rs`, `wasm/js/index.js`).
- Ada: all functions (`ada/src/ricemath_hep_spectral-event_shapes.ads`), as the generic package `Event_Shapes` with `Thrust`, `Sphericity`, `Linear_Tensor`, `Event_Isotropy` and their `_U` forms.
- Excel add-in: all functions (`excel/src/functions.ts`), as `HEPSPECTRAL.THRUST`, `SPHERICITY`, `LINEAR_TENSOR`, `EVENT_ISOTROPY`, `EVENT_ISOTROPY_WORK_LEN` and the `_U` forms.
