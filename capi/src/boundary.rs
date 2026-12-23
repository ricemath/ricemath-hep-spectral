//! Pointer checks and error translation at the C boundary.
use core::ptr;
use ricemath_hep_spectral::Error;

/// Error detail. Text is UTF-8 without a terminator; lengths give the needed sizes.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Detail {
    /// Status kind.
    pub kind: i32,
    /// Argument name, padded with zero bytes.
    pub name: [u8; 64],
    /// Rule, padded with zero bytes.
    pub reason: [u8; 192],
    /// Number of bytes in the name.
    pub name_len: usize,
    /// Number of bytes in the rule.
    pub reason_len: usize,
}

/// Internal error with static text.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fault(
    pub(crate) i32,
    pub(crate) &'static str,
    pub(crate) &'static str,
);

impl From<Error> for Fault {
    fn from(error: Error) -> Self {
        match error {
            Error::InvalidInput { name, reason } => Self(1, name, reason),
            Error::Length { name, .. } => Self(2, name, "incorrect length"),
            Error::Overflow { function } => Self(3, function, "the value does not fit"),
            _ => Self(5, "internal", "internal error"),
        }
    }
}

/// A checked byte range. Writable ranges must be disjoint from all other ranges.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Region {
    start: usize,
    end: usize,
    writable: bool,
}

impl Region {
    /// Check size, alignment, and a nonempty null pointer without dereferencing it.
    pub(crate) fn new<T>(
        p: *const T,
        n: usize,
        writable: bool,
        name: &'static str,
    ) -> Result<Self, Fault> {
        let size = n
            .checked_mul(size_of::<T>())
            .filter(|&v| v <= isize::MAX.unsigned_abs())
            .ok_or(Fault(2, name, "length exceeds the pointer range"))?;
        let start = p as usize;
        if size != 0 && p.is_null() {
            return Err(Fault(4, name, "null pointer"));
        }
        if size != 0 && start % align_of::<T>() != 0 {
            return Err(Fault(1, name, "unaligned pointer"));
        }
        let end = start
            .checked_add(size)
            .ok_or(Fault(2, name, "pointer range overflow"))?;
        Ok(Self {
            start,
            end,
            writable,
        })
    }
}

/// Reject overlap before creating any Rust reference.
pub(crate) fn disjoint(regions: &[Region]) -> Result<(), Fault> {
    for (i, a) in regions.iter().enumerate() {
        for b in regions.iter().skip(i + 1) {
            if (a.writable || b.writable)
                && a.start < a.end
                && b.start < b.end
                && a.start < b.end
                && b.start < a.end
            {
                return Err(Fault(1, "buffers", "writable buffers must not overlap"));
            }
        }
    }
    Ok(())
}

/// Make an input slice after the range checks.
pub(crate) unsafe fn input<'a, T>(p: *const T, n: usize) -> &'a [T] {
    let p = if n == 0 {
        ptr::NonNull::<T>::dangling().as_ptr()
    } else {
        p
    };
    // SAFETY: The caller supplies a live, initialized range, checked for alignment and size.
    unsafe { core::slice::from_raw_parts(p, n) }
}

/// Copy initialized output data into a disjoint staging range.
pub(crate) unsafe fn stage<'a, T: Copy>(p: *const T, staging: *mut T, n: usize) -> &'a mut [T] {
    if n == 0 {
        return &mut [];
    }
    // SAFETY: Both ranges are live, initialized, equally sized, and disjoint.
    unsafe {
        ptr::copy_nonoverlapping(p, staging, n);
    }
    // SAFETY: The staging range is writable and disjoint from every other argument.
    unsafe { core::slice::from_raw_parts_mut(staging, n) }
}

/// Finish a call without shared state. Detail is optional.
pub(crate) unsafe fn finish(detail: *mut Detail, result: Result<(), Fault>) -> i32 {
    let (kind, name, reason) = match result {
        Ok(()) => (0, "", ""),
        Err(Fault(kind, name, reason)) => (kind, name, reason),
    };
    if !detail.is_null() {
        let mut value = Detail {
            kind,
            name: [0; 64],
            reason: [0; 192],
            name_len: name.len(),
            reason_len: reason.len(),
        };
        for (dst, src) in value.name.iter_mut().zip(name.bytes()) {
            *dst = src;
        }
        for (dst, src) in value.reason.iter_mut().zip(reason.bytes()) {
            *dst = src;
        }
        // SAFETY: The caller gives a writable, aligned detail object, disjoint from all buffers.
        unsafe {
            detail.write(value);
        }
    }
    kind
}

/// Check every range, and report pointer errors only when detail is disjoint.
pub(crate) unsafe fn validate(
    detail: *mut Detail,
    regions: &[Result<Region, Fault>],
) -> Result<(), i32> {
    if let Some(Err(Fault(kind, _, _))) = regions.first() {
        return Err(*kind);
    }
    for (i, region) in regions.iter().enumerate() {
        if let Ok(a) = region {
            for b in regions.iter().skip(i + 1).filter_map(|r| r.as_ref().ok()) {
                if disjoint(&[*a, *b]).is_err() {
                    return Err(1);
                }
            }
        }
    }
    for region in regions {
        if let Err(fault) = region {
            // SAFETY: Detail is aligned, live by contract, and disjoint from all valid ranges.
            return Err(unsafe { finish(detail, Err(*fault)) });
        }
    }
    Ok(())
}

/// Copy a successful staged result; empty slices can use null pointers.
pub(crate) unsafe fn commit<T: Copy>(source: *const T, destination: *mut T, n: usize) {
    if n != 0 {
        // SAFETY: Nonempty ranges passed the live, alignment, size, and overlap checks.
        unsafe {
            ptr::copy_nonoverlapping(source, destination, n);
        }
    }
}
