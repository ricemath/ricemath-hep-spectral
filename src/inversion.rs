//! Density and distribution from a characteristic function, with an error value.
//!
//! The Gil-Pelaez formulas give, for a characteristic function `phi`,
//! `f(x) = 1/pi * integral_0^inf Re(exp(-i t x) phi(t)) dt` and
//! `F(x) = 1/2 - 1/pi * integral_0^inf Im(exp(-i t x) phi(t)) / t dt`.
//!
//! The integral is cut into panels. Each panel is at most `6 / |x|` wide, so a panel holds a bounded
//! phase. From `t = 4` on a panel is a quarter of its start, so a slowly falling `phi` needs few
//! panels. A 16-point Gauss-Legendre rule runs on each panel. The error value of a panel is the gap
//! between the rule on the whole panel and the rule on its two halves. The sum of the halves is
//! the result. The error value adds a rounding term and an estimate of the cut tail. The tail
//! estimate assumes that `|phi|` falls like a power or faster, and that the integrand oscillates
//! with the frequency `|x|`. The estimate carries a safety factor of 2.
//!
//! The function `phi` gives the real and the imaginary part of `phi(t)` for `t >= 0`.

use crate::{Error, Float};

/// A value with its error value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inverted<T> {
    /// The result.
    pub value: T,
    /// An estimate of the largest absolute error of `value`. It is never negative.
    pub error: T,
}

/// The limits of an inversion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InversionLimits<T> {
    /// The tail estimate at which the integration stops. It must be finite and above 0.
    pub tolerance: T,
    /// The largest `t` of the integral. It must be finite and above 0.
    pub t_max: T,
    /// The largest number of panels. It must be at least 1.
    pub max_panels: usize,
}

/// The positive nodes and the weights of the 16-point Gauss-Legendre rule on `[-1, 1]`.
fn rule() -> [(f64, f64); 8] {
    core::array::from_fn(|i| {
        let k = f64::from(u8::try_from(i).unwrap_or(0));
        let mut z = libm::cos(core::f64::consts::PI * (k + 0.75) / 16.5);
        let mut dp = 1.0;
        for _ in 0..8 {
            let (mut p0, mut p1) = (1.0, z);
            for j in 2..=16_u8 {
                let j = f64::from(j);
                let p2 = ((2.0 * j - 1.0) * z * p1 - (j - 1.0) * p0) / j;
                p0 = p1;
                p1 = p2;
            }
            dp = 16.0 * (z * p1 - p0) / (z * z - 1.0);
            z -= p1 / dp;
        }
        (z, 2.0 / ((1.0 - z * z) * dp * dp))
    })
}

/// Which integral.
#[derive(Clone, Copy)]
enum Kind {
    Density,
    Distribution,
}

/// The sum of a rule on `[a, b]`, and the rounding term.
fn panel<T: Float, F: Fn(T) -> (T, T)>(
    phi: &F,
    kind: Kind,
    x: T,
    nodes: &[(f64, f64); 8],
    a: f64,
    b: f64,
) -> Result<(f64, f64), Error> {
    let (mid, half) = (f64::midpoint(a, b), 0.5 * (b - a));
    let (mut sum, mut round) = (0.0, 0.0);
    for &(z, w) in nodes {
        for side in [-1.0, 1.0] {
            let t = T::from_f64(mid + side * half * z);
            let (re, im) = phi(t);
            if !re.is_finite() || !im.is_finite() {
                return Err(Error::InvalidInput {
                    name: "phi",
                    reason: "returned a value that is not finite",
                });
            }
            let (s, c) = (t * x).sin_cos();
            let (re, im, s, c, tt) = (re.to_f64(), im.to_f64(), s.to_f64(), c.to_f64(), t.to_f64());
            let f = match kind {
                Kind::Density => c * re + s * im,
                Kind::Distribution => (c * im - s * re) / tt,
            };
            let weight = w * half;
            sum += weight * f;
            let size = libm::hypot(re, im)
                / if matches!(kind, Kind::Density) {
                    1.0
                } else {
                    tt
                };
            round += weight * size * (4.0 + tt * x.to_f64().abs());
        }
    }
    Ok((sum, round))
}

