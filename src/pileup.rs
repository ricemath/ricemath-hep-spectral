//! The energy of a random number of deposits (compound Poisson), with uncertainties.
//!
//! The number of deposits is Poisson with a mean `mean`. Each deposit has the discrete law `single`
//! on the grid `0, 1, 2, ...`. The law of the sum `g` has the transform `exp(mean (phi - 1))`,
//! where `phi` is the transform of `single`. [`compound_poisson`] computes it with an FFT on a padded
//! grid. [`compound_poisson_panjer`] uses the recursion of Panjer, which is exact in order.
//!
//! The sum has no upper end, so what is above the grid would wrap round. The FFT version tilts the
//! input with the factor `exp(-8 k / m)` (`m` is the padded length, at least four times the longer
//! of `out` and `single`) and removes the factor after the inverse transform. The wrapped part of
//! the result is then at most `exp(-8)` times the probability above `m`. The tilt costs a factor
//! of at most `exp(2)` in rounding error.
//!
//! Uncertainties ([`compound_poisson_u`]) use the first derivative. With a probability `p_j` the
//! derivative is `mean * g_(k-j)`. With the mean it is the convolution of `single - delta_0` with
//! `g`. The errors of the mean and of each probability are independent. The result is not linear
//! in the inputs, so the variance is a first-order value.

use crate::{Error, Float};

/// The most twiddles that one stage keeps on the stack.
const TWIDDLES: usize = 64;

/// In-place FFT of a power-of-two length. The inverse is not scaled.
fn fft<T: Float>(re: &mut [T], im: &mut [T], inverse: bool) {
    let m = re.len().min(im.len());
    let mut j = 0;
    for i in 1..m {
        let mut bit = m >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2;
    while len <= m {
        let half = len / 2;
        let mut first = 0;
        while first < half {
            // Up to TWIDDLES twiddles of this stage, computed once on the stack and then used by
            // every block of the stage. The values are those of the butterfly with the same k.
            let count = (half - first).min(TWIDDLES);
            let mut twiddle = [(T::ZERO, T::ZERO); TWIDDLES];
            for (q, slot) in twiddle.iter_mut().take(count).enumerate() {
                let angle = sign * core::f64::consts::TAU * index_f64(first + q) / index_f64(len);
                let (s, c) = T::from_f64(angle).sin_cos();
                *slot = (c, s);
            }
            let blocks = re.chunks_exact_mut(len).zip(im.chunks_exact_mut(len));
            for (br, bi) in blocks {
                let (ar, cr) = br.split_at_mut(half);
                let (ai, ci) = bi.split_at_mut(half);
                let xs = ar.iter_mut().skip(first).zip(ai.iter_mut().skip(first));
                let ys = cr.iter_mut().skip(first).zip(ci.iter_mut().skip(first));
                for (((xr, xi), (yr, yi)), &(c, s)) in xs.zip(ys).zip(twiddle.iter()).take(count) {
                    let tr = *yr * c - *yi * s;
                    let ti = *yr * s + *yi * c;
                    *yr = *xr - tr;
                    *yi = *xi - ti;
                    *xr = *xr + tr;
                    *xi = *xi + ti;
                }
            }
            first += count;
        }
        len *= 2;
    }
}

/// A grid index as `f64` (exact below 2^32).
fn index_f64(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(u32::MAX))
}

/// The strength of the tilt: the wrapped part is at most `exp(-TILT)` of the tail.
const TILT: f64 = 8.0;
/// The largest padded length: 2^30 points.
const MAX_LEN: usize = 1 << 30;

/// An input error.
fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// A length error for an empty slice.
fn empty(name: &'static str) -> Error {
    Error::Length {
        name,
        expected: 1,
        found: 0,
    }
}

/// Checks the mean and the probabilities.
fn check<T: Float>(mean: T, single: &[T], out_len: usize) -> Result<(), Error> {
    if !(mean.is_finite() && mean >= T::ZERO) {
        return Err(bad("mean", "must be finite and not negative"));
    }
    if single.is_empty() {
        return Err(empty("single"));
    }
    if !single.iter().all(|p| p.is_finite() && *p >= T::ZERO) {
        return Err(bad("single", "must be finite and not negative"));
    }
    if out_len == 0 {
        return Err(empty("out"));
    }
    Ok(())
}

/// The padded length for `n` outputs and `s` probabilities.
fn padded(n: usize, s: usize) -> Result<usize, Error> {
    let need = n.max(s).saturating_mul(4);
    let mut m = 4;
    while m < need {
        m = m
            .checked_mul(2)
            .filter(|&v| v <= MAX_LEN)
            .ok_or(Error::Overflow {
                function: "compound_poisson",
            })?;
    }
    Ok(m)
}

