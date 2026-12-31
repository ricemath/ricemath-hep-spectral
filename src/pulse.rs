//! Minimum variance linear amplitude and time filters for detector pulses.
use self::filter_support::{at, bad, computed, deviations, dot, finite, length, put};
use crate::{Error, Float};

/// A pair of amplitude and amplitude-times-time estimates, or their uncertainties.
pub type PulseEstimate<T> = (T, T);

/// Factor a symmetric positive definite covariance into its lower Cholesky factor.
fn cholesky<T: Float>(covariance: &[T], lower: &mut [T], n: usize) -> Result<(), Error> {
    lower.fill(T::ZERO);
    for i in 0..n {
        for j in 0..=i {
            if at(covariance, i * n + j) != at(covariance, j * n + i) {
                return Err(bad("covariance", "must be symmetric"));
            }
            let mut value = at(covariance, i * n + j);
            for k in 0..j {
                value = value - at(lower, i * n + k) * at(lower, j * n + k);
            }
            if i == j {
                if !value.is_finite() || value <= T::ZERO {
                    return Err(bad("covariance", "must be positive definite"));
                }
                put(lower, i * n + j, value.sqrt());
            } else {
                put(
                    lower,
                    i * n + j,
                    computed(value / at(lower, j * n + j), "optimal_filter")?,
                );
            }
        }
    }
    Ok(())
}

/// Solve a covariance system with two triangular substitutions.
fn solve<T: Float>(lower: &[T], values: &mut [T], n: usize) -> Result<(), Error> {
    for i in 0..n {
        let mut value = at(values, i);
        for j in 0..i {
            value = value - at(lower, i * n + j) * at(values, j);
        }
        put(
            values,
            i,
            computed(value / at(lower, i * n + i), "optimal_filter")?,
        );
    }
    for i in (0..n).rev() {
        let mut value = at(values, i);
        for j in i + 1..n {
            value = value - at(lower, j * n + i) * at(values, j);
        }
        put(
            values,
            i,
            computed(value / at(lower, i * n + i), "optimal_filter")?,
        );
    }
    Ok(())
}

