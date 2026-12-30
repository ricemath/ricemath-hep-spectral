//! Event shapes of the momenta of one collision event: thrust, sphericity, the linear momentum
//! tensor and the isotropy of the transverse momenta.
//!
//! Method: `read: none`, `locator: missing`. Each rule below follows from the definition of the
//! shape. Thrust is the maximum over all axes `n` of `sum |p_i . n| / sum |p_i|`; the best axis is
//! parallel to a signed sum of the momenta, so the search runs over all sign choices. The tensor
//! shapes are functions of the eigenvalues of a 3 x 3 symmetric matrix, found by Jacobi rotations.
//! The isotropy is the Wasserstein-1 distance on a circle with the arc length as ground distance:
//! it equals the minimum over `c` of the integral of `|F - G - c|`, where `F` and `G` are the two
//! cumulative distributions along the angle.

use crate::{Error, Float};

/// The largest number of particles that [`thrust`] accepts: the search has `2^(n - 1)` steps.
pub const MAX_THRUST_PARTICLES: usize = 24;
/// The largest number of ring points that [`event_isotropy`] accepts.
pub const MAX_RING_POINTS: usize = 1 << 16;

fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn abs<T: Float>(x: T) -> T {
    if x < T::ZERO { -x } else { x }
}

fn dot<T: Float>(a: &[T; 3], b: &[T; 3]) -> T {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn add<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale<T: Float>(a: [T; 3], k: T) -> [T; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn cross<T: Float>(a: &[T; 3], b: &[T; 3]) -> [T; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length<T: Float>(a: &[T; 3]) -> T {
    a[0].hypot(a[1]).hypot(a[2])
}

fn at<T: Float>(s: &[[T; 3]], j: usize) -> [T; 3] {
    s.get(j).copied().unwrap_or([T::ZERO; 3])
}

/// The checks that all event shapes share; gives the largest component, the unit of the scaling.
fn unit_of<T: Float>(momenta: &[[T; 3]]) -> Result<T, Error> {
    if momenta.is_empty() {
        return Err(Error::Length {
            name: "momenta",
            expected: 1,
            found: 0,
        });
    }
    let mut top = T::ZERO;
    for p in momenta {
        for &x in p {
            if !x.is_finite() {
                return Err(bad("momenta", "must be finite and not all zero"));
            }
            top = if abs(x) > top { abs(x) } else { top };
        }
    }
    if top > T::ZERO {
        Ok(top)
    } else {
        Err(bad("momenta", "must be finite and not all zero"))
    }
}

/// The checks of a `std_dev` slice for the momenta.
fn check_deviations<T: Float>(momenta: &[[T; 3]], std_dev: &[[T; 3]]) -> Result<(), Error> {
    if std_dev.len() != momenta.len() {
        return Err(Error::Length {
            name: "std_dev",
            expected: momenta.len(),
            found: std_dev.len(),
        });
    }
    let fine = |x: &T| x.is_finite() && *x >= T::ZERO;
    if std_dev.iter().all(|s| s.iter().all(fine)) {
        Ok(())
    } else {
        Err(bad("std_dev", "must be finite and not negative"))
    }
}

/// The thrust of an event, its axes and the thrust major and minor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thrust<T> {
    /// The thrust, from 1/2 (round event) to 1 (two opposite jets). No unit.
    pub thrust: T,
    /// The thrust axis, a unit vector. Its sign is not fixed.
    pub axis: [T; 3],
    /// The thrust major: the largest value for axes perpendicular to `axis`. No unit.
    pub major: T,
    /// The axis of the thrust major, a unit vector perpendicular to `axis`.
    pub major_axis: [T; 3],
    /// The thrust minor: the value for the axis perpendicular to both. No unit.
    pub minor: T,
    /// The axis of the thrust minor, a unit vector.
    pub minor_axis: [T; 3],
}

/// The sign choice with the longest signed sum: bit `j` of the result is set when particle `j`
/// has the sign minus. The last particle always has the sign plus.
fn best_signs<T: Float>(n: usize, vector: impl Fn(usize) -> [T; 3]) -> u32 {
    let two = T::from_f64(2.0);
    let mut sum = [T::ZERO; 3];
    for j in 0..n {
        sum = add(sum, vector(j));
    }
    let (mut best, mut best_mask, mut mask) = (dot(&sum, &sum), 0_u32, 0_u32);
    let steps = u32::try_from(n.saturating_sub(1)).map_or(0, |bits| 1_u32 << bits);
    for step in 1..steps {
        let j = usize::try_from(step.trailing_zeros()).unwrap_or(0);
        let flipped = (mask >> j) & 1 == 1;
        sum = add(sum, scale(vector(j), if flipped { two } else { -two }));
        mask ^= 1 << j;
        let size = dot(&sum, &sum);
        if size > best {
            (best, best_mask) = (size, mask);
        }
    }
    best_mask
}

/// The signed sum for a sign choice.
fn signed_sum<T: Float>(n: usize, mask: u32, vector: impl Fn(usize) -> [T; 3]) -> [T; 3] {
    let mut sum = [T::ZERO; 3];
    for j in 0..n {
        let minus = j < 32 && (mask >> j) & 1 == 1;
        sum = add(sum, scale(vector(j), if minus { -T::ONE } else { T::ONE }));
    }
    sum
}

fn unit_vector<T: Float>(a: [T; 3]) -> Option<[T; 3]> {
    let size = length(&a);
    (size > T::ZERO).then(|| scale(a, T::ONE / size))
}

/// A unit vector perpendicular to a unit vector.
fn perpendicular<T: Float>(a: &[T; 3]) -> [T; 3] {
    let helper = if abs(a[0]) <= abs(a[1]) && abs(a[0]) <= abs(a[2]) {
        [T::ONE, T::ZERO, T::ZERO]
    } else if abs(a[1]) <= abs(a[2]) {
        [T::ZERO, T::ONE, T::ZERO]
    } else {
        [T::ZERO, T::ZERO, T::ONE]
    };
    unit_vector(cross(a, &helper)).unwrap_or([T::ONE, T::ZERO, T::ZERO])
}

/// What the thrust search found, in the scaled units.
struct Search<T> {
    result: Thrust<T>,
    mask: u32,
    total: T,
}

fn search<T: Float>(momenta: &[[T; 3]]) -> Result<Search<T>, Error> {
    let unit = unit_of(momenta)?;
    if momenta.len() > MAX_THRUST_PARTICLES {
        return Err(bad("momenta", "has more than 24 particles"));
    }
    let n = momenta.len();
    let p = |j: usize| scale(at(momenta, j), T::ONE / unit);
    let total = (0..n).fold(T::ZERO, |sum, j| sum + length(&p(j)));
    let mask = best_signs(n, p);
    let sum = signed_sum(n, mask, p);
    let axis = unit_vector(sum).unwrap_or([T::ZERO, T::ZERO, T::ONE]);
    let flat = |j: usize| {
        let q = p(j);
        add(q, scale(axis, -dot(&q, &axis)))
    };
    let mask_major = best_signs(n, flat);
    let sum_major = signed_sum(n, mask_major, flat);
    let major_axis = unit_vector(sum_major).unwrap_or_else(|| perpendicular(&axis));
    let minor_axis = cross(&axis, &major_axis);
    let minor = (0..n).fold(T::ZERO, |s, j| s + abs(dot(&p(j), &minor_axis)));
    let result = Thrust {
        thrust: length(&sum) / total,
        axis,
        major: length(&sum_major) / total,
        major_axis,
        minor: minor / total,
        minor_axis,
    };
    // Momenta near the largest number make unit vectors that are not numbers: give an error, not NaN.
    let numbers = [result.thrust, result.major, result.minor, total];
    let vectors = [axis, major_axis, minor_axis];
    if numbers.iter().any(|v| !v.is_finite()) || vectors.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Error::Overflow { function: "thrust" });
    }
    Ok(Search {
        result,
        mask,
        total,
    })
}

