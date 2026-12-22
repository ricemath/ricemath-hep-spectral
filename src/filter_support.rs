//! Private checks and slice access for the detector filters.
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