/// Tells how long the `scratch` buffer of [`compound_poisson`] and [`compound_poisson_u`] must be.
/// Call it before you allocate the buffer.
///
/// The length of `scratch` that [`compound_poisson`] and [`compound_poisson_u`] need.
///
/// # How it fits
///
/// Pass its result as the length of `scratch` in [`compound_poisson`] or [`compound_poisson_u`].
/// [`compound_poisson_panjer`] needs no buffer.
///
/// # Errors
/// [`Error::Length`] when `n` is 0 or `single_len` is 0; [`Error::Overflow`] when the padded grid
/// has more than 2^30 points.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::compound_poisson_scratch_len;
/// assert_eq!(compound_poisson_scratch_len(40, 4)?, 2 * 256);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/pileup.md#compound_poisson`
/// - Panjer 1981, Recursive evaluation of a family of compound distributions (formula, locator missing): nobody read it.
/// - Gap: published; the work was not read (read: none).
pub fn compound_poisson_scratch_len(n: usize, single_len: usize) -> Result<usize, Error> {
    if n == 0 {
        return Err(empty("out"));
    }
    if single_len == 0 {
        return Err(empty("single"));
    }
    Ok(2 * padded(n, single_len)?)
}

/// Gives the probabilities of each total energy when a random, Poisson-distributed number of
/// particles each deposit energy. Use it to model pileup.
///
/// The law of the sum of a Poisson number of deposits, by FFT with a tilt.
///
/// `out[k]` is the probability that the sum is `k`. The result above `out.len()` is not returned.
/// The error from the wrap is at most `exp(-8)` times the probability above the padded length.
/// `mean` is finite and not negative; `single` is not empty, finite and not negative (it need not
/// sum to 1; the result is then the transform `exp(mean (phi - 1))`).
///
/// # How it fits
///
/// Use [`compound_poisson_scratch_len`] to size `scratch`. [`compound_poisson_panjer`] gives the same
/// law by a recursion that needs no buffer. [`compound_poisson_u`] adds uncertainties. The law is a
/// [compound Poisson distribution](https://en.wikipedia.org/wiki/Compound_Poisson_distribution). The
/// code uses the [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform).
///
/// # Errors
/// [`Error::InvalidInput`] naming `mean` or `single`; [`Error::Length`] naming `out` (empty),
/// `single` (empty) or `scratch` (shorter than [`compound_poisson_scratch_len`]);
/// [`Error::Overflow`] when the padded grid is too large.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{compound_poisson, compound_poisson_scratch_len};
/// let mut out = [0.0_f64; 3];
/// let mut scratch = vec![0.0; compound_poisson_scratch_len(3, 2)?];
/// compound_poisson(1.0, &[0.0, 1.0], &mut out, &mut scratch)?;
/// // Each deposit has size 1: the sum is Poisson(1).
/// assert!((out[1] - (-1.0_f64).exp()).abs() < 1e-12);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
pub fn compound_poisson<T: Float>(
    mean: T,
    single: &[T],
    out: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    check(mean, single, out.len())?;
    let m = padded(out.len(), single.len())?;
    let found = scratch.len();
    let work = scratch.get_mut(..2 * m).ok_or(Error::Length {
        name: "scratch",
        expected: 2 * m,
        found,
    })?;
    let (re, im) = work.split_at_mut(m);
    let rate = TILT / index_f64(m);
    re.fill(T::ZERO);
    im.fill(T::ZERO);
    for (k, (r, p)) in re.iter_mut().zip(single).enumerate() {
        *r = *p * T::from_f64(-rate * index_f64(k)).exp();
    }
    fft(re, im, false);
    for (r, i) in re.iter_mut().zip(im.iter_mut()) {
        let magnitude = (mean * (*r - T::ONE)).exp();
        let (s, c) = (mean * *i).sin_cos();
        *r = magnitude * c;
        *i = magnitude * s;
    }
    fft(re, im, true);
    let scale = T::ONE / T::from_f64(index_f64(m));
    let value = |k: usize, r: T| r * scale * T::from_f64(rate * index_f64(k)).exp();
    // A mean near the largest number gives values that are not numbers: give an error, not NaN.
    if re
        .iter()
        .take(out.len())
        .enumerate()
        .any(|(k, r)| !value(k, *r).is_finite())
    {
        return Err(Error::Overflow {
            function: "compound_poisson",
        });
    }
    for (k, (o, r)) in out.iter_mut().zip(re.iter()).enumerate() {
        *o = value(k, *r);
    }
    Ok(())
}

