//! Linear filters for jet images and uncertainties of event shapes.
//!
//! An image has `shape = [n_eta, n_phi]` and is stored by rows: `image[i * n_phi + j]`. The angle
//! phi is periodic. The pseudorapidity eta is not: pixels outside the image are zero.

use crate::pulse::filter_support::{bad, computed, deviations, finite, length};
use crate::{Error, Float, fox_wolfram};

/// The sizes after the checks: `(rows, columns, kernel rows, kernel columns)`.
fn check<T: Float>(
    image: &[T],
    shape: [usize; 2],
    kernel: &[T],
    kernel_shape: [usize; 2],
) -> Result<(usize, usize, usize, usize), Error> {
    let [rows, cols] = shape;
    let [a, b] = kernel_shape;
    if rows == 0 || cols == 0 {
        return Err(bad("shape", "must not be 0"));
    }
    if a == 0 || b == 0 || a % 2 == 0 || b % 2 == 0 {
        return Err(bad("kernel_shape", "must be odd in both sizes"));
    }
    let n = rows
        .checked_mul(cols)
        .ok_or_else(|| bad("shape", "is too large"))?;
    let m = a
        .checked_mul(b)
        .ok_or_else(|| bad("kernel_shape", "is too large"))?;
    length("image", image.len(), n, true)?;
    length("kernel", kernel.len(), m, true)?;
    finite("image", image)?;
    finite("kernel", kernel)?;
    Ok((rows, cols, a, b))
}

/// Writes `out[i, j] = sum over p, q of weight[p, q] * src[i - (p - a/2), j - (q - b/2)]`,
/// with zeros outside in eta and a wrap in phi. `row` holds one output row at a time.
fn apply<T: Float>(
    rows: usize,
    cols: usize,
    a: usize,
    b: usize,
    src: impl Fn(usize) -> T,
    weight: impl Fn(usize) -> T,
    out: &mut [T],
    row: &mut [T],
) {
    let (h, w) = (a / 2, b / 2);
    for (i, line) in out.chunks_exact_mut(cols).take(rows).enumerate() {
        for (j, slot) in row.iter_mut().take(cols).enumerate() {
            let mut sum = T::ZERO;
            for p in 0..a {
                let Some(r) = (i + h).checked_sub(p).filter(|&r| r < rows) else {
                    continue;
                };
                for q in 0..b {
                    let c = ((j + w) % cols + cols - q % cols) % cols;
                    sum = sum + weight(p * b + q) * src(r * cols + c);
                }
            }
            *slot = sum;
        }
        line.copy_from_slice(row.get(..cols).unwrap_or(&[]));
    }
}

/// Blurs, sharpens or edge-filters a small picture of a jet (a grid of energy pixels) with a kernel
/// that you choose. Use it to clean or feature-filter a jet image.
///
/// Filters an image with a kernel: `out[i, j] = sum over p, q of kernel[p, q] * image[i - (p - a/2),
/// j - (q - b/2)]` with `[a, b] = kernel_shape`. This is a convolution. The kernel centre is the
/// middle entry. Phi (the second index) is periodic. Eta (the first index) is not: pixels outside
/// the image are zero.
///
/// `scratch` holds one row: at least `shape[1]` items. The method is the direct sum.
///
/// # How it fits
///
/// Use [`jet_image_filter_u`] to get the uncertainty of each output pixel. The sum is a
/// [convolution](https://en.wikipedia.org/wiki/Convolution). The first index is the pseudorapidity
/// eta and is not periodic. The second index is the azimuth angle phi and is periodic. See also
/// [`smear_kernel`](crate::smear_kernel) for the same idea in one dimension.
///
/// # Errors
/// [`Error::InvalidInput`] naming `shape` (a size is 0), `kernel_shape` (a size is even or 0),
/// `image` or `kernel` (not finite); [`Error::Length`] naming `image`, `kernel` (not the product
/// of its shape), `out` or `scratch` (too short); [`Error::Overflow`] when a result is not finite.
/// `out` is then unchanged, except for `Overflow`.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::jet_image_filter;
/// let image = [1.0, 2.0, 3.0, 4.0];
/// let mut out = [0.0; 4];
/// let mut scratch = [0.0; 2];
/// // A kernel with 1 in the middle copies the image.
/// let kernel = [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
/// jet_image_filter(&image, [2, 2], &kernel, [3, 3], &mut out, &mut scratch)?;
/// assert_eq!(out, image);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/image.md#jet_image_filter`
/// - No outside source is cited.
pub fn jet_image_filter<T: Float>(
    image: &[T],
    shape: [usize; 2],
    kernel: &[T],
    kernel_shape: [usize; 2],
    out: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    let (rows, cols, a, b) = check(image, shape, kernel, kernel_shape)?;
    length("out", out.len(), rows * cols, false)?;
    length("scratch", scratch.len(), cols, false)?;
    let at = |k: usize| image.get(k).copied().unwrap_or(T::ZERO);
    let tap = |k: usize| kernel.get(k).copied().unwrap_or(T::ZERO);
    apply(rows, cols, a, b, at, tap, out, scratch);
    for v in out.get(..rows * cols).unwrap_or(&[]) {
        computed(*v, "jet_image_filter")?;
    }
    Ok(())
}

