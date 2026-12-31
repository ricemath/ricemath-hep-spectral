//! Resolution smearing of a density on a grid, with uncertainties.
//!
//! The smearing is linear in the density: `y = A x`. The matrix `A` is a circular convolution on a
//! zero-padded grid. The variance of the result is therefore exact:
//! `var(y_k) = sum over j of (A_kj std_dev_j)^2`, which is a convolution of the squared kernel with
//! the squared uncertainties. The errors of two samples are independent.
//!
//! What the smearing moves beyond the ends of the grid is lost. To renormalise, multiply the result
//! by the sum of the density over the sum of the result.

use crate::float::check_finite;
use crate::{Error, Float};

/// The largest padded length: 2^30 points.
const MAX_LEN: usize = 1 << 30;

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

/// An input error.
fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks a list of samples: not empty and finite.
fn check_samples<T: Float>(name: &'static str, v: &[T]) -> Result<(), Error> {
    if v.is_empty() {
        return Err(Error::Length {
            name,
            expected: 1,
            found: 0,
        });
    }
    if v.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(bad(name, "must be finite"))
    }
}

/// Checks `std_dev`: one value or one per sample, finite, not negative.
fn check_std<T: Float>(std_dev: &[T], n: usize) -> Result<(), Error> {
    if std_dev.len() != n && std_dev.len() != 1 {
        return Err(Error::Length {
            name: "std_dev",
            expected: n,
            found: std_dev.len(),
        });
    }
    if std_dev.iter().all(|s| s.is_finite() && *s >= T::ZERO) {
        Ok(())
    } else {
        Err(bad("std_dev", "must be finite and not negative"))
    }
}

/// The padded length: a power of two with at least `need` points.
fn padded(need: f64) -> Result<usize, Error> {
    let mut m = 2;
    while index_f64(m) < need {
        m = m
            .checked_mul(2)
            .filter(|&v| v <= MAX_LEN)
            .ok_or(Error::Overflow { function: "smear" })?;
    }
    Ok(m)
}

/// The padded length for a Gauss kernel: room for 8 sigma on each side.
fn gauss_len<T: Float>(n: usize, step: T, resolution: T) -> Result<usize, Error> {
    if !(step.is_finite() && step > T::ZERO) {
        return Err(bad("step", "must be finite and positive"));
    }
    if !(resolution.is_finite() && resolution >= T::ZERO) {
        return Err(bad("resolution", "must be finite and not negative"));
    }
    let pad = 16.0 * resolution.to_f64() / step.to_f64();
    padded(index_f64(n) + pad)
}

/// Tells how long the `scratch` buffer of [`smear`] and [`smear_u`] must be. Call it before you
/// allocate the buffer.
///
/// The length of `scratch` that [`smear`] and [`smear_u`] need for `n` samples.
///
/// # How it fits
///
/// Pass its result as the length of `scratch` in [`smear`] or [`smear_u`]. For a custom kernel use
/// [`smear_kernel_scratch_len`].
///
/// # Errors
/// [`Error::InvalidInput`] when `step` is not positive and finite or `resolution` is negative or
/// not finite; [`Error::Overflow`] when the padded grid has more than 2^30 points.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::smear_scratch_len;
/// assert_eq!(smear_scratch_len::<f64>(100, 0.25, 1.0)?, 4 * 256);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/smear.md#smear`
/// - No outside source is cited.
pub fn smear_scratch_len<T: Float>(n: usize, step: T, resolution: T) -> Result<usize, Error> {
    Ok(4 * gauss_len(n, step, resolution)?)
}

/// Tells how long the `scratch` buffer of [`smear_kernel`] and [`smear_kernel_u`] must be. Call it
/// before you allocate the buffer.
///
/// The length of `scratch` that [`smear_kernel`] and [`smear_kernel_u`] need.
///
/// # How it fits
///
/// Pass its result as the length of `scratch` in [`smear_kernel`] or [`smear_kernel_u`]. For a
/// Gaussian use [`smear_scratch_len`].
///
/// # Errors
/// [`Error::Overflow`] when the padded grid has more than 2^30 points.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::smear_kernel_scratch_len;
/// assert_eq!(smear_kernel_scratch_len(100, 5)?, 4 * 128);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/smear.md#smear_kernel`
/// - No outside source is cited.
pub fn smear_kernel_scratch_len(n: usize, kernel_len: usize) -> Result<usize, Error> {
    let need = index_f64(n) + index_f64(kernel_len);
    Ok(4 * padded(need)?)
}

