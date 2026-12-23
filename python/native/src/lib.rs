//! Adapter for the Python package. A ctypes callback cannot return a struct,
//! so these two functions turn an out-pointer callback into the struct callback
//! of the C library. The library also exports every function of the C library.

use core::ffi::c_void;
pub use ricemath_hep_spectral_capi::*;

type PythonPhi = Option<extern "C" fn(f64, *mut c_void, *mut f64)>;

/// Same C layout as the arguments of the C library, with an out-pointer callback.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PythonInversion {
    /// Callback that writes two doubles.
    pub phi: PythonPhi,
    /// Caller context.
    pub context: *mut c_void,
    /// Point of evaluation.
    pub x: f64,
    /// Integration limits.
    pub limits: Limits64,
    /// Result.
    pub result: *mut Inverted64,
}

#[repr(C)]
struct PythonContext {
    phi: PythonPhi,
    context: *mut c_void,
}

extern "C" fn evaluate(t: f64, context: *mut c_void) -> Pair64 {
    let mut pair = [0.0_f64, 0.0];
    // SAFETY: `context` is the live `PythonContext` of the calling adapter function.
    let state = unsafe { &*context.cast::<PythonContext>() };
    if let Some(phi) = state.phi {
        phi(t, state.context, pair.as_mut_ptr());
    }
    Pair64 {
        first: pair[0],
        second: pair[1],
    }
}

/// Call `rm_hepspectral_density_at` with an out-pointer callback.
///
/// # Safety
/// The same rules as the C library apply to every pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_python_density_at(
    args: PythonInversion,
    detail: *mut Detail,
) -> i32 {
    let mut state = PythonContext {
        phi: args.phi,
        context: args.context,
    };
    let call = DensityAt64 {
        phi: Some(evaluate),
        context: (&raw mut state).cast(),
        x: args.x,
        limits: args.limits,
        result: args.result,
    };
    // SAFETY: The caller keeps the pointers live; `state` outlives the call.
    unsafe { rm_hepspectral_density_at(call, detail) }
}

/// Call `rm_hepspectral_distribution_at` with an out-pointer callback.
///
/// # Safety
/// The same rules as the C library apply to every pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_python_distribution_at(
    args: PythonInversion,
    detail: *mut Detail,
) -> i32 {
    let mut state = PythonContext {
        phi: args.phi,
        context: args.context,
    };
    let call = DistributionAt64 {
        phi: Some(evaluate),
        context: (&raw mut state).cast(),
        x: args.x,
        limits: args.limits,
        result: args.result,
    };
    // SAFETY: The caller keeps the pointers live; `state` outlives the call.
    unsafe { rm_hepspectral_distribution_at(call, detail) }
}
