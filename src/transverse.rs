//! Ogata's double exponential rule for the order-zero Hankel integral.
use crate::pulse::filter_support::bad;
use crate::{Error, Float, Inverted};
use core::f64::consts::PI;

/// `J_n` for n=0 or 1, from the power series and the large-argument expansion.
fn bessel(x: f64, order: u32) -> f64 {
    if x < 12.0 {
        let mut term = if order == 0 { 1.0 } else { x / 2.0 };
        let (mut sum, mut correction) = (term, 0.0);
        for k in 1..80_u32 {
            term *= -0.25 * x * x / (f64::from(k) * f64::from(k + order));
            let y = term - correction;
            let next = sum + y;
            correction = (next - sum) - y;
            sum = next;
            if term.abs() < f64::EPSILON * sum.abs() {
                break;
            }
        }
        return sum;
    }
    let mu = 4.0 * f64::from(order * order);
    let (mut p, mut q, mut term) = (1.0, 0.0, 1.0_f64);
    for k in 1..80_u32 {
        let odd = f64::from(2 * k - 1);
        let next = term * (mu - odd * odd) / (8.0 * f64::from(k) * x);
        if next.abs() > term.abs() {
            break;
        }
        term = next;
        match k % 4 {
            0 => p += term,
            1 => q += term,
            2 => p -= term,
            _ => q -= term,
        }
        if term.abs() < f64::EPSILON {
            break;
        }
    }
    let (s, c) = libm::sincos(x - (f64::from(order) / 2.0 + 0.25) * PI);
    libm::sqrt(2.0 / (PI * x)) * (p * c - q * s)
}

/// A positive zero of `J_0`, refined from its large-index expansion.
fn zero(k: u32) -> f64 {
    let beta = (f64::from(k) - 0.25) * PI;
    let mut z = beta + 1.0 / (8.0 * beta) - 31.0 / (384.0 * beta * beta * beta);
    for _ in 0..5 {
        z += bessel(z, 0) / bessel(z, 1);
    }
    z
}

/// The Ogata sum, its absolute sum and the last few terms.
fn sum<T: Float, F: Fn(T) -> T>(
    f: &F,
    q: f64,
    h: f64,
    terms: u32,
) -> Result<(f64, f64, f64), Error> {
    let (mut value, mut absolute, mut tail) = (0.0, 0.0, 0.0);
    for k in 1..=terms {
        let z = zero(k);
        let t = h * z / PI;
        // Beyond this point tanh(pi sinh(t)/2) rounds to one. J_0(z) is zero.
        if t > 3.2 {
            break;
        }
        let sh = 0.5 * (libm::exp(t) - libm::exp(-t));
        let ch = f64::midpoint(libm::exp(t), libm::exp(-t));
        let e = libm::exp(-PI * sh);
        let th = (1.0 - e) / (1.0 + e);
        let derivative = th + t * 2.0 * PI * ch * e / ((1.0 + e) * (1.0 + e));
        let x = z * th;
        let b = T::from_f64(x / q);
        if !b.is_finite() {
            return Err(bad("q", "nodes must fit the sample type"));
        }
        if x <= 0.0 {
            return Err(bad("step", "nodes must be above zero"));
        }
        let sample = f(b);
        if !sample.is_finite() {
            return Err(bad("f", "must return finite values"));
        }
        let j1 = bessel(z, 1);
        let part = 2.0 * derivative / (z * j1 * j1) * bessel(x, 0) * (x / q) * sample.to_f64() / q;
        value += part;
        absolute += part.abs();
        if k > terms.saturating_sub(8) {
            tail += part.abs();
        }
    }
    Ok((value, absolute, tail))
}

/// Computes the integral that turns a function of impact distance b into a function of transverse
/// momentum q (an order-zero Hankel transform), with an error estimate. Use it in transverse-momentum
/// resummation.
///
/// Computes `integral_0^infinity b f(b) J_0(q b) db` with Ogata's rule.
///
/// `q` and `step` must be finite and positive; `terms` is a positive u32-sized
/// limit on nodes per sum. The callback must return finite values and decay
/// enough for the integral to exist. Smaller steps need more terms.
/// Two sums use `step` and `step/2`, each with at most `terms` nodes.
/// The finer sum is returned. Its error estimate adds their gap, the absolute
/// last eight terms and a rounding term. This is not a bound for arbitrary
/// callbacks. Check convergence with more terms and smaller steps.
/// Work is in f64; callback arguments and results use T. No buffer is needed.
///
/// # How it fits
///
/// The error estimate is not a bound. Check convergence with a smaller `step` and more `terms`. The
/// method is Ogata's rule for the [Hankel transform](https://en.wikipedia.org/wiki/Hankel_transform)
/// of [Bessel functions](https://en.wikipedia.org/wiki/Bessel_function). Compare with [`density_at`](crate::density_at)
/// for an inversion from a characteristic function.
///
/// # Errors
/// Names `q`, `step`, `terms` or `f` when its rule fails. Arithmetic that does
/// not fit returns [`Error::Overflow`]. Errors do not change caller data.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::transverse_momentum;
/// let integral = transverse_momentum(|b: f64| libm::exp(-b*b/2.0),
///     1.0, 0.001, 4096)?;
/// assert!((integral.value-libm::exp(-0.5)).abs() < 1e-9);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/transverse.md#transverse_momentum`
/// - Ogata 2005, Numerical integration formulas based on the Bessel functions (formula, locator missing): nobody read it.
/// - Gap: published; the work was not read (read: none).
pub fn transverse_momentum<T: Float>(
    f: impl Fn(T) -> T,
    q: T,
    step: T,
    terms: usize,
) -> Result<Inverted<T>, Error> {
    if !q.is_finite() || q <= T::ZERO {
        return Err(bad("q", "must be finite and above zero"));
    }
    if !step.is_finite() || step <= T::ZERO {
        return Err(bad("step", "must be finite and above zero"));
    }
    let count = u32::try_from(terms)
        .ok()
        .filter(|&n| n > 0)
        .ok_or_else(|| bad("terms", "must be positive and fit u32"))?;
    let (coarse, _, _) = sum::<T, _>(&f, q.to_f64(), step.to_f64(), count)?;
    let (fine, absolute, tail) = sum::<T, _>(&f, q.to_f64(), step.to_f64() / 2.0, count)?;
    let value = T::from_f64(fine);
    let error = T::from_f64((fine - coarse).abs() + tail + 64.0 * T::EPSILON.to_f64() * absolute);
    if !value.is_finite() || !error.is_finite() {
        return Err(Error::Overflow {
            function: "transverse_momentum",
        });
    }
    Ok(Inverted { value, error })
}

#[rustfmt::skip]
#[path = "generated/transverse.rs"]
mod forms;
pub use forms::*;