/// What the kernel is.
#[derive(Clone, Copy)]
enum Kernel<'a, T> {
    /// A Gauss kernel of width `sigma` on a grid with spacing `step`.
    Gauss { step: T, sigma: T },
    /// A table on the grid, with an odd length.
    Table(&'a [T]),
}

/// The name of the public function that runs the kernel, for errors.
fn function_name<T>(kernel: &Kernel<'_, T>) -> &'static str {
    match kernel {
        Kernel::Gauss { .. } => "smear",
        Kernel::Table(_) => "smear_kernel",
    }
}

/// The whole job; every input check is done before any write to `out` or `out_std`. A result that
/// is not finite gives `Error::Overflow` after the write.
fn run<T: Float>(
    density: &[T],
    std_dev: Option<&[T]>,
    kernel: Kernel<'_, T>,
    out: &mut [T],
    out_std: Option<&mut [T]>,
    scratch: &mut [T],
) -> Result<(), Error> {
    let n = density.len();
    check_samples("density", density)?;
    let m = match kernel {
        Kernel::Gauss { step, sigma } => gauss_len(n, step, sigma)?,
        Kernel::Table(k) => {
            check_samples("kernel", k)?;
            if k.len() % 2 == 0 {
                return Err(bad("kernel", "must have an odd length"));
            }
            padded(index_f64(n) + index_f64(k.len()))?
        }
    };
    if let Some(s) = std_dev {
        check_std(s, n)?;
    }
    if out.len() < n {
        return Err(Error::Length {
            name: "out",
            expected: n,
            found: out.len(),
        });
    }
    if let Some(o) = out_std.as_deref() {
        if o.len() < n {
            return Err(Error::Length {
                name: "out_std_dev",
                expected: n,
                found: o.len(),
            });
        }
    }
    if scratch.len() < 4 * m {
        return Err(Error::Length {
            name: "scratch",
            expected: 4 * m,
            found: scratch.len(),
        });
    }
    let (dre, rest) = scratch.split_at_mut(m);
    let (dim, rest) = rest.split_at_mut(m);
    let (kre, rest) = rest.split_at_mut(m);
    let (kim, _) = rest.split_at_mut(m);
    kre.fill(T::ZERO);
    kim.fill(T::ZERO);
    match kernel {
        Kernel::Gauss { step, sigma } => {
            gauss_spectrum(kre, step, sigma);
        }
        Kernel::Table(k) => {
            let c = k.len() / 2;
            for (i, &v) in k.iter().enumerate() {
                let at = if i >= c { i - c } else { m + i - c };
                if let Some(slot) = kre.get_mut(at) {
                    *slot = v;
                }
            }
            fft(kre, kim, false);
        }
    }
    let scale = T::ONE / T::from_f64(index_f64(m));
    dim.fill(T::ZERO);
    dre.fill(T::ZERO);
    for (d, &v) in dre.iter_mut().zip(density) {
        *d = v;
    }
    fft(dre, dim, false);
    multiply(dre, dim, kre, kim);
    fft(dre, dim, true);
    for (o, &v) in out.iter_mut().zip(dre.iter()).take(n) {
        *o = v * scale;
    }
    let function = function_name(&kernel);
    if let (Some(s), Some(o)) = (std_dev, out_std) {
        let o = o.get_mut(..n).unwrap_or_default();
        variance(Spectra { dre, dim, kre, kim }, s, o, scale);
        check_finite(o, function)?;
    }
    check_finite(out.get(..n).unwrap_or_default(), function)
}

/// Writes `exp(-(k sigma)^2 / 2)` at each frequency of the padded grid (the length of `spectrum`).
fn gauss_spectrum<T: Float>(spectrum: &mut [T], step: T, sigma: T) {
    let m = spectrum.len();
    let w = T::from_f64(core::f64::consts::TAU) / (T::from_f64(index_f64(m)) * step);
    for (q, slot) in spectrum.iter_mut().enumerate() {
        let signed = if q <= m / 2 { q } else { m - q };
        let k = w * T::from_f64(index_f64(signed)) * sigma;
        *slot = (-(k * k) / T::from_f64(2.0)).exp();
    }
}

/// The four buffers of the job.
struct Spectra<'a, T> {
    /// Real part of the data.
    dre: &'a mut [T],
    /// Imaginary part of the data.
    dim: &'a mut [T],
    /// Real part of the kernel spectrum.
    kre: &'a mut [T],
    /// Imaginary part of the kernel spectrum.
    kim: &'a mut [T],
}

