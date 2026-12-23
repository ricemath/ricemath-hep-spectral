//! Memory, error state and pointer helpers.
use core::alloc::Layout;
use ricemath_hep_spectral::Error;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Kind, argument name and reason of an error.
type Last = (i32, &'static str, &'static str);

/// The last error.
static LAST: Mutex<Last> = Mutex::new((0, "", ""));

/// Largest scratch buffer that a call may grow to, in elements.
const SCRATCH_LIMIT: usize = 1 << 26;

fn last() -> MutexGuard<'static, Last> {
    LAST.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Layout of a block: 8-byte aligned, at least 8 bytes.
fn layout(bytes: usize) -> Option<Layout> {
    Layout::from_size_align(bytes.max(8), 8).ok()
}

/// Reserve `bytes` bytes (8-byte aligned, zeroed) in the module memory. Returns 0 on failure.
#[unsafe(no_mangle)]
pub extern "C" fn alloc(bytes: usize) -> *mut u8 {
    match layout(bytes) {
        // SAFETY: The layout has a nonzero size.
        Some(l) => unsafe { std::alloc::alloc_zeroed(l) },
        None => core::ptr::null_mut(),
    }
}

/// Give back a block from `alloc`; `bytes` is the same size.
///
/// # Safety
/// `ptr` and `bytes` must come from one call of `alloc`, and the block must not be used after.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, bytes: usize) {
    if let (false, Some(l)) = (ptr.is_null(), layout(bytes)) {
        // SAFETY: The caller passes a block from `alloc` with the same size, so the layout is the same.
        unsafe { std::alloc::dealloc(ptr, l) };
    }
}

/// Kind of the last error (0 when the last call passed).
#[unsafe(no_mangle)]
pub extern "C" fn error_kind() -> i32 {
    last().0
}
/// Address of the argument name of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn error_name_ptr() -> *const u8 {
    last().1.as_ptr()
}
/// Length of the argument name of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn error_name_len() -> usize {
    last().1.len()
}
/// Address of the reason of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn error_reason_ptr() -> *const u8 {
    last().2.as_ptr()
}
/// Length of the reason of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn error_reason_len() -> usize {
    last().2.len()
}

/// Internal error with static text.
#[derive(Debug)]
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

/// Run a call and store its error. Returns the status.
pub(crate) fn run(body: impl FnOnce() -> Result<(), Fault>) -> i32 {
    let (kind, name, reason) = match body() {
        Ok(()) => (0, "", ""),
        Err(Fault(k, n, r)) => (k, n, r),
    };
    *last() = (kind, name, reason);
    kind
}

/// An input range. Null is allowed only for an empty range.
pub(crate) fn input<'a>(p: *const f64, n: usize, name: &'static str) -> Result<&'a [f64], Fault> {
    if n == 0 {
        return Ok(&[]);
    }
    if p.is_null() {
        return Err(Fault(4, name, "null pointer"));
    }
    if !p.is_aligned() {
        return Err(Fault(1, name, "unaligned pointer"));
    }
    // SAFETY: The caller gives a live, initialized range of n f64 values from `alloc`.
    Ok(unsafe { core::slice::from_raw_parts(p, n) })
}

/// An output range.
pub(crate) fn output<'a>(
    p: *mut f64,
    n: usize,
    name: &'static str,
) -> Result<&'a mut [f64], Fault> {
    if n == 0 {
        return Ok(&mut []);
    }
    if p.is_null() {
        return Err(Fault(4, name, "null pointer"));
    }
    if !p.is_aligned() {
        return Err(Fault(1, name, "unaligned pointer"));
    }
    // SAFETY: The caller gives a live range of n f64 values from `alloc`, used by no other argument.
    Ok(unsafe { core::slice::from_raw_parts_mut(p, n) })
}

/// Triples from a flat range.
pub(crate) fn triples(flat: &[f64]) -> Vec<[f64; 3]> {
    flat.chunks_exact(3)
        .map(|c| {
            let at = |i: usize| c.get(i).copied().unwrap_or(0.0);
            [at(0), at(1), at(2)]
        })
        .collect()
}

/// Call `f` with a scratch buffer; grow the buffer to the size that the library asks for.
pub(crate) fn with_scratch<R>(
    mut f: impl FnMut(&mut [f64]) -> Result<R, Error>,
) -> Result<R, Fault> {
    let mut buffer: Vec<f64> = Vec::new();
    for _ in 0..3 {
        match f(&mut buffer) {
            Err(Error::Length {
                name: "scratch" | "work",
                expected,
                ..
            }) if expected > buffer.len() => {
                if expected > SCRATCH_LIMIT {
                    return Err(Fault(3, "scratch", "the buffer is too large"));
                }
                buffer.resize(expected, 0.0);
            }
            other => return other.map_err(Fault::from),
        }
    }
    Err(Fault(5, "internal", "internal error"))
}