/// The estimate of the tail beyond `a`.
fn tail<T: Float, F: Fn(T) -> (T, T)>(phi: &F, kind: Kind, x: f64, a: f64) -> f64 {
    let size = |t: f64| {
        let (re, im) = phi(T::from_f64(t));
        libm::hypot(re.to_f64(), im.to_f64())
    };
    let (top, half) = (size(a), size(0.5 * a));
    if top.is_nan() {
        return f64::INFINITY;
    }
    if top <= 0.0 {
        return 0.0;
    }
    let power = if half > top {
        (libm::log(half / top) / core::f64::consts::LN_2).max(1.01)
    } else {
        1.01
    };
    let slow = match kind {
        Kind::Density => a / (power - 1.0),
        Kind::Distribution => 1.0 / power,
    };
    let fast = match kind {
        Kind::Density => 1.0 / x.abs(),
        Kind::Distribution => 1.0 / (a * x.abs()),
    };
    2.0 * top * if fast < slow { fast } else { slow }
}

/// The Gil-Pelaez integral: its value (before the final `1/pi`) and its error value.
fn integrate<T: Float, F: Fn(T) -> (T, T)>(
    phi: F,
    kind: Kind,
    x: T,
    limits: &InversionLimits<T>,
) -> Result<Inverted<T>, Error> {
    if !x.is_finite() {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    let positive = |v: T| v.is_finite() && v > T::ZERO;
    if !positive(limits.tolerance) {
        return Err(Error::InvalidInput {
            name: "limits",
            reason: "tolerance must be finite and above 0",
        });
    }
    if !positive(limits.t_max) {
        return Err(Error::InvalidInput {
            name: "limits",
            reason: "t_max must be finite and above 0",
        });
    }
    if limits.max_panels == 0 {
        return Err(Error::InvalidInput {
            name: "limits",
            reason: "max_panels must be at least 1",
        });
    }
    let nodes = rule();
    let (xf, t_max) = (x.to_f64(), limits.t_max.to_f64());
    let tolerance = limits.tolerance.to_f64() * core::f64::consts::PI;
    let (mut a, mut sum, mut gap, mut round) = (0.0_f64, 0.0, 0.0, 0.0);
    let mut tail_value = f64::INFINITY;
    for _ in 0..limits.max_panels {
        let mut width = if a < 4.0 { 1.0 } else { 0.25 * a };
        if xf != 0.0 {
            width = width.min(6.0 / xf.abs());
        }
        let b = (a + width).min(t_max);
        let m = f64::midpoint(a, b);
        let (whole, r0) = panel(&phi, kind, x, &nodes, a, b)?;
        let (left, r1) = panel(&phi, kind, x, &nodes, a, m)?;
        let (right, r2) = panel(&phi, kind, x, &nodes, m, b)?;
        sum += left + right;
        gap += (whole - left - right).abs();
        round += r1 + r2 + r0;
        a = b;
        tail_value = tail::<T, F>(&phi, kind, xf, a);
        if a >= t_max {
            break;
        }
        if tail_value <= tolerance && a >= 1.0 {
            break;
        }
    }
    if a < t_max && tail_value > tolerance {
        // The panel limit ended the run: the tail is a bound that the result must carry.
        tail_value = tail_value.max(tolerance);
    }
    let eps = T::EPSILON.to_f64();
    let error = (gap + tail_value + eps * round) / core::f64::consts::PI;
    let part = sum / core::f64::consts::PI;
    let value = match kind {
        Kind::Density => part,
        Kind::Distribution => 0.5 - part,
    };
    let error = error + eps * value.abs();
    let result = Inverted {
        value: T::from_f64(value),
        error: T::from_f64(error),
    };
    // A `t_max` near zero or a huge `x` can give a value that is not a number: give an error, not NaN.
    if result.value.is_finite() && result.error.is_finite() {
        Ok(result)
    } else {
        Err(Error::Overflow {
            function: match kind {
                Kind::Density => "density_at",
                Kind::Distribution => "distribution_at",
            },
        })
    }
}

/// Computes the probability density of a random variable at one point, when you know only its
/// characteristic function. It also gives an error value.
///
/// The density at `x` of the law with the characteristic function `phi`.
///
/// Rule: the Gil-Pelaez integral for the density, with panels of Gauss-Legendre as in the module
/// text. `phi(t)` gives `(Re, Im)` for `t >= 0`. The error value is the estimate of the largest
/// absolute error. When `limits.max_panels` or `limits.t_max` ends the run, the result still
/// comes with its error value.
///
/// # How it fits
///
/// Use [`distribution_at`] for the probability below the point. The method uses the Gil-Pelaez
/// formula for the [characteristic
/// function](https://en.wikipedia.org/wiki/Characteristic_function_(probability_theory)) and
/// [Gauss-Legendre quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature).
/// [`langaus_pdf`](crate::langaus_pdf) is a fast special case for the Landau law.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `x` when `x` is not finite, with the name `limits` when
/// a limit breaks its rule, and with the name `phi` when `phi` gives a value that is not finite.
/// [`Error::Overflow`] when the value or its error value does not fit in `T`.
///
/// # Examples
///
/// ```
/// use ricemath_hep_spectral::{InversionLimits, density_at};
///
/// let limits = InversionLimits { tolerance: 1e-10, t_max: 40.0, max_panels: 10_000 };
/// let r = density_at(|t: f64| ((-0.5 * t * t).exp(), 0.0), 0.0, &limits)?;
/// assert!((r.value - 0.398_942_280_401_432_7).abs() <= r.error + 1e-14);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/inversion.md#density_at`
/// - Gil-Pelaez 1951, Note on the inversion theorem (formula, locator missing): nobody read it.
/// - Gap: published; the work was not read (read: none).
pub fn density_at<T: Float, F: Fn(T) -> (T, T)>(
    phi: F,
    x: T,
    limits: &InversionLimits<T>,
) -> Result<Inverted<T>, Error> {
    integrate(phi, Kind::Density, x, limits)
}

/// Computes the probability that a random variable is below a point, when you know only its
/// characteristic function. It also gives an error value.
///
/// The distribution function at `x` of the law with the characteristic function `phi`.
///
/// Rule: `F(x) = 1/2 - 1/pi * integral_0^inf Im(exp(-i t x) phi(t)) / t dt`. The arguments, the
/// error value and the errors are as for [`density_at`].
///
/// # How it fits
///
/// Use [`density_at`] for the density. The arguments and the error value are the same. The method
/// uses the Gil-Pelaez formula for the [characteristic
/// function](https://en.wikipedia.org/wiki/Characteristic_function_(probability_theory)). See also
/// [`langaus_cdf`](crate::langaus_cdf).
///
/// # Errors
///
/// As for [`density_at`].
///
/// # Examples
///
/// ```
/// use ricemath_hep_spectral::{InversionLimits, distribution_at};
///
/// let limits = InversionLimits { tolerance: 1e-10, t_max: 40.0, max_panels: 10_000 };
/// let r = distribution_at(|t: f64| ((-0.5 * t * t).exp(), 0.0), 0.0, &limits)?;
/// assert!((r.value - 0.5).abs() <= r.error + 1e-14);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/inversion.md#distribution_at`
/// - Gil-Pelaez 1951, Note on the inversion theorem (formula, locator missing): nobody read it.
/// - Gap: published; the work was not read (read: none).
pub fn distribution_at<T: Float, F: Fn(T) -> (T, T)>(
    phi: F,
    x: T,
    limits: &InversionLimits<T>,
) -> Result<Inverted<T>, Error> {
    integrate(phi, Kind::Distribution, x, limits)
}

#[rustfmt::skip]
#[path = "generated/inversion.rs"]
mod forms;
pub use forms::*;