/// The standard uncertainty of each output: the square root of the convolution of the squared
/// kernel with the squared `std_dev`. The kernel spectrum is in `kre`, `kim`.
fn variance<T: Float>(b: Spectra<'_, T>, s: &[T], out: &mut [T], scale: T) {
    let Spectra { dre, dim, kre, kim } = b;
    dre.copy_from_slice(kre);
    dim.copy_from_slice(kim);
    fft(dre, dim, true);
    for (r, i) in dre.iter_mut().zip(dim.iter_mut()) {
        *r = *r * *r * scale * scale;
        *i = T::ZERO;
    }
    fft(dre, dim, false);
    kre.fill(T::ZERO);
    kim.fill(T::ZERO);
    for (j, slot) in kre.iter_mut().take(out.len()).enumerate() {
        let v = s.get(j).or(s.first()).copied().unwrap_or(T::ZERO);
        *slot = v * v;
    }
    fft(kre, kim, false);
    multiply(kre, kim, dre, dim);
    fft(kre, kim, true);
    for (o, &v) in out.iter_mut().zip(kre.iter()) {
        let var = v * scale;
        *o = if var > T::ZERO { var.sqrt() } else { T::ZERO };
    }
}

/// `a = a * b` for complex spectra.
fn multiply<T: Float>(are: &mut [T], aim: &mut [T], bre: &[T], bim: &[T]) {
    let it = are.iter_mut().zip(aim.iter_mut()).zip(bre.iter().zip(bim));
    for ((ar, ai), (&br, &bi)) in it {
        let r = *ar * br - *ai * bi;
        *ai = *ar * bi + *ai * br;
        *ar = r;
    }
}

/// Blurs a curve that is stored on a regular grid with a Gaussian detector resolution. Use it to see
/// what a detector with limited resolution would measure.
///
/// Smears a density with a Gaussian resolution.
///
/// `density` holds samples on a grid with spacing `step`; `resolution` is the Gauss width in the
/// unit of the grid. The method multiplies the spectrum by `exp(-(k sigma)^2 / 2)` after zero
/// padding of at least 8 sigma on each side, so nothing wraps around. `out[..density.len()]` gets
/// the result. Weight that leaves the grid is lost: the sum of `out` is then smaller than the sum
/// of `density`. To renormalise, multiply `out` by the sum of `density` over the sum of `out`.
/// The spectrum has a cut at the Nyquist frequency: use a `resolution` of at least 2 steps, or the
/// result has a small ripple. Use [`smear_scratch_len`] for the length of `scratch`.
///
/// # How it fits
///
/// Use [`smear_scratch_len`] to size the `scratch` buffer. Use [`smear_u`] for the uncertainty of
/// each output sample and [`smear_kernel`] for a kernel other than a Gaussian. The method is a
/// [convolution](https://en.wikipedia.org/wiki/Convolution) done with the [fast Fourier
/// transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform).
///
/// # Errors
/// [`Error::InvalidInput`] naming `density` (not finite), `step` or `resolution`;
/// [`Error::Length`] naming `density` (empty), `out` or `scratch` (too short);
/// [`Error::Overflow`] for a padded grid above 2^30 points. `out` is then unchanged.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{smear, smear_scratch_len};
/// let mut density = [0.0_f64; 64];
/// density[32] = 1.0;
/// let mut out = [0.0; 64];
/// let mut scratch = vec![0.0; smear_scratch_len(64, 1.0, 2.0)?];
/// smear(&density, 1.0, 2.0, &mut out, &mut scratch)?;
/// let sum: f64 = out.iter().sum();
/// assert!((sum - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
pub fn smear<T: Float>(
    density: &[T],
    step: T,
    resolution: T,
    out: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    let kernel = Kernel::Gauss {
        step,
        sigma: resolution,
    };
    run(density, None, kernel, out, None, scratch)
}

