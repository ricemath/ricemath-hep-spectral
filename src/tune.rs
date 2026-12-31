//! A Hann-windowed spectral peak and its local sample derivative.
use crate::pulse::filter_support::{bad, deviations, finite, length};
use crate::{Error, Float};
use core::f64::consts::TAU;

/// The number of samples as a float, with an exact u32 intermediate.
fn size(n: usize) -> Result<f64, Error> {
    u32::try_from(n)
        .map(f64::from)
        .map_err(|_| bad("turns", "length must fit u32"))
}

/// The centered coordinate and the symmetric Hann window.
fn coordinate(j: f64, n: f64) -> (f64, f64) {
    let t = j - 0.5 * (n - 1.0);
    (t, 0.5 * (1.0 - libm::cos(TAU * j / (n - 1.0))))
}

/// C, dC/df and d²C/df², where f is measured in Fourier bins.
fn moments<T: Float>(windowed: &[T], frequency: f64, n: f64) -> [(f64, f64); 3] {
    let (mut a, mut b, mut c) = ((0.0, 0.0), (0.0, 0.0), (0.0, 0.0));
    let mut j = 0.0;
    for &v in windowed {
        let t = TAU * (j - 0.5 * (n - 1.0)) / n;
        let (s, co) = libm::sincos(frequency * t);
        let (re, im) = (v.to_f64() * co, -v.to_f64() * s);
        a.0 += re;
        a.1 += im;
        b.0 += t * im;
        b.1 -= t * re;
        c.0 -= t * t * re;
        c.1 -= t * t * im;
        j += 1.0;
    }
    [a, b, c]
}

/// Power and its first two derivatives in Fourier-bin units.
fn power(m: [(f64, f64); 3]) -> (f64, f64, f64) {
    let [a, b, c] = m;
    (
        a.0 * a.0 + a.1 * a.1,
        2.0 * (a.0 * b.0 + a.1 * b.1),
        2.0 * (b.0 * b.0 + b.1 * b.1 + a.0 * c.0 + a.1 * c.1),
    )
}

/// Refines the largest grid peak, with a safeguarded Newton step.
fn peak<T: Float>(windowed: &[T], n: f64) -> f64 {
    let (mut best, mut top) = (0.0, -1.0);
    let mut f = 0.0;
    while f <= n / 2.0 {
        let p = power(moments(windowed, f, n)).0;
        if p > top {
            top = p;
            best = f;
        }
        f += 0.5;
    }
    let (mut lo, mut hi) = ((best - 0.5).max(0.0), (best + 0.5).min(n / 2.0));
    let mut x = best;
    for _ in 0..48 {
        let (_, slope, curvature) = power(moments(windowed, x, n));
        if slope > 0.0 {
            lo = x;
        } else {
            hi = x;
        }
        let next = x - slope / curvature;
        let next = if curvature < 0.0 && next > lo && next < hi {
            next
        } else {
            f64::midpoint(lo, hi)
        };
        if (next - x).abs() < 8.0 * f64::EPSILON * n {
            break;
        }
        x = next;
    }
    // End points can be constrained maxima.
    for endpoint in [0.0, n / 2.0] {
        if power(moments(windowed, endpoint, n)).0 > power(moments(windowed, x, n)).0 {
            x = endpoint;
        }
    }
    x / n
}

/// Finds how many oscillations per turn a beam makes, from the position readings of many turns. Use
/// it to measure the tune of a ring.
///
/// Finds the largest Hann-windowed Fourier line in `[0, 0.5]` turns^-1.
///
/// Uses a symmetric Hann window and searches a half-bin grid. A safeguarded
/// Newton search refines the largest grid peak. Equal grid peaks select the
/// lower frequency. No mean is removed. A dominant DC line can return zero.
/// Nearby unresolved lines can move the peak. This is a spectral peak estimate,
/// not a fit of individual modes. Work takes O(n²) operations and n entries.
/// `work` may change, including on a zero-window error. Other input errors
/// leave it unchanged. Entries beyond the number of turns are unchanged.
///
/// # How it fits
///
/// Use [`beam_tune_u`] for an uncertainty. The tune is the largest line of a [Fourier
/// transform](https://en.wikipedia.org/wiki/Fourier_transform) after a [Hann
/// window](https://en.wikipedia.org/wiki/Hann_function). It is the fractional part of the [betatron
/// oscillation](https://en.wikipedia.org/wiki/Betatron_oscillations) frequency.
///
/// # Errors
/// Names `turns` for fewer than four samples, non-finite samples, all zero
/// samples, a zero windowed signal or a length above u32. Names `work` if it has fewer than n entries.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::beam_tune;
/// let x: [f64; 64] = core::array::from_fn(|j|
///     libm::cos(core::f64::consts::TAU*0.25*f64::from(u32::try_from(j).unwrap())));
/// let tune = beam_tune(&x, &mut [0.0; 64])?;
/// assert!((tune-0.25).abs() < 1e-6);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/tune.md#beam_tune`
/// - Laskar 1990, The chaotic motion of the solar system: a numerical estimate of the size of the chaotic zones (formula, locator missing): nobody read it.
/// - Gap: published; the work was not read (read: none).
pub fn beam_tune<T: Float>(turns: &[T], work: &mut [T]) -> Result<T, Error> {
    if turns.len() < 4 {
        return Err(bad("turns", "needs at least four samples"));
    }
    finite("turns", turns)?;
    let n = size(turns.len())?;
    length("work", work.len(), turns.len(), false)?;
    let scale = turns.iter().fold(0.0_f64, |a, v| a.max(v.to_f64().abs()));
    if scale == 0.0 {
        return Err(bad("turns", "must have a nonzero sample"));
    }
    let mut j = 0.0;
    for (&v, out) in turns.iter().zip(work.iter_mut()) {
        *out = T::from_f64((v.to_f64() / scale) * coordinate(j, n).1);
        j += 1.0;
    }
    let windowed = work
        .get(..turns.len())
        .ok_or_else(|| bad("work", "too short"))?;
    if windowed.iter().all(|v| *v == T::ZERO) {
        return Err(bad("turns", "window must contain a nonzero sample"));
    }
    Ok(T::from_f64(peak(windowed, n)))
}

