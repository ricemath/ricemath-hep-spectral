//! Fox-Wolfram moments of an event.

use crate::{Error, Float};

/// Writes the normalised Fox-Wolfram moments `H_0, H_1, ...` of the momenta of an event:
/// `H_l = sum over i and j of |p_i| |p_j| P_l(cos angle(i, j)) / (sum of |p_i|)^2`.
///
/// `momenta` are `[px, py, pz]` in one unit, for example `GeV`; the result has no unit. `H_0` is 1.
/// `H_1` is 0 when the momenta have the sum 0. The method is the direct sum over the pairs.
///
/// # Errors
/// [`Error::Length`] when `momenta` or `out` is empty or `out` has more than 65535 items;
/// [`Error::InvalidInput`] when a momentum is not finite or all are 0. `out` is then unchanged.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::fox_wolfram;
/// let mut h = [0.0; 3];
/// fox_wolfram(&[[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]], &mut h)?;
/// assert_eq!(h, [1.0, 0.0, 1.0]);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
pub fn fox_wolfram<T: Float>(momenta: &[[T; 3]], out: &mut [T]) -> Result<(), Error> {
    if momenta.is_empty() {
        return Err(Error::Length {
            name: "momenta",
            expected: 1,
            found: 0,
        });
    }
    if out.is_empty() || u16::try_from(out.len()).is_err() {
        return Err(Error::Length {
            name: "out",
            expected: 1,
            found: out.len(),
        });
    }
    let total = momenta.iter().fold(T::ZERO, |sum, p| sum + length(p));
    if !(total.is_finite() && total > T::ZERO) {
        return Err(Error::InvalidInput {
            name: "momenta",
            reason: "must be finite and not all zero",
        });
    }
    out.fill(T::ZERO);
    for (i, p) in momenta.iter().enumerate() {
        let size = length(p) / total;
        if size <= T::ZERO {
            continue;
        }
        add_moments(out, size * size, T::ONE);
        for q in momenta.iter().skip(i + 1) {
            let other = length(q) / total;
            if other > T::ZERO {
                add_moments(out, T::from_f64(2.0) * size * other, cosine(p, q));
            }
        }
    }
    Ok(())
}

/// The size of a vector, with no overflow on the way.
fn length<T: Float>(&[x, y, z]: &[T; 3]) -> T {
    x.hypot(y).hypot(z)
}

/// The cosine of the angle between two vectors that are not zero.
fn cosine<T: Float>(p: &[T; 3], q: &[T; 3]) -> T {
    let (a, b) = (length(p), length(q));
    let terms = p.iter().zip(q);
    let sum = terms.fold(T::ZERO, |sum, (&x, &y)| sum + (x / a) * (y / b));
    if sum > T::ONE {
        T::ONE
    } else if sum < -T::ONE {
        -T::ONE
    } else {
        sum
    }
}

/// Adds `weight * P_l(x)` to each `out[l]`.
fn add_moments<T: Float>(out: &mut [T], weight: T, x: T) {
    let (mut before, mut p) = (T::ZERO, T::ONE);
    for (l, to) in (0_u16..).zip(out) {
        *to = *to + weight * p;
        let l = T::from_f64(f64::from(l));
        let next = ((l + l + T::ONE) * x * p - l * before) / (l + T::ONE);
        before = p;
        p = next;
    }
}