/// Blurs a curve on a regular grid with a kernel that you choose. Use it when the detector response
/// is not a Gaussian.
///
/// Smears a density with any kernel on the same grid.
///
/// `kernel` has an odd length; its middle item is the weight at distance 0. The result is the
/// linear convolution `out[i] = sum over j of kernel[c + i - j] density[j]`, with `c` the middle
/// index; the padding is long enough that nothing wraps. Weight beyond the grid is lost, as in
/// [`smear`]. Use [`smear_kernel_scratch_len`] for the length of `scratch`.
///
/// # How it fits
///
/// Use [`smear_kernel_scratch_len`] to size `scratch` and [`smear_kernel_u`] for uncertainties. For a
/// Gaussian kernel use [`smear`]. The method is a
/// [convolution](https://en.wikipedia.org/wiki/Convolution).
///
/// # Errors
/// [`Error::InvalidInput`] naming `density` or `kernel` (not finite, or `kernel` of even length);
/// [`Error::Length`] naming `density`, `kernel` (empty), `out` or `scratch`;
/// [`Error::Overflow`] above 2^30 padded points. `out` is then unchanged.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{smear_kernel, smear_kernel_scratch_len};
/// let mut out = [0.0_f64; 3];
/// let mut scratch = vec![0.0; smear_kernel_scratch_len(3, 3)?];
/// smear_kernel(&[0.0, 1.0, 0.0], &[0.25, 0.5, 0.25], &mut out, &mut scratch)?;
/// assert!((out[0] - 0.25).abs() < 1e-14 && (out[1] - 0.5).abs() < 1e-14);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
pub fn smear_kernel<T: Float>(
    density: &[T],
    kernel: &[T],
    out: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    run(density, None, Kernel::Table(kernel), out, None, scratch)
}

/// Blurs a curve like [`smear`] and gives the uncertainty of each output sample. Use it when the
/// input samples have errors.
///
/// [`smear`] with uncertainties.
///
/// `std_dev` holds one standard uncertainty per sample, or one value for all; the errors of the
/// samples are independent. The transform is linear, so the result is exact: `out_std_dev[k]` is
/// the square root of the convolution of the squared kernel with `std_dev` squared. The values in
/// `out` have the same bits as those of [`smear`]. A `std_dev` of zeros gives zeros.
///
/// # How it fits
///
/// The values are the same as from [`smear`]. The uncertainty is exact for independent errors. Use
/// [`smear_scratch_len`] to size `scratch`.
///
/// # Errors
/// As [`smear`], and [`Error::Length`] or [`Error::InvalidInput`] naming `std_dev` (wrong length,
/// negative or not finite) or `out_std_dev` (too short). `out` and `out_std_dev` are then unchanged.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{smear_u, smear_scratch_len};
/// let mut out = [0.0_f64; 32];
/// let mut sd = [0.0_f64; 32];
/// let mut scratch = vec![0.0; smear_scratch_len(32, 1.0, 1.0)?];
/// smear_u(&[1.0; 32], &[0.5], 1.0, 1.0, &mut out, &mut sd, &mut scratch)?;
/// assert!(sd[16] > 0.0 && sd[16] < 0.5);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Same method as `smear`.
pub fn smear_u<T: Float>(
    density: &[T],
    std_dev: &[T],
    step: T,
    resolution: T,
    out: &mut [T],
    out_std_dev: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    let kernel = Kernel::Gauss {
        step,
        sigma: resolution,
    };
    let std = Some(std_dev);
    run(density, std, kernel, out, Some(out_std_dev), scratch)
}

/// Blurs a curve like [`smear_kernel`] and gives the uncertainty of each output sample.
///
/// [`smear_kernel`] with uncertainties; the rules of [`smear_u`] apply. The kernel is exact.
///
/// # How it fits
///
/// The values are the same as from [`smear_kernel`]. Use [`smear_kernel_scratch_len`] to size
/// `scratch`. For a Gaussian kernel use [`smear_u`].
///
/// # Errors
/// As [`smear_kernel`] and [`smear_u`].
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{smear_kernel_u, smear_kernel_scratch_len};
/// let mut out = [0.0_f64; 4];
/// let mut sd = [0.0_f64; 4];
/// let mut scratch = vec![0.0; smear_kernel_scratch_len(4, 3)?];
/// smear_kernel_u(&[1.0; 4], &[1.0], &[0.5, 0.5, 0.5], &mut out, &mut sd, &mut scratch)?;
/// assert!((sd[1] - 0.5 * 3.0_f64.sqrt()).abs() < 1e-12);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Same method as `smear_kernel`.
pub fn smear_kernel_u<T: Float>(
    density: &[T],
    std_dev: &[T],
    kernel: &[T],
    out: &mut [T],
    out_std_dev: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    let std = Some(std_dev);
    run(
        density,
        std,
        Kernel::Table(kernel),
        out,
        Some(out_std_dev),
        scratch,
    )
}

#[rustfmt::skip]
#[path = "generated/smear.rs"]
mod forms;
pub use forms::*;