/// Builds the best weights to read the height and the arrival time of a pulse in noisy samples. Use
/// it once for each detector channel.
///
/// Builds amplitude and time weights with the smallest covariance variance.
///
/// For `p = pulse` and `s = slope`, the constraints are `a.p = 1`, `a.s = 0`,
/// `b.p = 0`, and `b.s = -1`. Thus `apply_filter(A*(p-t*s), a, b)` gives
/// `(A, A*t)` to first order in a pulse shift `t`.
/// The covariance is a symmetric positive definite matrix in row order with
/// `n*n` entries. A Cholesky solve gives `C^-1 p` and `C^-1 s`, then a two by two
/// constraint solve gives the weights. Returns `(a.C.a, b.C.b)`, the full
/// covariance variances. The templates and covariance are treated as exact.
/// Both output buffers need `n` entries. `work` needs `n*n + 2*n` entries.
/// Extra buffer entries are unchanged. The method takes O(n^3) operations.
///
/// The length `n` must be at least 2: `n = 1` gives a length error that names `pulse`.
///
/// # How it fits
///
/// Pass the weights to [`apply_filter`] or [`apply_filter_u`] for each measured waveform. The weights
/// have the smallest variance for the given noise covariance. The method uses a [Cholesky
/// decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition) of the [covariance
/// matrix](https://en.wikipedia.org/wiki/Covariance_matrix). The idea is close to a [matched
/// filter](https://en.wikipedia.org/wiki/Matched_filter).
///
/// # Errors
/// Input errors name non-finite `pulse`, `slope` or `covariance`, a covariance
/// that is not symmetric positive definite, or `slope` for dependent templates.
/// Templates whose normalized Gram determinant is at most machine epsilon are
/// treated as dependent. Length errors name `pulse` for fewer than two samples,
/// unequal input lengths or short buffers. Arithmetic overflow gives
/// [`Error::Overflow`]. Output weights are unchanged on error. Work can change.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::{optimal_filter, apply_filter};
/// let (mut a, mut b) = ([0.0_f64; 2], [0.0; 2]);
/// let variances = optimal_filter(&[1.0, 0.0], &[0.0, 1.0],
///     &[1.0, 0.0, 0.0, 4.0], &mut a, &mut b, &mut [0.0; 8])?;
/// assert_eq!(variances, (1.0, 4.0));
/// assert_eq!(apply_filter(&[3.0, -0.6], &a, &b)?, (3.0, 0.6));
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/pulse.md#optimal_filter`
/// - Gatti and Manfredi 1986, Processing the signals from solid-state detectors in elementary-particle physics (formula, locator missing): nobody read it.
/// - Cleland and Stern 1994, Signal processing considerations for liquid ionization calorimeters in a high rate environment (formula, locator missing): nobody read it.
/// - Gap: published; the work was not read (read: none).
pub fn optimal_filter<T: Float>(
    pulse: &[T],
    slope: &[T],
    covariance: &[T],
    amplitude_weights: &mut [T],
    time_weights: &mut [T],
    work: &mut [T],
) -> Result<(T, T), Error> {
    let n = pulse.len();
    length("pulse", n, 2, false)?;
    finite("pulse", pulse)?;
    length("slope", slope.len(), n, true)?;
    finite("slope", slope)?;
    let square = n.checked_mul(n).ok_or(Error::Overflow {
        function: "optimal_filter",
    })?;
    let need = n
        .checked_mul(2)
        .and_then(|v| square.checked_add(v))
        .ok_or(Error::Overflow {
            function: "optimal_filter",
        })?;
    length("covariance", covariance.len(), square, true)?;
    finite("covariance", covariance)?;
    length("amplitude_weights", amplitude_weights.len(), n, false)?;
    length("time_weights", time_weights.len(), n, false)?;
    length("work", work.len(), need, false)?;
    let (lower, rest) = work.split_at_mut(square);
    let (u, rest) = rest.split_at_mut(n);
    let (v, _) = rest.split_at_mut(n);
    cholesky(covariance, lower, n)?;
    u.copy_from_slice(pulse);
    v.copy_from_slice(slope);
    solve(lower, u, n)?;
    solve(lower, v, n)?;
    let pp = computed(dot(pulse, u), "optimal_filter")?;
    let ss = computed(dot(slope, v), "optimal_filter")?;
    let ps = computed(dot(pulse, v), "optimal_filter")?;
    if pp <= T::ZERO || ss <= T::ZERO {
        return Err(bad("slope", "templates must be independent"));
    }
    // Normalize before forming the determinant to avoid squaring large norms.
    let np = pp.sqrt();
    let ns = ss.sqrt();
    let correlation = (ps / np) / ns;
    let determinant = T::ONE - correlation * correlation;
    if !determinant.is_finite() || determinant <= T::EPSILON {
        return Err(bad("slope", "templates must be independent"));
    }
    let va = computed((T::ONE / pp) / determinant, "optimal_filter")?;
    let vb = computed((T::ONE / ss) / determinant, "optimal_filter")?;
    let cross = computed(((correlation / np) / ns) / determinant, "optimal_filter")?;
    for (&u, &v) in u.iter().zip(v.iter()) {
        computed(va * u - cross * v, "optimal_filter")?;
        computed(cross * u - vb * v, "optimal_filter")?;
    }
    for (((a, b), &u), &v) in amplitude_weights
        .iter_mut()
        .zip(time_weights)
        .zip(u.iter())
        .zip(v.iter())
    {
        *a = va * u - cross * v;
        *b = cross * u - vb * v;
    }
    Ok((va, vb))
}

/// Checks a fixed filter and its measured samples.
fn check<T: Float>(samples: &[T], a: &[T], b: &[T]) -> Result<(), Error> {
    length("samples", samples.len(), 1, false)?;
    finite("samples", samples)?;
    length("amplitude_weights", a.len(), samples.len(), true)?;
    finite("amplitude_weights", a)?;
    length("time_weights", b.len(), samples.len(), true)?;
    finite("time_weights", b)
}

/// Reads the height and the arrival time of a pulse from measured samples with weights that you
/// already have. Use it for each waveform.
///
/// Applies fixed amplitude and time weights to measured samples.
///
/// Returns `(a.samples, b.samples)`. Both estimates are linear in `samples`.
/// With weights from [`optimal_filter`], the second is amplitude times time.
/// All three slices have the same nonzero length. Weights are treated as exact.
///
/// # How it fits
///
/// Get the weights from [`optimal_filter`]. Use [`apply_filter_u`] for uncertainties. The result is
/// the amplitude and the amplitude times the time shift.
///
/// # Errors
/// Input errors name the non-finite argument. Length errors name an empty
/// `samples` or weights with an unequal length. Arithmetic overflow returns
/// [`Error::Overflow`].
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::apply_filter;
/// assert_eq!(apply_filter(&[2.0_f64, -0.5], &[1.0, 0.0], &[0.0, -1.0])?,
///     (2.0, 0.5));
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/pulse.md#apply_filter`
/// - No outside source is cited.
pub fn apply_filter<T: Float>(
    samples: &[T],
    amplitude_weights: &[T],
    time_weights: &[T],
) -> Result<(T, T), Error> {
    check(samples, amplitude_weights, time_weights)?;
    Ok((
        computed(dot(samples, amplitude_weights), "apply_filter")?,
        computed(dot(samples, time_weights), "apply_filter")?,
    ))
}

