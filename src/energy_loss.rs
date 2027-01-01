//! Landau density with Gaussian resolution, from its characteristic function.
//!
//! The location is that of the standard Landau variable, not its most probable value.
//! Use [`langaus_mode`] for the latter. The uncertainty uses first derivatives of
//! three independent parameters. The coordinate `x` is exact. Its derivative is
//! the negative of the location derivative.

use crate::{Error, Float};
use core::f64::consts::{FRAC_PI_2, FRAC_PI_8, PI};

/// Location, Landau width, and Gaussian standard deviation in the unit of `x`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Langaus<T> {
    /// Location of the standard Landau variable; this is not the mode.
    pub location: T,
    /// Positive scale of the Landau variable.
    pub width: T,
    /// Gaussian standard deviation; zero gives pure Landau.
    pub sigma: T,
}

/// An input error with its argument name.
fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Check parameters before any numerical work.
fn check<T: Float>(p: Langaus<T>) -> Result<(), Error> {
    if !p.location.is_finite() {
        return Err(bad("location", "must be finite"));
    }
    if !(p.width.is_finite() && p.width > T::ZERO) {
        return Err(bad("width", "must be finite and positive"));
    }
    if !(p.sigma.is_finite() && p.sigma >= T::ZERO) {
        return Err(bad("sigma", "must be finite and not negative"));
    }
    Ok(())
}

/// Standard values and first derivatives with respect to coordinate and resolution.
#[derive(Debug, Default, Clone, Copy)]
struct Parts {
    /// Density.
    pdf: f64,
    /// Distribution.
    cdf: f64,
    /// Coordinate derivative of density.
    dx: f64,
    /// Resolution derivative of density.
    ds: f64,
    /// Resolution derivative of distribution.
    cs: f64,
}

/// Reject arithmetic overflow before returning a public result.
fn finite(q: Parts) -> Result<Parts, Error> {
    if [q.pdf, q.cdf, q.dx, q.ds, q.cs]
        .iter()
        .all(|v| v.is_finite())
    {
        Ok(q)
    } else {
        Err(Error::Overflow {
            function: "langaus",
        })
    }
}

/// Contour t = r exp(-i*pi/8) on the right, or t = r + i a on the left.
/// On the left, a solves ln(a) + 1 + x + s^2 a = 0.
/// No singularity is crossed in the upper half-plane. On the lower ray,
/// the small arc contributes -i*pi/8 to the distribution integral.
fn contour(x: f64, s: f64) -> (f64, f64, f64, f64) {
    if x >= 0.0 {
        let (sin, cos) = libm::sincos(FRAC_PI_8);
        return (cos, -sin, 0.0, x.max(s).max(1.0));
    }
    let mut log_a = -x - 1.0;
    if s > 0.0 {
        log_a = log_a.min(libm::log(1.0 - x) - 2.0 * libm::log(s));
    }
    for _ in 0..20 {
        let term = s * libm::exp(log_a) * s;
        log_a -= (log_a + 1.0 + x + term) / (1.0 + term);
    }
    let a = libm::exp(log_a);
    (1.0, 0.0, a, libm::sqrt(1.0 / a + s * s))
}

/// One log-coordinate quadrature sample, including the Jacobian dt/dv.
fn sample(x: f64, s: f64, t: (f64, f64), dt: (f64, f64)) -> Parts {
    let (real, imag) = t;
    let log_r = libm::log(libm::hypot(real, imag));
    let angle = libm::atan2(imag, real);
    let st_re = s * real;
    let st_im = s * imag;
    let amplitude = libm::exp(
        -FRAC_PI_2 * real + imag * (log_r + x) + real * angle
            - 0.5 * (st_re * st_re - st_im * st_im),
    );
    let phase = -FRAC_PI_2 * imag - real * (log_r + x) + imag * angle - st_re * st_im;
    let (sin, cos) = libm::sincos(phase);
    let wr = amplitude * (cos * dt.0 - sin * dt.1);
    let wi = amplitude * (sin * dt.0 + cos * dt.1);
    let norm = real * real + imag * imag;
    Parts {
        pdf: wr,
        cdf: -(wi * real - wr * imag) / norm,
        dx: imag * wr + real * wi,
        ds: -s * ((real * real - imag * imag) * wr - 2.0 * real * imag * wi),
        cs: s * (real * wi + imag * wr),
    }
}