/// Measures how much of the momentum of an event lies along one axis. Use it to find two-jet
/// events (thrust near 1) and round events (thrust near 1/2).
///
/// The thrust is `max over n of sum |p_i . n| / sum |p_i|`. The search is exact: it tries every
/// sign choice of the particles (`2^(n - 1)` sums, by a Gray code), so `momenta` has at most
/// [`MAX_THRUST_PARTICLES`] = 24 particles. The thrust major is the same maximum for axes
/// perpendicular to the thrust axis; the minor uses the third axis.
///
/// `momenta` are `[px, py, pz]` in one unit, for example `GeV`. All results have no unit.
/// The thrust has the valid range 1/2 to 1. The major and minor lie between 0 and 1.
/// For two opposite particles the major axis is any unit vector perpendicular to the axis.
///
/// # Errors
/// [`Error::Length`] when `momenta` is empty; [`Error::InvalidInput`] when a momentum is not
/// finite, all are 0, or there are more than 24 particles.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::thrust;
/// let t = thrust(&[[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]])?;
/// assert_eq!(t.thrust, 1.0);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/event_shapes.md#thrust`
/// - No outside source is cited.
pub fn thrust<T: Float>(momenta: &[[T; 3]]) -> Result<Thrust<T>, Error> {
    search(momenta).map(|found| found.result)
}

