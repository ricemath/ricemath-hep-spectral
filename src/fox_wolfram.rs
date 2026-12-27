//! Fox-Wolfram moments of an event.

use crate::{Error, Float};

/// Measures how the momenta of one collision event are spread in angle. Use it to tell a pencil-like
/// event from a round one.
///
/// Writes the normalised Fox-Wolfram moments `H_0, H_1, ...` of the momenta of an event:
/// `H_l = sum over i and j of |p_i| |p_j| P_l(cos angle(i, j)) / (sum of |p_i|)^2`.
///
/// `momenta` are `[px, py, pz]` in one unit, for example `GeV`; the result has no unit. `H_0` is 1.
/// `H_1` is 0 when the momenta have the sum 0. The method is the direct sum over the pairs.
///
/// # How it fits
///
/// Use [`fox_wolfram_u`](crate::fox_wolfram_u) when you also need uncertainties. The moments use the angle between each
/// pair of momenta. The [Legendre polynomials](https://en.wikipedia.org/wiki/Legendre_polynomials)
/// are the weights. See also [`jet_image_filter`](crate::jet_image_filter) for a different view of the same kind of event.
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
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/fox_wolfram.md#fox_wolfram`
/// - Fox and Wolfram 1978, Observables for the Analysis of Event Shapes in e+e- Annihilation and Other Processes (formula, locator missing): nobody read it.
/// - Gap: published; the work was not read (read: none).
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