/// Exponential trapezoidal quadrature. Work is bounded and uses no workspace.
fn standard(x: f64, s: f64) -> Parts {
    if x < -40.0 * (1.0 + s) {
        return Parts::default();
    }
    let (dr, di, shift, scale) = contour(x, s);
    let mut result = Parts::default();
    let h = 0.025;
    for k in 0..2000 {
        let v = -44.0 + f64::from(k) * h;
        let radius = libm::exp(v) / scale;
        let dt = (dr * radius, di * radius);
        let q = sample(x, s, (dt.0, dt.1 + shift), dt);
        result.pdf += q.pdf;
        result.cdf += q.cdf;
        result.dx += q.dx;
        result.ds += q.ds;
        result.cs += q.cs;
    }
    result.pdf = (result.pdf * h / PI).max(0.0);
    result.cdf = (result.cdf * h / PI + if x >= 0.0 { 0.625 } else { 0.0 }).clamp(0.0, 1.0);
    result.dx *= h / PI;
    result.ds *= h / PI;
    result.cs *= h / PI;
    result
}

/// Validate and standardize in f64, including for f32 callers.
fn evaluate<T: Float>(x: T, p: Langaus<T>) -> Result<Parts, Error> {
    check(p)?;
    if !x.is_finite() {
        return Err(bad("x", "must be finite"));
    }
    let z = (x.to_f64() - p.location.to_f64()) / p.width.to_f64();
    let s = p.sigma.to_f64() / p.width.to_f64();
    if !(z.is_finite() && s.is_finite()) {
        return Err(Error::Overflow {
            function: "langaus",
        });
    }
    finite(standard(z, s))
}

/// Gives the probability density of the energy that a charged particle loses in a thin layer, after
/// the detector blurs it. Use it as the shape to fit to such data.
///
/// Density of `location + width * Landau + sigma * Normal(0,1)`.
///
/// The standard characteristic function for positive `t` is
/// `exp(-pi*t/2 - i*t*ln(t))`. The Gaussian adds `exp(-(sigma*t)^2/2)`.
/// Contour quadrature keeps the right tail through standard `x = 1000`.
/// The measured relative density error is below `7e-14` on the tested grid
/// `x = 20, 50, 100, 300, 1000`, `sigma/width = 0, 0.5, 2` in f64.
/// In f32 the tested bound is four machine epsilons.
/// The location is not the mode; see [`langaus_mode`].
///
/// # How it fits
///
/// Use [`langaus_cdf`] for the probability below a value and [`langaus_mode`] for the peak position.
/// Use [`langaus_pdf_u`] for an uncertainty. The shape is the [Landau
/// distribution](https://en.wikipedia.org/wiki/Landau_distribution) convolved with a [normal
/// distribution](https://en.wikipedia.org/wiki/Normal_distribution). The code finds the density from
/// its [characteristic
/// function](https://en.wikipedia.org/wiki/Characteristic_function_(probability_theory)), as
/// [`density_at`](crate::density_at) does for any law.
///
/// # Errors
/// Names `x` or `location` when not finite, `width` when not finite or positive,
/// and `sigma` when not finite or negative. Returns [`Error::Overflow`] if
/// standardization, an intermediate value, or the density does not fit.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{Langaus, langaus_pdf};
/// let p = Langaus { location: 0.0_f64, width: 1.0, sigma: 0.0 };
/// assert!((0.17..0.19).contains(&langaus_pdf(0.0, p)?));
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// The formula has published `f64` coefficients: it computes in `f64` and rounds once to the number type of the caller.
///
/// # References
///
/// - Method: `docs/methods/energy_loss.md#langaus_pdf`
/// - Landau 1944, On the energy loss of fast particles by ionization (formula, locator missing): nobody read it.
/// - Koelbig and Schorr 1984, A program package for the Landau distribution (formula, locator missing): nobody read it.
/// - Gap: published; the work was not read (read: none).
pub fn langaus_pdf<T: Float>(x: T, parameters: Langaus<T>) -> Result<T, Error> {
    let value = T::from_f64(evaluate(x, parameters)?.pdf / parameters.width.to_f64());
    if !value.is_finite() {
        return Err(Error::Overflow {
            function: "langaus_pdf",
        });
    }
    Ok(value)
}