/// The thrust with the standard uncertainty of the thrust value.
///
/// `std_dev` has the standard uncertainty of each momentum component, in the unit of `momenta`;
/// the components are independent. The rule is the first derivative with the sign choice of the
/// best axis fixed: `d T / d p_i = (s_i a - T p_i / |p_i|) / sum |p|`. It is not valid where two
/// axes tie. The thrust major and minor have no uncertainty here: their axis changes in jumps.
/// The value part has the same bits as [`thrust`].
///
/// # Errors
/// The errors of [`thrust`]; [`Error::Length`] when `std_dev` has another length than `momenta`;
/// [`Error::InvalidInput`] when a `std_dev` value is not finite or is negative.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::thrust_u;
/// let momenta = [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
/// let (t, std) = thrust_u(&momenta, &[[0.0; 3]; 2])?;
/// assert_eq!((t.thrust, std), (1.0, 0.0));
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Same method as `thrust`.
pub fn thrust_u<T: Float>(momenta: &[[T; 3]], std_dev: &[[T; 3]]) -> Result<(Thrust<T>, T), Error> {
    check_deviations(momenta, std_dev)?;
    let found = search(momenta)?;
    let unit = unit_of(momenta)?;
    let t = found.result.thrust;
    let mut variance = T::ZERO;
    for (j, s) in std_dev.iter().enumerate() {
        let p = scale(at(momenta, j), T::ONE / unit);
        let minus = j < 32 && (found.mask >> j) & 1 == 1;
        let sign = if minus { -T::ONE } else { T::ONE };
        let size = length(&p);
        let toward = if size > T::ZERO {
            scale(p, t / size)
        } else {
            [T::ZERO; 3]
        };
        let g = scale(
            add(scale(found.result.axis, sign), scale(toward, -T::ONE)),
            T::ONE / found.total,
        );
        let parts = [g[0] * s[0] / unit, g[1] * s[1] / unit, g[2] * s[2] / unit];
        variance = variance + dot(&parts, &parts);
    }
    Ok((found.result, variance.sqrt()))
}

type Matrix<T> = [[T; 3]; 3];
/// The eigenpairs (largest first), the normalising sum and the unit of the scaling.
type Eigen<T> = ([(T, [T; 3]); 3], T, T);