/// [`fox_wolfram`] with uncertainties from the first derivative.
///
/// `std_dev` holds the standard uncertainty of each component `[px, py, pz]` of each momentum, in
/// the unit of the momenta, or has one item for all components of all momenta. The errors of the
/// components are independent. The moments are not linear in the momenta, so `out_std_dev[l]` is
/// the first-order propagation `sqrt(sum of (dH_l / dp_ia * std_dev_ia)^2)`; the total in the
/// denominator has its derivative too. A momentum that is zero has no direction: its derivative is
/// taken as 0. The values in `out` have the same bits as those of [`fox_wolfram`]. A `std_dev` of
/// zeros gives zeros. The cost is `O(n^2 l^2)` for `n` momenta and `l` moments.
///
/// # Errors
/// As [`fox_wolfram`], and [`Error::Length`] or [`Error::InvalidInput`] naming `std_dev` (wrong
/// length, negative or not finite) or `out_std_dev` (shorter than `out`). Nothing is written then.
/// [`Error::Overflow`] when an uncertainty is not finite.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::fox_wolfram_u;
/// let (mut h, mut sd) = ([0.0; 3], [0.0; 3]);
/// let momenta = [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
/// fox_wolfram_u(&momenta, &[[0.5; 3]], &mut h, &mut sd)?;
/// assert_eq!(h, [1.0, 0.0, 1.0]);
/// assert_eq!(sd[0], 0.0);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
pub fn fox_wolfram_u<T: Float>(
    momenta: &[[T; 3]],
    std_dev: &[[T; 3]],
    out: &mut [T],
    out_std_dev: &mut [T],
) -> Result<(), Error> {
    if std_dev.len() != 1 && std_dev.len() != momenta.len() {
        return Err(Error::Length {
            name: "std_dev",
            expected: momenta.len(),
            found: std_dev.len(),
        });
    }
    let sound = std_dev
        .iter()
        .flatten()
        .all(|v| v.is_finite() && *v >= T::ZERO);
    if !sound {
        return Err(Error::InvalidInput {
            name: "std_dev",
            reason: "must be finite and not negative",
        });
    }
    if out_std_dev.len() < out.len() {
        return Err(Error::Length {
            name: "out_std_dev",
            expected: out.len(),
            found: out_std_dev.len(),
        });
    }
    fox_wolfram(momenta, out)?;
    let total = momenta.iter().fold(T::ZERO, |sum, p| sum + length(p));
    let mut overflow = false;
    for (l, (h, var)) in (0_u16..).zip(out.iter().zip(out_std_dev.iter_mut())) {
        let mut sum = T::ZERO;
        for i in 0..momenta.len() {
            let g = gradient(momenta, i, l, *h, total);
            let s = std_dev.get(if std_dev.len() == 1 { 0 } else { i });
            for (d, s) in g.iter().zip(s.into_iter().flatten()) {
                sum = sum + (*d * *s) * (*d * *s);
            }
        }
        overflow |= !sum.is_finite();
        *var = sum.sqrt();
    }
    if overflow {
        return Err(Error::Overflow {
            function: "fox_wolfram_u",
        });
    }
    Ok(())
}

/// The derivative of `H_l` with respect to the components of momentum `i`.
fn gradient<T: Float>(momenta: &[[T; 3]], i: usize, l: u16, h: T, total: T) -> [T; 3] {
    let Some(p) = momenta.get(i) else {
        return [T::ZERO; 3];
    };
    let m = length(p);
    if m <= T::ZERO {
        return [T::ZERO; 3];
    }
    let u = p.map(|x| x / m);
    let two = T::from_f64(2.0);
    // dN/dp_i: the diagonal term gives 2 m_i u_i; each pair (i, j) gives two equal terms.
    let mut d = u.map(|x| two * m * x);
    for (j, q) in momenta.iter().enumerate() {
        let mj = length(q);
        if j == i || mj <= T::ZERO {
            continue;
        }
        let c = cosine(p, q);
        let (value, slope) = legendre(l, c);
        let v = q.map(|x| x / mj);
        for ((d, &ua), &va) in d.iter_mut().zip(&u).zip(&v) {
            *d = *d + two * mj * (ua * value + slope * (va - c * ua));
        }
    }
    // dH/dp = (dN - 2 H S u) / S^2
    let s2 = total * total;
    let mut g = [T::ZERO; 3];
    for ((g, d), ua) in g.iter_mut().zip(d).zip(u) {
        *g = (d - two * h * total * ua) / s2;
    }
    g
}

/// `P_l(x)` and its derivative.
fn legendre<T: Float>(l: u16, x: T) -> (T, T) {
    let (mut before, mut p) = (T::ZERO, T::ONE);
    let (mut d_before, mut d) = (T::ZERO, T::ZERO);
    for k in 0..l {
        let k = T::from_f64(f64::from(k));
        let next = ((k + k + T::ONE) * x * p - k * before) / (k + T::ONE);
        let d_next = d_before + (k + k + T::ONE) * p;
        before = p;
        p = next;
        d_before = d;
        d = d_next;
    }
    (p, d)
}