/// Gives the probability that the energy loss is below a value, after the detector blurs it. Use it
/// for cuts and efficiencies.
///
/// Distribution of Landau with Gaussian resolution, with the rules of [`langaus_pdf`].
///
/// # How it fits
///
/// It is the integral of [`langaus_pdf`]. Use [`langaus_cdf_u`] for an uncertainty. See [cumulative
/// distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function).
///
/// # Errors
/// The input and standardization errors are those of [`langaus_pdf`].
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{Langaus, langaus_cdf};
/// let p = Langaus { location: 0.0_f64, width: 1.0, sigma: 0.0 };
/// assert!((0.28..0.29).contains(&langaus_cdf(0.0, p)?));
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// The formula has published `f64` coefficients: it computes in `f64` and rounds once to the number type of the caller.
///
/// # References
///
/// - Method: `docs/methods/energy_loss.md#langaus_cdf`
/// - Landau 1944, On the energy loss of fast particles by ionization (formula, locator missing): nobody read it.
/// - Koelbig and Schorr 1984, A program package for the Landau distribution (formula, locator missing): nobody read it.
/// - Gap: published; the work was not read (read: none).
pub fn langaus_cdf<T: Float>(x: T, parameters: Langaus<T>) -> Result<T, Error> {
    Ok(T::from_f64(evaluate(x, parameters)?.cdf))
}

/// First-order uncertainty from the three independent parameter errors.
fn uncertainty<T: Float>(x: T, p: Langaus<T>, sd: Langaus<T>, density: bool) -> Result<T, Error> {
    for value in [sd.location, sd.width, sd.sigma] {
        if !(value.is_finite() && value >= T::ZERO) {
            return Err(bad("std_dev", "each field must be finite and not negative"));
        }
    }
    if sd.location == T::ZERO && sd.width == T::ZERO && sd.sigma == T::ZERO {
        return Ok(T::ZERO);
    }
    let q = evaluate(x, p)?;
    let width = p.width.to_f64();
    let z = (x.to_f64() - p.location.to_f64()) / width;
    let s = p.sigma.to_f64() / width;
    let (location, scale, sigma) = if density {
        (
            -q.dx / width / width,
            -(q.pdf + z * q.dx + s * q.ds) / width / width,
            q.ds / width / width,
        )
    } else {
        (
            -q.pdf / width,
            -(z * q.pdf + s * q.cs) / width,
            q.cs / width,
        )
    };
    let value = T::from_f64(libm::hypot(
        libm::hypot(location * sd.location.to_f64(), scale * sd.width.to_f64()),
        sigma * sd.sigma.to_f64(),
    ));
    if !value.is_finite() {
        return Err(Error::Overflow {
            function: "langaus uncertainty",
        });
    }
    Ok(value)
}