fn mix<T: Float>(c: T, first: [T; 3], s: T, second: [T; 3]) -> [T; 3] {
    add(scale(first, c), scale(second, s))
}

/// The eigenvalues of a symmetric matrix, largest first, each with its unit eigenvector.
fn jacobi<T: Float>(mut a: Matrix<T>) -> [(T, [T; 3]); 3] {
    let mut v: Matrix<T> = [
        [T::ONE, T::ZERO, T::ZERO],
        [T::ZERO, T::ONE, T::ZERO],
        [T::ZERO, T::ZERO, T::ONE],
    ];
    macro_rules! rotate {
        ($p:literal, $q:literal) => {{
            let apq = a[$p][$q];
            if apq != T::ZERO {
                let theta = (a[$q][$q] - a[$p][$p]) / (apq + apq);
                let sign = if theta < T::ZERO { -T::ONE } else { T::ONE };
                let t = sign / (abs(theta) + (theta * theta + T::ONE).sqrt());
                let c = T::ONE / (t * t + T::ONE).sqrt();
                let s = t * c;
                for row in &mut a {
                    let (x, y) = (row[$p], row[$q]);
                    row[$p] = c * x - s * y;
                    row[$q] = s * x + c * y;
                }
                let (rp, rq) = (a[$p], a[$q]);
                a[$p] = mix(c, rp, -s, rq);
                a[$q] = mix(c, rq, s, rp);
                let (vp, vq) = (v[$p], v[$q]);
                v[$p] = mix(c, vp, -s, vq);
                v[$q] = mix(c, vq, s, vp);
            }
        }};
    }
    for _ in 0..16 {
        rotate!(0, 1);
        rotate!(0, 2);
        rotate!(1, 2);
    }
    let mut e = [(a[0][0], v[0]), (a[1][1], v[1]), (a[2][2], v[2])];
    if e[0].0 < e[1].0 {
        e.swap(0, 1);
    }
    if e[1].0 < e[2].0 {
        e.swap(1, 2);
    }
    if e[0].0 < e[1].0 {
        e.swap(0, 1);
    }
    e
}

/// The sum of `w(p) p p^T` over the particles of the scaled momenta.
fn tensor<T: Float>(momenta: &[[T; 3]], unit: T, weight: impl Fn(&[T; 3]) -> T) -> Matrix<T> {
    let mut m = [[T::ZERO; 3]; 3];
    for q in momenta {
        let p = scale(*q, T::ONE / unit);
        let w = weight(&p);
        let wp = scale(p, w);
        let rows = [scale(p, wp[0]), scale(p, wp[1]), scale(p, wp[2])];
        m = [add(m[0], rows[0]), add(m[1], rows[1]), add(m[2], rows[2])];
    }
    m
}

/// The sphericity and the aplanarity of an event.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphericity<T> {
    /// The sphericity, from 0 (pencil-like) to 1 (round). No unit.
    pub sphericity: T,
    /// The aplanarity, from 0 (flat) to 1/2. No unit.
    pub aplanarity: T,
    /// The eigenvalues of the momentum tensor `sum p_a p_b / sum |p|^2`, largest first.
    pub eigenvalues: [T; 3],
}

fn sphere_eigen<T: Float>(momenta: &[[T; 3]]) -> Result<Eigen<T>, Error> {
    let unit = unit_of(momenta)?;
    let quad = momenta.iter().fold(T::ZERO, |s, q| {
        let p = scale(*q, T::ONE / unit);
        s + dot(&p, &p)
    });
    let m = tensor(momenta, unit, |_| T::ONE / quad);
    Ok((jacobi(m), quad, unit))
}

fn sphericity_of<T: Float>(e: &[(T, [T; 3]); 3]) -> Sphericity<T> {
    let half = T::from_f64(1.5);
    let floor = if e[2].0 > T::ZERO { e[2].0 } else { T::ZERO };
    Sphericity {
        sphericity: half * (e[1].0 + e[2].0),
        aplanarity: half * floor,
        eigenvalues: [e[0].0, e[1].0, e[2].0],
    }
}