/// Filters a jet image like [`jet_image_filter`] and also gives the uncertainty of each output pixel.
/// Use it when the pixel energies have errors.
///
/// [`jet_image_filter`] with uncertainties.
///
/// `std_dev` holds one standard uncertainty for each pixel, in the order of `image`, or one value
/// for all pixels. The errors of the pixels are independent. The filter is linear, so the result
/// is exact: `out_std_dev[i, j]` is the square root of the sum of `(kernel[p, q] * std_dev)^2` over
/// the pixels that the filter reads. The kernel has no uncertainty. `out` has the same bits as the
/// result of [`jet_image_filter`]. A `std_dev` of zeros gives zeros.
///
/// # How it fits
///
/// The values are the same as from [`jet_image_filter`]. The uncertainty is exact because the filter
/// is linear, as in [`smear_u`](crate::smear_u).
///
/// # Errors
/// As [`jet_image_filter`], and [`Error::Length`] or [`Error::InvalidInput`] naming `std_dev`
/// (wrong length, negative or not finite) or `out_std_dev` (too short). `out` and `out_std_dev`
/// are then unchanged, except for `Overflow`.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::jet_image_filter_u;
/// let mut out = [0.0; 3];
/// let mut sd = [0.0; 3];
/// let mut scratch = [0.0; 3];
/// let kernel = [0.5, 0.5, 0.5];
/// jet_image_filter_u(&[1.0; 3], &[2.0], [1, 3], &kernel, [1, 3], &mut out, &mut sd, &mut scratch)?;
/// assert_eq!(out, [1.5; 3]);
/// assert!((sd[0] - 3.0_f64.sqrt()).abs() < 1e-12);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Same method as `jet_image_filter`.
pub fn jet_image_filter_u<T: Float>(
    image: &[T],
    std_dev: &[T],
    shape: [usize; 2],
    kernel: &[T],
    kernel_shape: [usize; 2],
    out: &mut [T],
    out_std_dev: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    let (rows, cols, a, b) = check(image, shape, kernel, kernel_shape)?;
    let n = rows * cols;
    deviations(std_dev, n)?;
    length("out", out.len(), n, false)?;
    length("out_std_dev", out_std_dev.len(), n, false)?;
    length("scratch", scratch.len(), cols, false)?;
    let at = |k: usize| image.get(k).copied().unwrap_or(T::ZERO);
    let tap = |k: usize| kernel.get(k).copied().unwrap_or(T::ZERO);
    let sd = |k: usize| {
        let s = if std_dev.len() == 1 { 0 } else { k };
        std_dev.get(s).copied().unwrap_or(T::ZERO)
    };
    let var = |k: usize| sd(k) * sd(k);
    let square = |k: usize| tap(k) * tap(k);
    // The variance first: an overflow leaves `out` unchanged.
    apply(rows, cols, a, b, var, square, out_std_dev, scratch);
    let mut overflow = false;
    for v in out_std_dev.iter_mut().take(n) {
        overflow |= !v.is_finite();
        *v = v.sqrt();
    }
    if overflow {
        return Err(Error::Overflow {
            function: "jet_image_filter_u",
        });
    }
    apply(rows, cols, a, b, at, tap, out, scratch);
    for v in out.get(..n).unwrap_or(&[]) {
        computed(*v, "jet_image_filter_u")?;
    }
    Ok(())
}

/// Measures how the momenta of one event are spread in angle, and gives an uncertainty for each
/// moment. Use it when the momenta come from measurements with errors.
///
/// [`fox_wolfram`](crate::fox_wolfram) with uncertainties from the first derivative.
///
/// `std_dev` holds the standard uncertainty of each component `[px, py, pz]` of each momentum, in
/// the unit of the momenta, or has one item for all components of all momenta. The errors of the
/// components are independent. The moments are not linear in the momenta, so `out_std_dev[l]` is
/// the first-order propagation `sqrt(sum of (dH_l / dp_ia * std_dev_ia)^2)`; the total in the
/// denominator has its derivative too. A momentum that is zero has no direction: its derivative is
/// taken as 0. The values in `out` have the same bits as those of [`fox_wolfram`](crate::fox_wolfram). A `std_dev` of
/// zeros gives zeros. The cost is `O(n^2 l^2)` for `n` momenta and `l` moments.
///
/// # How it fits
///
/// It gives the same values as [`fox_wolfram`](crate::fox_wolfram). The uncertainty is a first-order [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// As [`fox_wolfram`](crate::fox_wolfram), and [`Error::Length`] or [`Error::InvalidInput`] naming `std_dev` (wrong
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
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Same method as `fox_wolfram`.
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
    let total = momenta
        .iter()
        .fold(T::ZERO, |sum, p| sum + vector_length(p));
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
    let m = vector_length(p);
    if m <= T::ZERO {
        return [T::ZERO; 3];
    }
    let u = p.map(|x| x / m);
    let two = T::from_f64(2.0);
    // dN/dp_i: the diagonal term gives 2 m_i u_i; each pair (i, j) gives two equal terms.
    let mut d = u.map(|x| two * m * x);
    for (j, q) in momenta.iter().enumerate() {
        let mj = vector_length(q);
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

/// The size of a vector, with no overflow on the way.
fn vector_length<T: Float>(&[x, y, z]: &[T; 3]) -> T {
    x.hypot(y).hypot(z)
}

/// The cosine of the angle between two vectors that are not zero.
fn cosine<T: Float>(p: &[T; 3], q: &[T; 3]) -> T {
    let (a, b) = (vector_length(p), vector_length(q));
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

#[rustfmt::skip]
#[path = "generated/image.rs"]
mod forms;
pub use forms::*;