/// Finds the beam tune like [`beam_tune`] and gives its uncertainty. Use it when each turn reading
/// has an error.
///
/// Finds a beam tune and its first-order standard uncertainty.
///
/// `std_dev` has one finite nonnegative value or one per turn. Sample errors
/// are independent. Differentiates the stationary peak of windowed power:
/// `df/dx_j = -(d²P/df dx_j)/(d²P/df²)`. The variance is the sum of squared
/// derivatives times sample variances. This local approximation assumes an
/// isolated peak and small errors; it does not model a change of dominant line.
/// The value has the same bits as [`beam_tune`]. Zero errors give zero uncertainty.
/// `work` has the same length rule as [`beam_tune`].
///
/// # How it fits
///
/// The tune is the same as from [`beam_tune`]. The uncertainty is a local first-order [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// Errors from [`beam_tune`], invalid `std_dev`, or overflow. A peak on the
/// boundary or without negative curvature names `turns`: its derivative is
/// not defined here. Work may change before such an error.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::beam_tune_u;
/// let x: [f64; 64] = core::array::from_fn(|j|
///     libm::cos(core::f64::consts::TAU*0.25*f64::from(u32::try_from(j).unwrap())));
/// let (tune, uncertainty) = beam_tune_u(&x, &[0.001], &mut [0.0; 64])?;
/// assert!((tune-0.25).abs() < 1e-6 && uncertainty > 0.0);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Same method as `beam_tune`.
pub fn beam_tune_u<T: Float>(turns: &[T], std_dev: &[T], work: &mut [T]) -> Result<(T, T), Error> {
    deviations(std_dev, turns.len())?;
    let value = beam_tune(turns, work)?;
    if std_dev.iter().all(|v| *v == T::ZERO) {
        return Ok((value, T::ZERO));
    }
    let n = size(turns.len())?;
    let frequency = value.to_f64() * n;
    let windowed = work
        .get(..turns.len())
        .ok_or_else(|| bad("work", "too short"))?;
    let m = moments(windowed, frequency, n);
    let curvature = power(m).2;
    if frequency <= 0.0 || frequency >= n / 2.0 || curvature >= 0.0 {
        return Err(bad("turns", "uncertainty needs an isolated interior peak"));
    }
    let scale = turns.iter().fold(0.0_f64, |a, v| a.max(v.to_f64().abs()));
    let [a, b, _] = m;
    let (mut j, mut uncertainty) = (0.0, 0.0);
    for (index, _) in turns.iter().enumerate() {
        let (t, w) = coordinate(j, n);
        let t = TAU * t / n;
        let (s, c) = libm::sincos(frequency * t);
        let mixed = 2.0 * w * (t * (-s * a.0 - c * a.1) + c * b.0 - s * b.1);
        let sd = std_dev
            .get(if std_dev.len() == 1 { 0 } else { index })
            .ok_or_else(|| bad("std_dev", "wrong length"))?
            .to_f64();
        uncertainty = libm::hypot(uncertainty, mixed / curvature * (sd / scale) / n);
        j += 1.0;
    }
    let uncertainty = T::from_f64(uncertainty);
    if !uncertainty.is_finite() {
        return Err(Error::Overflow {
            function: "beam_tune_u",
        });
    }
    Ok((value, uncertainty))
}

#[rustfmt::skip]
#[path = "generated/tune.rs"]
mod forms;
pub use forms::*;