/// Reads the height and the time of a pulse like [`apply_filter`] and gives the uncertainty of each.
/// Use it when each sample has its own error.
///
/// Applies fixed weights and returns exact independent sample uncertainties.
///
/// Returns `((amplitude, amplitude_times_time), (amplitude_std, time_std))`.
/// `std_dev` has one finite nonnegative value or one per sample. Errors of
/// distinct samples are independent. Each variance is exactly
/// `sum_j (weight_j * std_dev_j)^2`. Weights are treated as exact.
/// The values have the same bits as [`apply_filter`]. For a full covariance,
/// use the variances returned by [`optimal_filter`] instead of this diagonal rule.
///
/// # How it fits
///
/// The values are the same as from [`apply_filter`]. The weights come from [`optimal_filter`]. This
/// function treats the sample errors as independent; for a full covariance use the variances that
/// [`optimal_filter`] returns.
///
/// # Errors
/// Errors from [`apply_filter`], invalid `std_dev`, or arithmetic overflow.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::apply_filter_u;
/// let (value, sd) = apply_filter_u(&[2.0_f64, -0.5], &[1.0, 0.0],
///     &[0.0, -1.0], &[0.2])?;
/// assert_eq!(value, (2.0, 0.5));
/// assert_eq!(sd, (0.2, 0.2));
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Same method as `apply_filter`.
pub fn apply_filter_u<T: Float>(
    samples: &[T],
    amplitude_weights: &[T],
    time_weights: &[T],
    std_dev: &[T],
) -> Result<(PulseEstimate<T>, PulseEstimate<T>), Error> {
    check(samples, amplitude_weights, time_weights)?;
    deviations(std_dev, samples.len())?;
    let value = apply_filter(samples, amplitude_weights, time_weights)?;
    let mut sa = T::ZERO;
    let mut sb = T::ZERO;
    for (j, (&a, &b)) in amplitude_weights.iter().zip(time_weights).enumerate() {
        let s = at(std_dev, if std_dev.len() == 1 { 0 } else { j });
        sa = sa.hypot(a * s);
        sb = sb.hypot(b * s);
    }
    Ok((
        value,
        (
            computed(sa, "apply_filter_u")?,
            computed(sb, "apply_filter_u")?,
        ),
    ))
}

/// Shared checks and slice access for the detector filters.
pub(crate) mod filter_support {
    use crate::{Error, Float};

    /// An input error with its argument name.
    pub(crate) fn bad(name: &'static str, reason: &'static str) -> Error {
        Error::InvalidInput { name, reason }
    }

    /// Checks an exact or minimum length.
    pub(crate) fn length(
        name: &'static str,
        found: usize,
        expected: usize,
        exact: bool,
    ) -> Result<(), Error> {
        if found < expected || (exact && found != expected) {
            Err(Error::Length {
                name,
                expected,
                found,
            })
        } else {
            Ok(())
        }
    }

    /// Checks that a slice holds finite numbers.
    pub(crate) fn finite<T: Float>(name: &'static str, values: &[T]) -> Result<(), Error> {
        if values.iter().all(|v| v.is_finite()) {
            Ok(())
        } else {
            Err(bad(name, "must be finite"))
        }
    }

    /// Checks independent sample standard uncertainties.
    pub(crate) fn deviations<T: Float>(values: &[T], n: usize) -> Result<(), Error> {
        if values.len() != 1 {
            length("std_dev", values.len(), n, true)?;
        }
        if values.iter().all(|v| v.is_finite() && *v >= T::ZERO) {
            Ok(())
        } else {
            Err(bad("std_dev", "must be finite and not negative"))
        }
    }

    /// Reads an entry after the caller checks the dimensions.
    pub(crate) fn at<T: Float>(values: &[T], i: usize) -> T {
        values.get(i).copied().unwrap_or(T::ZERO)
    }

    /// Writes an entry after the caller checks the dimensions.
    pub(crate) fn put<T: Float>(values: &mut [T], i: usize, value: T) {
        if let Some(slot) = values.get_mut(i) {
            *slot = value;
        }
    }

    /// The inner product of two equal length slices.
    pub(crate) fn dot<T: Float>(a: &[T], b: &[T]) -> T {
        a.iter().zip(b).fold(T::ZERO, |s, (&a, &b)| s + a * b)
    }

    /// A finite computed value, or an overflow error.
    pub(crate) fn computed<T: Float>(value: T, function: &'static str) -> Result<T, Error> {
        if value.is_finite() {
            Ok(value)
        } else {
            Err(Error::Overflow { function })
        }
    }
}

#[rustfmt::skip]
#[path = "generated/pulse.rs"]
mod forms;
pub use forms::*;