/// Measures how round an event is, from its momentum tensor. Use it with [`thrust`].
///
/// The tensor is `S_ab = sum p_a p_b / sum |p|^2` with the eigenvalues `l1 >= l2 >= l3`. The
/// sphericity is `3 (l2 + l3) / 2` and the aplanarity is `3 l3 / 2`.
///
/// `momenta` are `[px, py, pz]` in one unit, for example `GeV`. Results have no unit.
///
/// # Errors
/// [`Error::Length`] when `momenta` is empty; [`Error::InvalidInput`] when a momentum is not
/// finite or all are 0.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::sphericity;
/// let s = sphericity(&[[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]])?;
/// assert_eq!(s.sphericity, 0.0);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/event_shapes.md#sphericity`
/// - No outside source is cited.
pub fn sphericity<T: Float>(momenta: &[[T; 3]]) -> Result<Sphericity<T>, Error> {
    let (e, _, _) = sphere_eigen(momenta)?;
    Ok(sphericity_of(&e))
}

/// The sphericity and the aplanarity with their standard uncertainties.
///
/// `std_dev` has the standard uncertainty of each momentum component, in the unit of `momenta`;
/// the components are independent. The rule is the first derivative of an eigenvalue,
/// `d l_k / d p_i = 2 ((v_k . p_i) v_k - l_k p_i) / sum |p|^2`, and it is not valid where two
/// eigenvalues are equal. The result `[sphericity, aplanarity]` holds the two uncertainties.
/// The value part has the same bits as [`sphericity`].
///
/// # Errors
/// The errors of [`sphericity`]; [`Error::Length`] when `std_dev` has another length;
/// [`Error::InvalidInput`] when a `std_dev` value is not finite or is negative.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::sphericity_u;
/// let momenta = [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
/// let (s, std) = sphericity_u(&momenta, &[[0.0; 3]; 2])?;
/// assert_eq!((s.sphericity, std), (0.0, [0.0, 0.0]));
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Same method as `sphericity`.
pub fn sphericity_u<T: Float>(
    momenta: &[[T; 3]],
    std_dev: &[[T; 3]],
) -> Result<(Sphericity<T>, [T; 2]), Error> {
    check_deviations(momenta, std_dev)?;
    let (e, quad, unit) = sphere_eigen(momenta)?;
    let (mut var_s, mut var_a) = (T::ZERO, T::ZERO);
    let (two, half) = (T::from_f64(2.0), T::from_f64(1.5));
    for (q, s) in momenta.iter().zip(std_dev) {
        let p = scale(*q, T::ONE / unit);
        let grad = |k: usize| {
            let (l, v) = e.get(k).copied().unwrap_or((T::ZERO, [T::ZERO; 3]));
            scale(add(scale(v, dot(&v, &p)), scale(p, -l)), two / quad)
        };
        let (g1, g3) = (grad(0), grad(2));
        let part = |g: [T; 3]| {
            let x = [g[0] * s[0], g[1] * s[1], g[2] * s[2]];
            half * half * dot(&x, &x) / (unit * unit)
        };
        var_s = var_s + part(g1);
        var_a = var_a + part(g3);
    }
    Ok((sphericity_of(&e), [var_s.sqrt(), var_a.sqrt()]))
}

/// The C and D parameters of the linear momentum tensor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinearTensor<T> {
    /// `C = 3 (m1 m2 + m1 m3 + m2 m3)`, from 0 (pencil-like) to 1 (round). No unit.
    pub c: T,
    /// `D = 27 m1 m2 m3`, from 0 to 1. It is 0 when the event is flat. No unit.
    pub d: T,
    /// The eigenvalues `m1 >= m2 >= m3` of the tensor; their sum is 1.
    pub eigenvalues: [T; 3],
}