/// Gives the probabilities of each total energy when a random, Poisson-distributed number of
/// particles each deposit energy. This version needs no buffer.
///
/// The law of the sum of a Poisson number of deposits, by the recursion of Panjer.
///
/// `g_0 = exp(mean (p_0 - 1))` and `g_k = (mean / k) * sum over j of j p_j g_(k-j)`. The recursion
/// is exact in order and needs no scratch. For `p_0 < 1`, the largest supported mean is the
/// largest value for which `exp(mean * (p_0 - 1))` is nonzero in `T`. A larger mean returns
/// [`Error::Overflow`]. This limit depends on `T` and `p_0`; nonzero subnormal starts are accepted.
///
/// # How it fits
///
/// It computes the same law as [`compound_poisson`]. Use [`compound_poisson`] when the starting
/// probability underflows. The method is the [Panjer recursion](https://en.wikipedia.org/wiki/Panjer_recursion).
///
/// # Errors
/// [`Error::InvalidInput`] naming `mean` or `single`; [`Error::Length`] naming `out` or `single`
/// when it is empty. [`Error::Overflow`] when the starting probability rounds to zero, or when a
/// result does not fit in `T`. Other errors leave `out` unchanged.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::compound_poisson_panjer;
/// let mut out = [0.0_f64; 3];
/// compound_poisson_panjer(1.0, &[0.0, 1.0], &mut out)?;
/// assert!((out[2] - (-1.0_f64).exp() / 2.0).abs() < 1e-15);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/pileup.md#compound_poisson_panjer`
/// - Panjer 1981, Recursive evaluation of a family of compound distributions (formula, locator missing): nobody read it.
/// - Gap: published; the work was not read (read: none).
pub fn compound_poisson_panjer<T: Float>(
    mean: T,
    single: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    check(mean, single, out.len())?;
    let first = single.first().copied().unwrap_or(T::ZERO);
    let start = (mean * (first - T::ONE)).exp();
    if start == T::ZERO {
        return Err(Error::Overflow {
            function: "compound_poisson_panjer",
        });
    }
    if let Some(g0) = out.first_mut() {
        *g0 = start;
    }
    for k in 1..out.len() {
        let (done, rest) = out.split_at_mut(k);
        let mut acc = T::ZERO;
        for (j, p) in single.iter().enumerate().skip(1).take(k) {
            let g = done.get(k - j).copied().unwrap_or(T::ZERO);
            acc = acc + T::from_f64(index_f64(j)) * *p * g;
        }
        if let Some(slot) = rest.first_mut() {
            *slot = mean / T::from_f64(index_f64(k)) * acc;
        }
    }
    if out.iter().any(|v| !v.is_finite()) {
        return Err(Error::Overflow {
            function: "compound_poisson_panjer",
        });
    }
    Ok(())
}

/// Gives the pileup probabilities of [`compound_poisson`] and an uncertainty for each one. Use it
/// when the mean or the single-deposit probabilities have errors.
///
/// [`compound_poisson`] with the standard uncertainty of each output.
///
/// `std_mean` is the standard uncertainty of `mean`. `std_single` has one value for each
/// probability, or one value for all. The errors are independent. The variance is a first-order
/// value from the derivatives (see the module text). `out` has the same bits as from
/// [`compound_poisson`]. A `std_dev` of zeros gives zero.
///
/// # How it fits
///
/// The values are the same as from [`compound_poisson`]. Use [`compound_poisson_scratch_len`] to size
/// `scratch`. The uncertainty is a first-order [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// As [`compound_poisson`], and [`Error::InvalidInput`] or [`Error::Length`] naming `std_dev` when
/// a value is negative or not finite, or `std_single` has a wrong length; [`Error::Length`] naming
/// `out_std_dev` when it is shorter than `out`.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{compound_poisson_u, compound_poisson_scratch_len};
/// let (mut out, mut sd) = ([0.0_f64; 3], [0.0_f64; 3]);
/// let mut scratch = vec![0.0; compound_poisson_scratch_len(3, 2)?];
/// compound_poisson_u(1.0, &[0.0, 1.0], 0.0, &[0.0], &mut out, &mut sd, &mut scratch)?;
/// assert_eq!(sd, [0.0; 3]);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Same method as `compound_poisson`.
pub fn compound_poisson_u<T: Float>(
    mean: T,
    single: &[T],
    std_mean: T,
    std_single: &[T],
    out: &mut [T],
    out_std_dev: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    check(mean, single, out.len())?;
    let ok = |s: &T| s.is_finite() && *s >= T::ZERO;
    if !ok(&std_mean) || !std_single.iter().all(ok) {
        return Err(bad("std_dev", "must be finite and not negative"));
    }
    if std_single.len() != single.len() && std_single.len() != 1 {
        return Err(Error::Length {
            name: "std_dev",
            expected: single.len(),
            found: std_single.len(),
        });
    }
    if out_std_dev.len() < out.len() {
        return Err(Error::Length {
            name: "out_std_dev",
            expected: out.len(),
            found: out_std_dev.len(),
        });
    }
    compound_poisson(mean, single, out, scratch)?;
    for (k, sd) in out_std_dev.iter_mut().take(out.len()).enumerate() {
        // Derivative with the mean: sum over j of single_j g_(k-j), minus g_k.
        let mut d_mean = -out.get(k).copied().unwrap_or(T::ZERO);
        let mut var = T::ZERO;
        for (j, p) in single.iter().enumerate().take(k + 1) {
            let g = out.get(k - j).copied().unwrap_or(T::ZERO);
            d_mean = d_mean + *p * g;
            let s = std_single
                .get(j)
                .or_else(|| std_single.first())
                .copied()
                .unwrap_or(T::ZERO);
            let d = mean * g * s;
            var = var + d * d;
        }
        let dm = d_mean * std_mean;
        *sd = (var + dm * dm).sqrt();
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/pileup.rs"]
mod forms;
pub use forms::*;
