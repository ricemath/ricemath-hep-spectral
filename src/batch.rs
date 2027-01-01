//! Batch calls: one call for a whole table of rows.
//!
//! A batch call gives each element the bits of the plain function. It calls the plain function for
//! each element, so there is no fused multiply-add and no reordered sum.

use crate::{Error, Langaus, langaus_cdf, langaus_pdf};

/// Why a batch call found an element that is not valid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchError {
    /// The index of the first element with an invalid input. It is 0 for a length error.
    pub index: usize,
    /// The error that the plain function gives for that element.
    pub error: Error,
}

/// Runs `f` for each element. An invalid element gets NaN; the first error is kept.
fn run(
    x: &[f64],
    out: &mut [f64],
    f: impl Fn(f64) -> Result<f64, Error>,
) -> Result<(), BatchError> {
    if out.len() != x.len() {
        return Err(BatchError {
            index: 0,
            error: Error::Length {
                name: "out",
                expected: x.len(),
                found: out.len(),
            },
        });
    }
    let mut first = None;
    for (index, (slot, &value)) in out.iter_mut().zip(x).enumerate() {
        match f(value) {
            Ok(v) => *slot = v,
            Err(error) => {
                *slot = f64::NAN;
                if first.is_none() {
                    first = Some(BatchError { index, error });
                }
            }
        }
    }
    first.map_or(Ok(()), Err)
}

/// Gives [`langaus_pdf`] for each element of `x`, with the same `parameters` for all.
///
/// An element with an invalid input gets NaN in `out`. The call returns the first such index with
/// the error of the plain function. The other elements are still written.
///
/// # Errors
/// [`Error::Length`] (index 0, nothing written) when `out` and `x` differ in length. Else the
/// errors of [`langaus_pdf`].
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{Langaus, langaus_pdf, langaus_pdf_batch};
/// let p = Langaus { location: 0.0_f64, width: 1.0, sigma: 0.0 };
/// let mut out = [0.0; 2];
/// langaus_pdf_batch(&[0.0, 1.0], p, &mut out).map_err(|e| e.error)?;
/// assert_eq!(out[0].to_bits(), langaus_pdf(0.0, p)?.to_bits());
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// This call takes `f64` only.
///
/// # References
///
/// - Method: `docs/methods/batch.md#langaus_pdf_batch`
/// - No outside source is cited.
pub fn langaus_pdf_batch(
    x: &[f64],
    parameters: Langaus<f64>,
    out: &mut [f64],
) -> Result<(), BatchError> {
    run(x, out, |v| langaus_pdf(v, parameters))
}

/// Gives [`langaus_cdf`] for each element of `x`, with the same `parameters` for all.
///
/// The rules of [`langaus_pdf_batch`] apply.
///
/// # Errors
/// [`Error::Length`] (index 0, nothing written) when `out` and `x` differ in length. Else the
/// errors of [`langaus_cdf`].
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{Langaus, langaus_cdf, langaus_cdf_batch};
/// let p = Langaus { location: 0.0_f64, width: 1.0, sigma: 0.0 };
/// let mut out = [0.0; 1];
/// langaus_cdf_batch(&[0.0], p, &mut out).map_err(|e| e.error)?;
/// assert_eq!(out[0].to_bits(), langaus_cdf(0.0, p)?.to_bits());
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// This call takes `f64` only.
///
/// # References
///
/// - Method: `docs/methods/batch.md#langaus_cdf_batch`
/// - No outside source is cited.
pub fn langaus_cdf_batch(
    x: &[f64],
    parameters: Langaus<f64>,
    out: &mut [f64],
) -> Result<(), BatchError> {
    run(x, out, |v| langaus_cdf(v, parameters))
}