fn linear_eigen<T: Float>(momenta: &[[T; 3]]) -> Result<Eigen<T>, Error> {
    let unit = unit_of(momenta)?;
    let total = momenta
        .iter()
        .fold(T::ZERO, |s, q| s + length(&scale(*q, T::ONE / unit)));
    let m = tensor(momenta, unit, |p| {
        let size = length(p);
        if size > T::ZERO {
            T::ONE / (size * total)
        } else {
            T::ZERO
        }
    });
    Ok((jacobi(m), total, unit))
}

fn linear_of<T: Float>(e: &[(T, [T; 3]); 3]) -> LinearTensor<T> {
    let (a, b, c) = (e[0].0, e[1].0, e[2].0);
    LinearTensor {
        c: T::from_f64(3.0) * (a * b + a * c + b * c),
        d: T::from_f64(27.0) * a * b * c,
        eigenvalues: [a, b, c],
    }
}

/// Measures the shape of an event with a tensor that is linear in each momentum (safe against
/// a collinear splitting of a particle).
///
/// The tensor is `Theta_ab = sum p_a p_b / |p| / sum |p|` with the eigenvalues
/// `m1 >= m2 >= m3`. `C = 3 (m1 m2 + m1 m3 + m2 m3)` and `D = 27 m1 m2 m3`.
///
/// `momenta` are `[px, py, pz]` in one unit, for example `GeV`. Results have no unit.
/// A particle with momentum 0 has no weight.
///
/// # Errors
/// [`Error::Length`] when `momenta` is empty; [`Error::InvalidInput`] when a momentum is not
/// finite or all are 0.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::linear_tensor;
/// let t = linear_tensor(&[[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]])?;
/// assert_eq!((t.c, t.d), (0.0, 0.0));
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/event_shapes.md#linear_tensor`
/// - No outside source is cited.
pub fn linear_tensor<T: Float>(momenta: &[[T; 3]]) -> Result<LinearTensor<T>, Error> {
    let (e, _, _) = linear_eigen(momenta)?;
    Ok(linear_of(&e))
}

/// The C and D parameters with their standard uncertainties.
///
/// `std_dev` has the standard uncertainty of each momentum component, in the unit of `momenta`;
/// the components are independent. The rule is the first derivative of the eigenvalues,
/// `d m_k / d p_i = (2 (v_k . p) v_k / |p| - (v_k . p)^2 p / |p|^3 - m_k p / |p|) / sum |p|`,
/// combined with the derivatives of C and D by the eigenvalues. It is not valid where two
/// eigenvalues are equal. The result `[C, D]` holds the two uncertainties. The value part has the
/// same bits as [`linear_tensor`].
///
/// # Errors
/// The errors of [`linear_tensor`]; [`Error::Length`] when `std_dev` has another length;
/// [`Error::InvalidInput`] when a `std_dev` value is not finite or is negative.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::linear_tensor_u;
/// let momenta = [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
/// let (t, std) = linear_tensor_u(&momenta, &[[0.0; 3]; 2])?;
/// assert_eq!((t.c, std), (0.0, [0.0, 0.0]));
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Same method as `linear_tensor`.
pub fn linear_tensor_u<T: Float>(
    momenta: &[[T; 3]],
    std_dev: &[[T; 3]],
) -> Result<(LinearTensor<T>, [T; 2]), Error> {
    check_deviations(momenta, std_dev)?;
    let (e, total, unit) = linear_eigen(momenta)?;
    let value = linear_of(&e);
    let (a, b, c) = (e[0].0, e[1].0, e[2].0);
    let (three, two) = (T::from_f64(3.0), T::from_f64(2.0));
    let dc = [three * (b + c), three * (a + c), three * (a + b)];
    let dd = [
        T::from_f64(27.0) * b * c,
        T::from_f64(27.0) * a * c,
        T::from_f64(27.0) * a * b,
    ];
    let (mut var_c, mut var_d) = (T::ZERO, T::ZERO);
    for (q, s) in momenta.iter().zip(std_dev) {
        let p = scale(*q, T::ONE / unit);
        let size = length(&p);
        if size <= T::ZERO {
            continue;
        }
        let (mut gc, mut gd) = ([T::ZERO; 3], [T::ZERO; 3]);
        for (k, (m, v)) in e.iter().enumerate() {
            let vp = dot(v, &p);
            let first = scale(*v, two * vp / size);
            let second = scale(p, -(vp * vp) / (size * size * size) - *m / size);
            let g = scale(add(first, second), T::ONE / total);
            gc = add(gc, scale(g, dc.get(k).copied().unwrap_or(T::ZERO)));
            gd = add(gd, scale(g, dd.get(k).copied().unwrap_or(T::ZERO)));
        }
        let part = |g: [T; 3]| {
            let x = [g[0] * s[0], g[1] * s[1], g[2] * s[2]];
            dot(&x, &x) / (unit * unit)
        };
        var_c = var_c + part(gc);
        var_d = var_d + part(gd);
    }
    Ok((value, [var_c.sqrt(), var_d.sqrt()]))
}