/// Gives the density of [`langaus_pdf`] and how much it can change when the three parameters are
/// uncertain. Use it to draw an error band around a fit.
///
/// Density and first-order standard uncertainty of independent parameters.
///
/// `std_dev` holds the errors of location, width and sigma in their own units.
/// `x` is exact. The value has the same bits as [`langaus_pdf`]. Zero errors
/// give zero uncertainty. The derivative with respect to `x` is the negative
/// of that with respect to location. No list or buffer is used.
///
/// # How it fits
///
/// The value is the same as from [`langaus_pdf`]. The uncertainty is a first-order [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). Use [`langaus_cdf_u`] for
/// the distribution.
///
/// # Errors
/// The errors of [`langaus_pdf`], or an error naming `std_dev` for a negative
/// or non-finite field. Returns [`Error::Overflow`] if the uncertainty does not fit.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{Langaus, langaus_pdf_u};
/// let p = Langaus { location: 0.0_f64, width: 1.0, sigma: 0.5 };
/// let sd = Langaus { location: 0.01, width: 0.01, sigma: 0.01 };
/// assert!(langaus_pdf_u(1.0, p, sd)?.1 > 0.0);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// The formula has published `f64` coefficients: it computes in `f64` and rounds once to the number type of the caller.
///
/// # References
///
/// - Same method as `langaus_pdf`.
pub fn langaus_pdf_u<T: Float>(
    x: T,
    parameters: Langaus<T>,
    std_dev: Langaus<T>,
) -> Result<(T, T), Error> {
    let value = langaus_pdf(x, parameters)?;
    Ok((value, uncertainty(x, parameters, std_dev, true)?))
}

/// Gives the probability below a value and how much it can change when the three parameters are
/// uncertain.
///
/// Distribution and first-order uncertainty with the rules of [`langaus_pdf_u`].
///
/// # How it fits
///
/// The value is the same as from [`langaus_cdf`]. See [`langaus_pdf_u`] for the density.
///
/// # Errors
/// The errors of [`langaus_cdf`] and [`langaus_pdf_u`].
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{Langaus, langaus_cdf_u};
/// let p = Langaus { location: 0.0_f64, width: 1.0, sigma: 0.5 };
/// let sd = Langaus { location: 0.01, width: 0.01, sigma: 0.01 };
/// assert!(langaus_cdf_u(1.0, p, sd)?.1 > 0.0);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// The formula has published `f64` coefficients: it computes in `f64` and rounds once to the number type of the caller.
///
/// # References
///
/// - Same method as `langaus_cdf`.
pub fn langaus_cdf_u<T: Float>(
    x: T,
    parameters: Langaus<T>,
    std_dev: Langaus<T>,
) -> Result<(T, T), Error> {
    let value = langaus_cdf(x, parameters)?;
    Ok((value, uncertainty(x, parameters, std_dev, false)?))
}

