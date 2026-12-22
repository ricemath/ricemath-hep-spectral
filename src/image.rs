//! Linear filters for jet images.
//!
//! An image has `shape = [n_eta, n_phi]` and is stored by rows: `image[i * n_phi + j]`. The angle
//! phi is periodic. The pseudorapidity eta is not: pixels outside the image are zero.

use crate::pulse::filter_support::{bad, computed, deviations, finite, length};
use crate::{Error, Float};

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
#[expect(
    clippy::too_many_arguments,
    reason = "private core shared by the value and the variance"
)]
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

/// Filters an image with a kernel: `out[i, j] = sum over p, q of kernel[p, q] * image[i - (p - a/2),
/// j - (q - b/2)]` with `[a, b] = kernel_shape`. This is a convolution. The kernel centre is the
/// middle entry. Phi (the second index) is periodic. Eta (the first index) is not: pixels outside
/// the image are zero.
///
/// `scratch` holds one row: at least `shape[1]` items. The method is the direct sum.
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

/// [`jet_image_filter`] with uncertainties.
///
/// `std_dev` holds one standard uncertainty for each pixel, in the order of `image`, or one value
/// for all pixels. The errors of the pixels are independent. The filter is linear, so the result
/// is exact: `out_std_dev[i, j]` is the square root of the sum of `(kernel[p, q] * std_dev)^2` over
/// the pixels that the filter reads. The kernel has no uncertainty. `out` has the same bits as the
/// result of [`jet_image_filter`]. A `std_dev` of zeros gives zeros.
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
#[expect(
    clippy::too_many_arguments,
    reason = "the signature of the plan: value, uncertainty and scratch buffers"
)]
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