/// The ground distance between two angles on the ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum RingMetric {
    /// The length of the shorter arc, in radians. The default.
    #[default]
    Arc,
}

/// The length of the `work` slice that [`event_isotropy`] needs for `particles` momenta.
///
/// The length is twice the number of particles (an angle and a weight for each). The result
/// saturates: for a count above `usize::MAX / 2` it is `usize::MAX` and does not wrap.
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/event_shapes.md#event_isotropy`
/// - No outside source is cited.
#[must_use]
pub fn event_isotropy_work_len(particles: usize) -> usize {
    particles.saturating_mul(2)
}

/// Visits the pieces of constant `F - G` along the angle, with the value and the length.
fn sweep<T: Float>(angles: &[T], weights: &[T], ring: u32, mut visit: impl FnMut(T, T)) {
    let two_pi = T::from_f64(core::f64::consts::TAU);
    let m = T::from_f64(f64::from(ring));
    let (mut position, mut passed, mut k, mut i) = (T::ZERO, T::ZERO, 0_u32, 0_usize);
    let mut value = T::ZERO;
    loop {
        let event = angles.get(i).copied();
        let point = (k < ring).then(|| two_pi * T::from_f64(f64::from(k)) / m);
        let (next, is_event) = match (event, point) {
            (Some(e), Some(r)) if e <= r => (e, true),
            (Some(_) | None, Some(r)) => (r, false),
            (Some(e), None) => (e, true),
            (None, None) => (two_pi, false),
        };
        if next > position {
            visit(value, next - position);
            position = next;
        }
        if event.is_none() && point.is_none() {
            break;
        }
        if is_event {
            passed = passed + weights.get(i).copied().unwrap_or(T::ZERO);
            i += 1;
        } else {
            k += 1;
        }
        value = passed - T::from_f64(f64::from(k)) / m;
    }
}