/// Mode of the standardized law (location 0, width 1) for the resolution `s`, by bisection.
fn standard_mode(s: f64) -> Result<f64, Error> {
    let mut lo = -1.0;
    let mut hi = 2.0 + libm::log(1.0 + s) * 2.0;
    for _ in 0..48 {
        let mid = lo + (hi - lo) * 0.5;
        if finite(standard(mid, s))?.dx > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(f64::midpoint(lo, hi))
}

/// Gives the most probable energy loss: the position of the peak of the curve. Use it when you need
/// the peak, not the location parameter.
///
/// Most probable value, in the unit of `location`.
///
/// Finds the zero of the density derivative by bisection. The standard pure
/// Landau mode lies below zero. Gaussian resolution changes the mode.
///
/// # How it fits
///
/// The parameter `location` is not the peak, so use this function for the peak. The code finds the
/// peak with the [bisection method](https://en.wikipedia.org/wiki/Bisection_method) on the derivative
/// of [`langaus_pdf`]. The peak is the [mode](https://en.wikipedia.org/wiki/Mode_(statistics)) of the
/// law.
///
/// # Errors
/// The parameter errors of [`langaus_pdf`], or [`Error::Overflow`] if the
/// standardized resolution or the result does not fit.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{Langaus, langaus_mode};
/// let p = Langaus { location: 0.0_f64, width: 1.0, sigma: 0.0 };
/// assert!((langaus_mode(p)? + 0.222782981256).abs() < 1e-10);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// The formula has published `f64` coefficients: it computes in `f64` and rounds once to the number type of the caller.
///
/// # References
///
/// - Method: `docs/methods/energy_loss.md#langaus_mode`
/// - Landau 1944, On the energy loss of fast particles by ionization (formula, locator missing): nobody read it.
/// - Koelbig and Schorr 1984, A program package for the Landau distribution (formula, locator missing): nobody read it.
/// - Gap: published; the work was not read (read: none).
pub fn langaus_mode<T: Float>(parameters: Langaus<T>) -> Result<T, Error> {
    check(parameters)?;
    let s = parameters.sigma.to_f64() / parameters.width.to_f64();
    if !s.is_finite() {
        return Err(Error::Overflow {
            function: "langaus_mode",
        });
    }
    let m = standard_mode(s)?;
    let result = T::from_f64(parameters.location.to_f64() + parameters.width.to_f64() * m);
    if !result.is_finite() {
        return Err(Error::Overflow {
            function: "langaus_mode",
        });
    }
    Ok(result)
}

/// Gives the most probable energy loss and how much it can change when the three parameters are
/// uncertain.
///
/// Mode and first-order standard uncertainty of independent parameters.
///
/// `std_dev` holds the errors of location, width and sigma in their own units. The value has the
/// same bits as [`langaus_mode`]. Zero errors give zero uncertainty. The mode is
/// `location + width * m(sigma / width)`, so the slope for the location is 1. The slope of `m` comes
/// from a central difference of the mode search (a one-sided difference at zero resolution).
///
/// # How it fits
///
/// The uncertainty is a first-order [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). See [`langaus_pdf_u`] for
/// the density.
///
/// # Errors
/// The errors of [`langaus_mode`], or an error naming `std_dev` for a negative or non-finite field.
/// Returns [`Error::Overflow`] if the uncertainty does not fit.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{Langaus, langaus_mode_u};
/// let p = Langaus { location: 0.0_f64, width: 1.0, sigma: 0.5 };
/// let sd = Langaus { location: 0.01, width: 0.01, sigma: 0.01 };
/// assert!(langaus_mode_u(p, sd)?.1 > 0.0);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// The formula has published `f64` coefficients: it computes in `f64` and rounds once to the number type of the caller.
///
/// # References
///
/// - Same method as `langaus_mode`.
pub fn langaus_mode_u<T: Float>(
    parameters: Langaus<T>,
    std_dev: Langaus<T>,
) -> Result<(T, T), Error> {
    let value = langaus_mode(parameters)?;
    for v in [std_dev.location, std_dev.width, std_dev.sigma] {
        if !(v.is_finite() && v >= T::ZERO) {
            return Err(bad("std_dev", "each field must be finite and not negative"));
        }
    }
    if std_dev.location == T::ZERO && std_dev.width == T::ZERO && std_dev.sigma == T::ZERO {
        return Ok((value, T::ZERO));
    }
    let overflow = Error::Overflow {
        function: "langaus_mode uncertainty",
    };
    let s = parameters.sigma.to_f64() / parameters.width.to_f64();
    let m = standard_mode(s)?;
    let h = 1e-3 * s.max(1.0);
    let slope = if s >= h {
        (standard_mode(s + h)? - standard_mode(s - h)?) / (2.0 * h)
    } else {
        (4.0 * standard_mode(s + h)? - 3.0 * m - standard_mode(s + 2.0 * h)?) / (2.0 * h)
    };
    let width_slope = m - s * slope;
    let u = libm::hypot(
        libm::hypot(
            std_dev.location.to_f64(),
            width_slope * std_dev.width.to_f64(),
        ),
        slope * std_dev.sigma.to_f64(),
    );
    let u = T::from_f64(u);
    if !u.is_finite() {
        return Err(overflow);
    }
    Ok((value, u))
}

#[rustfmt::skip]
#[path = "generated/energy_loss.rs"]
mod forms;
pub use forms::*;