/// Measures how evenly the transverse momentum of an event spreads around the beam axis: the
/// transport distance to an even ring. 0 is perfectly even; larger is more pencil-like.
///
/// The events are the points `phi_i = atan2(py, px)` with the weights `pT_i / sum pT`, and the
/// ring has `ring_points` points at the angles `2 pi k / ring_points`, each with the weight
/// `1 / ring_points`. The distance is the Wasserstein-1 distance: the least mean arc length that
/// moves one set of weights to the other. The result is in radians; for a single particle on a
/// very fine ring it is `pi / 2`. The search for the median runs 60 steps of a sweep over the
/// particles and the ring points, so the cost is about `60 (n + ring_points)` operations.
///
/// `momenta` are `[px, py, pz]` in one unit, for example `GeV`; `pz` is not used, and a particle
/// with `px = py = 0` has no weight. `ring_points` is from 1 to [`MAX_RING_POINTS`] = 65536.
/// `metric` is [`RingMetric::Arc`] by default. `work` has at least
/// [`event_isotropy_work_len`]`(momenta.len())` items; its content is not kept.
///
/// The isotropy on the full sphere is not in this function.
///
/// # Errors
/// [`Error::Length`] when `momenta` is empty or `work` is too short; [`Error::InvalidInput`] when
/// a momentum is not finite, all transverse momenta are 0, or `ring_points` is out of its range.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{event_isotropy, RingMetric};
/// let momenta = [[10.0, 0.0, 0.0], [-10.0, 0.0, 0.0]];
/// let mut work = [0.0; 4];
/// let d = event_isotropy(&momenta, 4, RingMetric::default(), &mut work)?;
/// assert!((d - core::f64::consts::PI / 4.0).abs() < 1e-12);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
pub fn event_isotropy<T: Float>(
    momenta: &[[T; 3]],
    ring_points: usize,
    metric: RingMetric,
    work: &mut [T],
) -> Result<T, Error> {
    let RingMetric::Arc = metric;
    unit_of(momenta)?;
    let ring = u32::try_from(ring_points)
        .ok()
        .filter(|r| (1..=1 << 16).contains(r))
        .ok_or_else(|| bad("ring_points", "must be from 1 to 65536"))?;
    let n = momenta.len();
    let need = event_isotropy_work_len(n);
    if work.len() < need {
        return Err(Error::Length {
            name: "work",
            expected: need,
            found: work.len(),
        });
    }
    let top = momenta.iter().fold(T::ZERO, |s, p| {
        if p[0].hypot(p[1]) > s {
            p[0].hypot(p[1])
        } else {
            s
        }
    });
    if !top.is_finite() {
        return Err(Error::Overflow {
            function: "event_isotropy",
        });
    }
    if top <= T::ZERO {
        return Err(bad("momenta", "need a transverse momentum that is not 0"));
    }
    let (angles, weights) = work.split_at_mut(n);
    let two_pi = T::from_f64(core::f64::consts::TAU);
    let (mut count, mut sum) = (0_usize, T::ZERO);
    for p in momenta {
        let w = p[0].hypot(p[1]) / top;
        if w <= T::ZERO {
            continue;
        }
        let phi = p[1].atan2(p[0]);
        let phi = if phi < T::ZERO { phi + two_pi } else { phi };
        if let (Some(a), Some(b)) = (angles.get_mut(count), weights.get_mut(count)) {
            (*a, *b) = (phi, w);
        }
        sum = sum + w;
        let mut j = count;
        while j > 0 && angles.get(j - 1) > angles.get(j) {
            angles.swap(j - 1, j);
            weights.swap(j - 1, j);
            j -= 1;
        }
        count += 1;
    }
    let angles = angles.get(..count).unwrap_or(&[]);
    let weights = weights.get_mut(..count).unwrap_or(&mut []);
    for w in weights.iter_mut() {
        *w = *w / sum;
    }
    let half = T::from_f64(core::f64::consts::PI);
    let (mut low, mut high) = (-T::ONE, T::ONE);
    for _ in 0..60 {
        let mid = (low + high) / T::from_f64(2.0);
        let mut below = T::ZERO;
        sweep(angles, weights, ring, |v, len| {
            if v < mid {
                below = below + len;
            }
        });
        if below < half {
            low = mid;
        } else {
            high = mid;
        }
    }
    let c = (low + high) / T::from_f64(2.0);
    let mut distance = T::ZERO;
    sweep(angles, weights, ring, |v, len| {
        distance = distance + len * abs(v - c);
    });
    if !distance.is_finite() {
        return Err(Error::Overflow {
            function: "event_isotropy",
        });
    }
    Ok(distance)
}
