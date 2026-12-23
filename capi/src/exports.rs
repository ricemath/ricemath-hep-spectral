//! Concrete C exports. Declared in the C header.
use crate::boundary::{Detail, Fault, Region, finish, input, stage, validate};
use ricemath_hep_spectral as rust;
/// Arguments or values for `Input64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Input64 {
    /// The `data` field. See the C API reference.
    pub data: *const f64,
    /// The `len` field. See the C API reference.
    pub len: usize,
}
/// Arguments or values for `Triples64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Triples64 {
    /// The `data` field. See the C API reference.
    pub data: *const [f64; 3],
    /// The `len` field. See the C API reference.
    pub len: usize,
}
/// Arguments or values for `Output64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Output64 {
    /// The `data` field. See the C API reference.
    pub data: *mut f64,
    /// The `staging` field. See the C API reference.
    pub staging: *mut f64,
    /// The `len` field. See the C API reference.
    pub len: usize,
}
/// Arguments or values for `Langaus64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Langaus64 {
    /// The `location` field. See the C API reference.
    pub location: f64,
    /// The `width` field. See the C API reference.
    pub width: f64,
    /// The `sigma` field. See the C API reference.
    pub sigma: f64,
}
/// Arguments or values for `Limits64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Limits64 {
    /// The `tolerance` field. See the C API reference.
    pub tolerance: f64,
    /// The `t_max` field. See the C API reference.
    pub t_max: f64,
    /// The `max_panels` field. See the C API reference.
    pub max_panels: usize,
}
/// Arguments or values for `Pair64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Pair64 {
    /// The `first` field. See the C API reference.
    pub first: f64,
    /// The `second` field. See the C API reference.
    pub second: f64,
}
/// Arguments or values for `Quad64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Quad64 {
    /// The `value` field. See the C API reference.
    pub value: Pair64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Pair64,
}
/// Arguments or values for `Inverted64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Inverted64 {
    /// The `value` field. See the C API reference.
    pub value: f64,
    /// The `error` field. See the C API reference.
    pub error: f64,
}
/// Characteristic function callback, with a caller context.
pub type Phi64 = Option<extern "C" fn(f64, *mut core::ffi::c_void) -> Pair64>;
/// Real integrand callback, with a caller context.
pub type Integrand64 = Option<extern "C" fn(f64, *mut core::ffi::c_void) -> f64>;
/// Arguments or values for `LangausPdf64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LangausPdf64 {
    /// The `x` field. See the C API reference.
    pub x: f64,
    /// The `parameters` field. See the C API reference.
    pub parameters: Langaus64,
    /// The `result` field. See the C API reference.
    pub result: *mut f64,
}
/// C form of `ricemath_hep_spectral::langaus_pdf`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_langaus_pdf, LangausPdf64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: LangausPdf64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_langaus_pdf(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_langaus_pdf(
    args: LangausPdf64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::langaus_pdf(
                args.x,
                rust::Langaus {
                    location: args.parameters.location,
                    width: args.parameters.width,
                    sigma: args.parameters.sigma,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `LangausCdf64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LangausCdf64 {
    /// The `x` field. See the C API reference.
    pub x: f64,
    /// The `parameters` field. See the C API reference.
    pub parameters: Langaus64,
    /// The `result` field. See the C API reference.
    pub result: *mut f64,
}
/// C form of `ricemath_hep_spectral::langaus_cdf`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_langaus_cdf, LangausCdf64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: LangausCdf64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_langaus_cdf(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_langaus_cdf(
    args: LangausCdf64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::langaus_cdf(
                args.x,
                rust::Langaus {
                    location: args.parameters.location,
                    width: args.parameters.width,
                    sigma: args.parameters.sigma,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `LangausPdfU64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LangausPdfU64 {
    /// The `x` field. See the C API reference.
    pub x: f64,
    /// The `parameters` field. See the C API reference.
    pub parameters: Langaus64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Langaus64,
    /// The `result` field. See the C API reference.
    pub result: *mut Pair64,
}
/// C form of `ricemath_hep_spectral::langaus_pdf_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_langaus_pdf_u, LangausPdfU64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: LangausPdfU64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_langaus_pdf_u(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_langaus_pdf_u(
    args: LangausPdfU64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::langaus_pdf_u(
                args.x,
                rust::Langaus {
                    location: args.parameters.location,
                    width: args.parameters.width,
                    sigma: args.parameters.sigma,
                },
                rust::Langaus {
                    location: args.std_dev.location,
                    width: args.std_dev.width,
                    sigma: args.std_dev.sigma,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Pair64 {
                    first: value.0,
                    second: value.1,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `LangausCdfU64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LangausCdfU64 {
    /// The `x` field. See the C API reference.
    pub x: f64,
    /// The `parameters` field. See the C API reference.
    pub parameters: Langaus64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Langaus64,
    /// The `result` field. See the C API reference.
    pub result: *mut Pair64,
}
/// C form of `ricemath_hep_spectral::langaus_cdf_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_langaus_cdf_u, LangausCdfU64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: LangausCdfU64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_langaus_cdf_u(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_langaus_cdf_u(
    args: LangausCdfU64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::langaus_cdf_u(
                args.x,
                rust::Langaus {
                    location: args.parameters.location,
                    width: args.parameters.width,
                    sigma: args.parameters.sigma,
                },
                rust::Langaus {
                    location: args.std_dev.location,
                    width: args.std_dev.width,
                    sigma: args.std_dev.sigma,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Pair64 {
                    first: value.0,
                    second: value.1,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `LangausMode64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LangausMode64 {
    /// The `parameters` field. See the C API reference.
    pub parameters: Langaus64,
    /// The `result` field. See the C API reference.
    pub result: *mut f64,
}
/// C form of `ricemath_hep_spectral::langaus_mode`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_langaus_mode, LangausMode64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: LangausMode64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_langaus_mode(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_langaus_mode(
    args: LangausMode64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::langaus_mode(rust::Langaus {
                location: args.parameters.location,
                width: args.parameters.width,
                sigma: args.parameters.sigma,
            })?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `FoxWolfram64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FoxWolfram64 {
    /// The `momenta` field. See the C API reference.
    pub momenta: Triples64,
    /// The `out` field. See the C API reference.
    pub out: Output64,
}
/// C form of `ricemath_hep_spectral::fox_wolfram`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_fox_wolfram, FoxWolfram64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: FoxWolfram64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_fox_wolfram(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_fox_wolfram(
    args: FoxWolfram64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            rust::fox_wolfram(momenta, out)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `JetImageFilter64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct JetImageFilter64 {
    /// The `image` field. See the C API reference.
    pub image: Input64,
    /// The `shape` field. See the C API reference.
    pub shape: [usize; 2],
    /// The `kernel` field. See the C API reference.
    pub kernel: Input64,
    /// The `kernel_shape` field. See the C API reference.
    pub kernel_shape: [usize; 2],
    /// The `out` field. See the C API reference.
    pub out: Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output64,
}
/// C form of `ricemath_hep_spectral::jet_image_filter`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_jet_image_filter, JetImageFilter64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: JetImageFilter64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_jet_image_filter(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_jet_image_filter(
    args: JetImageFilter64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.image.data, args.image.len, false, "image"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let image = unsafe { input(args.image.data, args.image.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let kernel = unsafe { input(args.kernel.data, args.kernel.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::jet_image_filter(image, args.shape, kernel, args.kernel_shape, out, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `JetImageFilterU64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct JetImageFilterU64 {
    /// The `image` field. See the C API reference.
    pub image: Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input64,
    /// The `shape` field. See the C API reference.
    pub shape: [usize; 2],
    /// The `kernel` field. See the C API reference.
    pub kernel: Input64,
    /// The `kernel_shape` field. See the C API reference.
    pub kernel_shape: [usize; 2],
    /// The `out` field. See the C API reference.
    pub out: Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output64,
}
/// C form of `ricemath_hep_spectral::jet_image_filter_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_jet_image_filter_u, JetImageFilterU64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: JetImageFilterU64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_jet_image_filter_u(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_jet_image_filter_u(
    args: JetImageFilterU64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.image.data, args.image.len, false, "image"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let image = unsafe { input(args.image.data, args.image.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let kernel = unsafe { input(args.kernel.data, args.kernel.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::jet_image_filter_u(
                image,
                std_dev,
                args.shape,
                kernel,
                args.kernel_shape,
                out,
                out_std_dev,
                scratch,
            )?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `FoxWolframU64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FoxWolframU64 {
    /// The `momenta` field. See the C API reference.
    pub momenta: Triples64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Triples64,
    /// The `out` field. See the C API reference.
    pub out: Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output64,
}
/// C form of `ricemath_hep_spectral::fox_wolfram_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_fox_wolfram_u, FoxWolframU64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: FoxWolframU64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_fox_wolfram_u(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_fox_wolfram_u(
    args: FoxWolframU64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            rust::fox_wolfram_u(momenta, std_dev, out, out_std_dev)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `DensityAt64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DensityAt64 {
    /// The `phi` field. See the C API reference.
    pub phi: Phi64,
    /// The `context` field. See the C API reference.
    pub context: *mut core::ffi::c_void,
    /// The `x` field. See the C API reference.
    pub x: f64,
    /// The `limits` field. See the C API reference.
    pub limits: Limits64,
    /// The `result` field. See the C API reference.
    pub result: *mut Inverted64,
}
/// C form of `ricemath_hep_spectral::density_at`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_density_at, DensityAt64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: DensityAt64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_density_at(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_density_at(args: DensityAt64, detail: *mut Detail) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let callback = args.phi.ok_or(Fault(4, "phi", "null callback"))?;
            let value = rust::density_at(
                |t| {
                    let p = callback(t, args.context);
                    (p.first, p.second)
                },
                args.x,
                &rust::InversionLimits {
                    tolerance: args.limits.tolerance,
                    t_max: args.limits.t_max,
                    max_panels: args.limits.max_panels,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Inverted64 {
                    value: value.value,
                    error: value.error,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `DistributionAt64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DistributionAt64 {
    /// The `phi` field. See the C API reference.
    pub phi: Phi64,
    /// The `context` field. See the C API reference.
    pub context: *mut core::ffi::c_void,
    /// The `x` field. See the C API reference.
    pub x: f64,
    /// The `limits` field. See the C API reference.
    pub limits: Limits64,
    /// The `result` field. See the C API reference.
    pub result: *mut Inverted64,
}
/// C form of `ricemath_hep_spectral::distribution_at`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_distribution_at, DistributionAt64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: DistributionAt64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_distribution_at(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_distribution_at(
    args: DistributionAt64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let callback = args.phi.ok_or(Fault(4, "phi", "null callback"))?;
            let value = rust::distribution_at(
                |t| {
                    let p = callback(t, args.context);
                    (p.first, p.second)
                },
                args.x,
                &rust::InversionLimits {
                    tolerance: args.limits.tolerance,
                    t_max: args.limits.t_max,
                    max_panels: args.limits.max_panels,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Inverted64 {
                    value: value.value,
                    error: value.error,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `CompoundPoissonScratchLen64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CompoundPoissonScratchLen64 {
    /// The `n` field. See the C API reference.
    pub n: usize,
    /// The `single_len` field. See the C API reference.
    pub single_len: usize,
    /// The `result` field. See the C API reference.
    pub result: *mut usize,
}
/// C form of `ricemath_hep_spectral::compound_poisson_scratch_len`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_compound_poisson_scratch_len, CompoundPoissonScratchLen64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: CompoundPoissonScratchLen64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_compound_poisson_scratch_len(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_compound_poisson_scratch_len(
    args: CompoundPoissonScratchLen64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::compound_poisson_scratch_len(args.n, args.single_len)?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `CompoundPoisson64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CompoundPoisson64 {
    /// The `mean` field. See the C API reference.
    pub mean: f64,
    /// The `single` field. See the C API reference.
    pub single: Input64,
    /// The `out` field. See the C API reference.
    pub out: Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output64,
}
/// C form of `ricemath_hep_spectral::compound_poisson`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_compound_poisson, CompoundPoisson64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: CompoundPoisson64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_compound_poisson(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_compound_poisson(
    args: CompoundPoisson64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.single.data, args.single.len, false, "single"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let single = unsafe { input(args.single.data, args.single.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::compound_poisson(args.mean, single, out, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `CompoundPoissonPanjer64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CompoundPoissonPanjer64 {
    /// The `mean` field. See the C API reference.
    pub mean: f64,
    /// The `single` field. See the C API reference.
    pub single: Input64,
    /// The `out` field. See the C API reference.
    pub out: Output64,
}
/// C form of `ricemath_hep_spectral::compound_poisson_panjer`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_compound_poisson_panjer, CompoundPoissonPanjer64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: CompoundPoissonPanjer64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_compound_poisson_panjer(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_compound_poisson_panjer(
    args: CompoundPoissonPanjer64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.single.data, args.single.len, false, "single"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let single = unsafe { input(args.single.data, args.single.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            rust::compound_poisson_panjer(args.mean, single, out)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `CompoundPoissonU64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CompoundPoissonU64 {
    /// The `mean` field. See the C API reference.
    pub mean: f64,
    /// The `single` field. See the C API reference.
    pub single: Input64,
    /// The `std_mean` field. See the C API reference.
    pub std_mean: f64,
    /// The `std_single` field. See the C API reference.
    pub std_single: Input64,
    /// The `out` field. See the C API reference.
    pub out: Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output64,
}
/// C form of `ricemath_hep_spectral::compound_poisson_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_compound_poisson_u, CompoundPoissonU64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: CompoundPoissonU64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_compound_poisson_u(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_compound_poisson_u(
    args: CompoundPoissonU64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.single.data, args.single.len, false, "single"),
        Region::new(
            args.std_single.data,
            args.std_single.len,
            false,
            "std_single",
        ),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let single = unsafe { input(args.single.data, args.single.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_single = unsafe { input(args.std_single.data, args.std_single.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::compound_poisson_u(
                args.mean,
                single,
                args.std_mean,
                std_single,
                out,
                out_std_dev,
                scratch,
            )?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `OptimalFilter64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct OptimalFilter64 {
    /// The `pulse` field. See the C API reference.
    pub pulse: Input64,
    /// The `slope` field. See the C API reference.
    pub slope: Input64,
    /// The `covariance` field. See the C API reference.
    pub covariance: Input64,
    /// The `amplitude_weights` field. See the C API reference.
    pub amplitude_weights: Output64,
    /// The `time_weights` field. See the C API reference.
    pub time_weights: Output64,
    /// The `work` field. See the C API reference.
    pub work: Output64,
    /// The `result` field. See the C API reference.
    pub result: *mut Pair64,
}
/// C form of `ricemath_hep_spectral::optimal_filter`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_optimal_filter, OptimalFilter64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: OptimalFilter64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_optimal_filter(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_optimal_filter(
    args: OptimalFilter64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.pulse.data, args.pulse.len, false, "pulse"),
        Region::new(args.slope.data, args.slope.len, false, "slope"),
        Region::new(
            args.covariance.data,
            args.covariance.len,
            false,
            "covariance",
        ),
        Region::new(
            args.amplitude_weights.data,
            args.amplitude_weights.len,
            true,
            "amplitude_weights",
        ),
        Region::new(
            args.amplitude_weights.staging,
            args.amplitude_weights.len,
            true,
            "amplitude_weights",
        ),
        Region::new(
            args.time_weights.data,
            args.time_weights.len,
            true,
            "time_weights",
        ),
        Region::new(
            args.time_weights.staging,
            args.time_weights.len,
            true,
            "time_weights",
        ),
        Region::new(args.work.data, args.work.len, true, "work"),
        Region::new(args.work.staging, args.work.len, true, "work"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let pulse = unsafe { input(args.pulse.data, args.pulse.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let slope = unsafe { input(args.slope.data, args.slope.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let covariance = unsafe { input(args.covariance.data, args.covariance.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let amplitude_weights = unsafe {
                stage(
                    args.amplitude_weights.data,
                    args.amplitude_weights.staging,
                    args.amplitude_weights.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let time_weights = unsafe {
                stage(
                    args.time_weights.data,
                    args.time_weights.staging,
                    args.time_weights.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let work = unsafe { stage(args.work.data, args.work.staging, args.work.len) };
            let value = rust::optimal_filter(
                pulse,
                slope,
                covariance,
                amplitude_weights,
                time_weights,
                work,
            )?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.amplitude_weights.staging,
                    args.amplitude_weights.data,
                    args.amplitude_weights.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.time_weights.staging,
                    args.time_weights.data,
                    args.time_weights.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.work.staging, args.work.data, args.work.len);
            }
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Pair64 {
                    first: value.0,
                    second: value.1,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `ApplyFilter64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ApplyFilter64 {
    /// The `samples` field. See the C API reference.
    pub samples: Input64,
    /// The `amplitude_weights` field. See the C API reference.
    pub amplitude_weights: Input64,
    /// The `time_weights` field. See the C API reference.
    pub time_weights: Input64,
    /// The `result` field. See the C API reference.
    pub result: *mut Pair64,
}
/// C form of `ricemath_hep_spectral::apply_filter`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_apply_filter, ApplyFilter64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: ApplyFilter64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_apply_filter(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_apply_filter(
    args: ApplyFilter64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.samples.data, args.samples.len, false, "samples"),
        Region::new(
            args.amplitude_weights.data,
            args.amplitude_weights.len,
            false,
            "amplitude_weights",
        ),
        Region::new(
            args.time_weights.data,
            args.time_weights.len,
            false,
            "time_weights",
        ),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let samples = unsafe { input(args.samples.data, args.samples.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let amplitude_weights =
                unsafe { input(args.amplitude_weights.data, args.amplitude_weights.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let time_weights = unsafe { input(args.time_weights.data, args.time_weights.len) };
            let value = rust::apply_filter(samples, amplitude_weights, time_weights)?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Pair64 {
                    first: value.0,
                    second: value.1,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `ApplyFilterU64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ApplyFilterU64 {
    /// The `samples` field. See the C API reference.
    pub samples: Input64,
    /// The `amplitude_weights` field. See the C API reference.
    pub amplitude_weights: Input64,
    /// The `time_weights` field. See the C API reference.
    pub time_weights: Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input64,
    /// The `result` field. See the C API reference.
    pub result: *mut Quad64,
}
/// C form of `ricemath_hep_spectral::apply_filter_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_apply_filter_u, ApplyFilterU64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: ApplyFilterU64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_apply_filter_u(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_apply_filter_u(
    args: ApplyFilterU64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.samples.data, args.samples.len, false, "samples"),
        Region::new(
            args.amplitude_weights.data,
            args.amplitude_weights.len,
            false,
            "amplitude_weights",
        ),
        Region::new(
            args.time_weights.data,
            args.time_weights.len,
            false,
            "time_weights",
        ),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let samples = unsafe { input(args.samples.data, args.samples.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let amplitude_weights =
                unsafe { input(args.amplitude_weights.data, args.amplitude_weights.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let time_weights = unsafe { input(args.time_weights.data, args.time_weights.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            let value = rust::apply_filter_u(samples, amplitude_weights, time_weights, std_dev)?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Quad64 {
                    value: Pair64 {
                        first: value.0.0,
                        second: value.0.1,
                    },
                    std_dev: Pair64 {
                        first: value.1.0,
                        second: value.1.1,
                    },
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `SmearScratchLen64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SmearScratchLen64 {
    /// The `n` field. See the C API reference.
    pub n: usize,
    /// The `step` field. See the C API reference.
    pub step: f64,
    /// The `resolution` field. See the C API reference.
    pub resolution: f64,
    /// The `result` field. See the C API reference.
    pub result: *mut usize,
}
/// C form of `ricemath_hep_spectral::smear_scratch_len`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear_scratch_len, SmearScratchLen64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: SmearScratchLen64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear_scratch_len(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear_scratch_len(
    args: SmearScratchLen64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::smear_scratch_len(args.n, args.step, args.resolution)?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `SmearKernelScratchLen64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SmearKernelScratchLen64 {
    /// The `n` field. See the C API reference.
    pub n: usize,
    /// The `kernel_len` field. See the C API reference.
    pub kernel_len: usize,
    /// The `result` field. See the C API reference.
    pub result: *mut usize,
}
/// C form of `ricemath_hep_spectral::smear_kernel_scratch_len`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear_kernel_scratch_len, SmearKernelScratchLen64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: SmearKernelScratchLen64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear_kernel_scratch_len(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear_kernel_scratch_len(
    args: SmearKernelScratchLen64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::smear_kernel_scratch_len(args.n, args.kernel_len)?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `Smear64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Smear64 {
    /// The `density` field. See the C API reference.
    pub density: Input64,
    /// The `step` field. See the C API reference.
    pub step: f64,
    /// The `resolution` field. See the C API reference.
    pub resolution: f64,
    /// The `out` field. See the C API reference.
    pub out: Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output64,
}
/// C form of `ricemath_hep_spectral::smear`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear, Smear64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: Smear64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear(args: Smear64, detail: *mut Detail) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let density = unsafe { input(args.density.data, args.density.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::smear(density, args.step, args.resolution, out, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `SmearKernel64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SmearKernel64 {
    /// The `density` field. See the C API reference.
    pub density: Input64,
    /// The `kernel` field. See the C API reference.
    pub kernel: Input64,
    /// The `out` field. See the C API reference.
    pub out: Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output64,
}
/// C form of `ricemath_hep_spectral::smear_kernel`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear_kernel, SmearKernel64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: SmearKernel64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear_kernel(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear_kernel(
    args: SmearKernel64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let density = unsafe { input(args.density.data, args.density.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let kernel = unsafe { input(args.kernel.data, args.kernel.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::smear_kernel(density, kernel, out, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `SmearU64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SmearU64 {
    /// The `density` field. See the C API reference.
    pub density: Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input64,
    /// The `step` field. See the C API reference.
    pub step: f64,
    /// The `resolution` field. See the C API reference.
    pub resolution: f64,
    /// The `out` field. See the C API reference.
    pub out: Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output64,
}
/// C form of `ricemath_hep_spectral::smear_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear_u, SmearU64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: SmearU64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear_u(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear_u(args: SmearU64, detail: *mut Detail) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let density = unsafe { input(args.density.data, args.density.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::smear_u(
                density,
                std_dev,
                args.step,
                args.resolution,
                out,
                out_std_dev,
                scratch,
            )?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `SmearKernelU64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SmearKernelU64 {
    /// The `density` field. See the C API reference.
    pub density: Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input64,
    /// The `kernel` field. See the C API reference.
    pub kernel: Input64,
    /// The `out` field. See the C API reference.
    pub out: Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output64,
}
/// C form of `ricemath_hep_spectral::smear_kernel_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear_kernel_u, SmearKernelU64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: SmearKernelU64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear_kernel_u(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear_kernel_u(
    args: SmearKernelU64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let density = unsafe { input(args.density.data, args.density.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let kernel = unsafe { input(args.kernel.data, args.kernel.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::smear_kernel_u(density, std_dev, kernel, out, out_std_dev, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `TransverseMomentum64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TransverseMomentum64 {
    /// The `f` field. See the C API reference.
    pub f: Integrand64,
    /// The `context` field. See the C API reference.
    pub context: *mut core::ffi::c_void,
    /// The `q` field. See the C API reference.
    pub q: f64,
    /// The `step` field. See the C API reference.
    pub step: f64,
    /// The `terms` field. See the C API reference.
    pub terms: usize,
    /// The `result` field. See the C API reference.
    pub result: *mut Inverted64,
}
/// C form of `ricemath_hep_spectral::transverse_momentum`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_transverse_momentum, TransverseMomentum64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: TransverseMomentum64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_transverse_momentum(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_transverse_momentum(
    args: TransverseMomentum64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let callback = args.f.ok_or(Fault(4, "f", "null callback"))?;
            let value = rust::transverse_momentum(
                |t| callback(t, args.context),
                args.q,
                args.step,
                args.terms,
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Inverted64 {
                    value: value.value,
                    error: value.error,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `BeamTune64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BeamTune64 {
    /// The `turns` field. See the C API reference.
    pub turns: Input64,
    /// The `work` field. See the C API reference.
    pub work: Output64,
    /// The `result` field. See the C API reference.
    pub result: *mut f64,
}
/// C form of `ricemath_hep_spectral::beam_tune`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_beam_tune, BeamTune64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: BeamTune64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_beam_tune(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_beam_tune(args: BeamTune64, detail: *mut Detail) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.turns.data, args.turns.len, false, "turns"),
        Region::new(args.work.data, args.work.len, true, "work"),
        Region::new(args.work.staging, args.work.len, true, "work"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let turns = unsafe { input(args.turns.data, args.turns.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let work = unsafe { stage(args.work.data, args.work.staging, args.work.len) };
            let value = rust::beam_tune(turns, work)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.work.staging, args.work.data, args.work.len);
            }
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `BeamTuneU64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BeamTuneU64 {
    /// The `turns` field. See the C API reference.
    pub turns: Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input64,
    /// The `work` field. See the C API reference.
    pub work: Output64,
    /// The `result` field. See the C API reference.
    pub result: *mut Pair64,
}
/// C form of `ricemath_hep_spectral::beam_tune_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_beam_tune_u, BeamTuneU64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: BeamTuneU64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_beam_tune_u(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_beam_tune_u(args: BeamTuneU64, detail: *mut Detail) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.turns.data, args.turns.len, false, "turns"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.work.data, args.work.len, true, "work"),
        Region::new(args.work.staging, args.work.len, true, "work"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let turns = unsafe { input(args.turns.data, args.turns.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let work = unsafe { stage(args.work.data, args.work.staging, args.work.len) };
            let value = rust::beam_tune_u(turns, std_dev, work)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.work.staging, args.work.data, args.work.len);
            }
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Pair64 {
                    first: value.0,
                    second: value.1,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `WienerDeconvolve64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WienerDeconvolve64 {
    /// The `data` field. See the C API reference.
    pub data: Input64,
    /// The `response` field. See the C API reference.
    pub response: Input64,
    /// The `noise_power` field. See the C API reference.
    pub noise_power: Input64,
    /// The `signal_power` field. See the C API reference.
    pub signal_power: Input64,
    /// The `out` field. See the C API reference.
    pub out: Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output64,
}
/// C form of `ricemath_hep_spectral::wiener_deconvolve`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_wiener_deconvolve, WienerDeconvolve64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: WienerDeconvolve64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_wiener_deconvolve(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_wiener_deconvolve(
    args: WienerDeconvolve64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.data.data, args.data.len, false, "data"),
        Region::new(args.response.data, args.response.len, false, "response"),
        Region::new(
            args.noise_power.data,
            args.noise_power.len,
            false,
            "noise_power",
        ),
        Region::new(
            args.signal_power.data,
            args.signal_power.len,
            false,
            "signal_power",
        ),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let data = unsafe { input(args.data.data, args.data.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let response = unsafe { input(args.response.data, args.response.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let noise_power = unsafe { input(args.noise_power.data, args.noise_power.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let signal_power = unsafe { input(args.signal_power.data, args.signal_power.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::wiener_deconvolve(data, response, noise_power, signal_power, out, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `WienerDeconvolveU64`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WienerDeconvolveU64 {
    /// The `data` field. See the C API reference.
    pub data: Input64,
    /// The `response` field. See the C API reference.
    pub response: Input64,
    /// The `noise_power` field. See the C API reference.
    pub noise_power: Input64,
    /// The `signal_power` field. See the C API reference.
    pub signal_power: Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input64,
    /// The `out` field. See the C API reference.
    pub out: Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output64,
}
/// C form of `ricemath_hep_spectral::wiener_deconvolve_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_wiener_deconvolve_u, WienerDeconvolveU64};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_wiener_deconvolve_u(
    args: WienerDeconvolveU64,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.data.data, args.data.len, false, "data"),
        Region::new(args.response.data, args.response.len, false, "response"),
        Region::new(
            args.noise_power.data,
            args.noise_power.len,
            false,
            "noise_power",
        ),
        Region::new(
            args.signal_power.data,
            args.signal_power.len,
            false,
            "signal_power",
        ),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let data = unsafe { input(args.data.data, args.data.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let response = unsafe { input(args.response.data, args.response.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let noise_power = unsafe { input(args.noise_power.data, args.noise_power.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let signal_power = unsafe { input(args.signal_power.data, args.signal_power.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::wiener_deconvolve_u(
                data,
                response,
                noise_power,
                signal_power,
                std_dev,
                out,
                out_std_dev,
                scratch,
            )?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `Input32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Input32 {
    /// The `data` field. See the C API reference.
    pub data: *const f32,
    /// The `len` field. See the C API reference.
    pub len: usize,
}
/// Arguments or values for `Triples32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Triples32 {
    /// The `data` field. See the C API reference.
    pub data: *const [f32; 3],
    /// The `len` field. See the C API reference.
    pub len: usize,
}
/// Arguments or values for `Output32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Output32 {
    /// The `data` field. See the C API reference.
    pub data: *mut f32,
    /// The `staging` field. See the C API reference.
    pub staging: *mut f32,
    /// The `len` field. See the C API reference.
    pub len: usize,
}
/// Arguments or values for `Langaus32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Langaus32 {
    /// The `location` field. See the C API reference.
    pub location: f32,
    /// The `width` field. See the C API reference.
    pub width: f32,
    /// The `sigma` field. See the C API reference.
    pub sigma: f32,
}
/// Arguments or values for `Limits32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Limits32 {
    /// The `tolerance` field. See the C API reference.
    pub tolerance: f32,
    /// The `t_max` field. See the C API reference.
    pub t_max: f32,
    /// The `max_panels` field. See the C API reference.
    pub max_panels: usize,
}
/// Arguments or values for `Pair32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Pair32 {
    /// The `first` field. See the C API reference.
    pub first: f32,
    /// The `second` field. See the C API reference.
    pub second: f32,
}
/// Arguments or values for `Quad32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Quad32 {
    /// The `value` field. See the C API reference.
    pub value: Pair32,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Pair32,
}
/// Arguments or values for `Inverted32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Inverted32 {
    /// The `value` field. See the C API reference.
    pub value: f32,
    /// The `error` field. See the C API reference.
    pub error: f32,
}
/// Characteristic function callback, with a caller context.
pub type Phi32 = Option<extern "C" fn(f32, *mut core::ffi::c_void) -> Pair32>;
/// Real integrand callback, with a caller context.
pub type Integrand32 = Option<extern "C" fn(f32, *mut core::ffi::c_void) -> f32>;
/// Arguments or values for `LangausPdf32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LangausPdf32 {
    /// The `x` field. See the C API reference.
    pub x: f32,
    /// The `parameters` field. See the C API reference.
    pub parameters: Langaus32,
    /// The `result` field. See the C API reference.
    pub result: *mut f32,
}
/// C form of `ricemath_hep_spectral::langaus_pdf`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_langaus_pdf_f32, LangausPdf32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: LangausPdf32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_langaus_pdf_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_langaus_pdf_f32(
    args: LangausPdf32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::langaus_pdf(
                args.x,
                rust::Langaus {
                    location: args.parameters.location,
                    width: args.parameters.width,
                    sigma: args.parameters.sigma,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `LangausCdf32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LangausCdf32 {
    /// The `x` field. See the C API reference.
    pub x: f32,
    /// The `parameters` field. See the C API reference.
    pub parameters: Langaus32,
    /// The `result` field. See the C API reference.
    pub result: *mut f32,
}
/// C form of `ricemath_hep_spectral::langaus_cdf`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_langaus_cdf_f32, LangausCdf32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: LangausCdf32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_langaus_cdf_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_langaus_cdf_f32(
    args: LangausCdf32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::langaus_cdf(
                args.x,
                rust::Langaus {
                    location: args.parameters.location,
                    width: args.parameters.width,
                    sigma: args.parameters.sigma,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `LangausPdfU32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LangausPdfU32 {
    /// The `x` field. See the C API reference.
    pub x: f32,
    /// The `parameters` field. See the C API reference.
    pub parameters: Langaus32,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Langaus32,
    /// The `result` field. See the C API reference.
    pub result: *mut Pair32,
}
/// C form of `ricemath_hep_spectral::langaus_pdf_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_langaus_pdf_u_f32, LangausPdfU32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: LangausPdfU32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_langaus_pdf_u_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_langaus_pdf_u_f32(
    args: LangausPdfU32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::langaus_pdf_u(
                args.x,
                rust::Langaus {
                    location: args.parameters.location,
                    width: args.parameters.width,
                    sigma: args.parameters.sigma,
                },
                rust::Langaus {
                    location: args.std_dev.location,
                    width: args.std_dev.width,
                    sigma: args.std_dev.sigma,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Pair32 {
                    first: value.0,
                    second: value.1,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `LangausCdfU32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LangausCdfU32 {
    /// The `x` field. See the C API reference.
    pub x: f32,
    /// The `parameters` field. See the C API reference.
    pub parameters: Langaus32,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Langaus32,
    /// The `result` field. See the C API reference.
    pub result: *mut Pair32,
}
/// C form of `ricemath_hep_spectral::langaus_cdf_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_langaus_cdf_u_f32, LangausCdfU32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: LangausCdfU32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_langaus_cdf_u_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_langaus_cdf_u_f32(
    args: LangausCdfU32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::langaus_cdf_u(
                args.x,
                rust::Langaus {
                    location: args.parameters.location,
                    width: args.parameters.width,
                    sigma: args.parameters.sigma,
                },
                rust::Langaus {
                    location: args.std_dev.location,
                    width: args.std_dev.width,
                    sigma: args.std_dev.sigma,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Pair32 {
                    first: value.0,
                    second: value.1,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `LangausMode32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LangausMode32 {
    /// The `parameters` field. See the C API reference.
    pub parameters: Langaus32,
    /// The `result` field. See the C API reference.
    pub result: *mut f32,
}
/// C form of `ricemath_hep_spectral::langaus_mode`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_langaus_mode_f32, LangausMode32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: LangausMode32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_langaus_mode_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_langaus_mode_f32(
    args: LangausMode32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::langaus_mode(rust::Langaus {
                location: args.parameters.location,
                width: args.parameters.width,
                sigma: args.parameters.sigma,
            })?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `FoxWolfram32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FoxWolfram32 {
    /// The `momenta` field. See the C API reference.
    pub momenta: Triples32,
    /// The `out` field. See the C API reference.
    pub out: Output32,
}
/// C form of `ricemath_hep_spectral::fox_wolfram`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_fox_wolfram_f32, FoxWolfram32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: FoxWolfram32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_fox_wolfram_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_fox_wolfram_f32(
    args: FoxWolfram32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            rust::fox_wolfram(momenta, out)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `JetImageFilter32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct JetImageFilter32 {
    /// The `image` field. See the C API reference.
    pub image: Input32,
    /// The `shape` field. See the C API reference.
    pub shape: [usize; 2],
    /// The `kernel` field. See the C API reference.
    pub kernel: Input32,
    /// The `kernel_shape` field. See the C API reference.
    pub kernel_shape: [usize; 2],
    /// The `out` field. See the C API reference.
    pub out: Output32,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output32,
}
/// C form of `ricemath_hep_spectral::jet_image_filter`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_jet_image_filter_f32, JetImageFilter32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: JetImageFilter32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_jet_image_filter_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_jet_image_filter_f32(
    args: JetImageFilter32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.image.data, args.image.len, false, "image"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let image = unsafe { input(args.image.data, args.image.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let kernel = unsafe { input(args.kernel.data, args.kernel.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::jet_image_filter(image, args.shape, kernel, args.kernel_shape, out, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `JetImageFilterU32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct JetImageFilterU32 {
    /// The `image` field. See the C API reference.
    pub image: Input32,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input32,
    /// The `shape` field. See the C API reference.
    pub shape: [usize; 2],
    /// The `kernel` field. See the C API reference.
    pub kernel: Input32,
    /// The `kernel_shape` field. See the C API reference.
    pub kernel_shape: [usize; 2],
    /// The `out` field. See the C API reference.
    pub out: Output32,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output32,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output32,
}
/// C form of `ricemath_hep_spectral::jet_image_filter_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_jet_image_filter_u_f32, JetImageFilterU32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: JetImageFilterU32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_jet_image_filter_u_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_jet_image_filter_u_f32(
    args: JetImageFilterU32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.image.data, args.image.len, false, "image"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let image = unsafe { input(args.image.data, args.image.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let kernel = unsafe { input(args.kernel.data, args.kernel.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::jet_image_filter_u(
                image,
                std_dev,
                args.shape,
                kernel,
                args.kernel_shape,
                out,
                out_std_dev,
                scratch,
            )?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `FoxWolframU32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FoxWolframU32 {
    /// The `momenta` field. See the C API reference.
    pub momenta: Triples32,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Triples32,
    /// The `out` field. See the C API reference.
    pub out: Output32,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output32,
}
/// C form of `ricemath_hep_spectral::fox_wolfram_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_fox_wolfram_u_f32, FoxWolframU32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: FoxWolframU32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_fox_wolfram_u_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_fox_wolfram_u_f32(
    args: FoxWolframU32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            rust::fox_wolfram_u(momenta, std_dev, out, out_std_dev)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `DensityAt32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DensityAt32 {
    /// The `phi` field. See the C API reference.
    pub phi: Phi32,
    /// The `context` field. See the C API reference.
    pub context: *mut core::ffi::c_void,
    /// The `x` field. See the C API reference.
    pub x: f32,
    /// The `limits` field. See the C API reference.
    pub limits: Limits32,
    /// The `result` field. See the C API reference.
    pub result: *mut Inverted32,
}
/// C form of `ricemath_hep_spectral::density_at`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_density_at_f32, DensityAt32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: DensityAt32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_density_at_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_density_at_f32(
    args: DensityAt32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let callback = args.phi.ok_or(Fault(4, "phi", "null callback"))?;
            let value = rust::density_at(
                |t| {
                    let p = callback(t, args.context);
                    (p.first, p.second)
                },
                args.x,
                &rust::InversionLimits {
                    tolerance: args.limits.tolerance,
                    t_max: args.limits.t_max,
                    max_panels: args.limits.max_panels,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Inverted32 {
                    value: value.value,
                    error: value.error,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `DistributionAt32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DistributionAt32 {
    /// The `phi` field. See the C API reference.
    pub phi: Phi32,
    /// The `context` field. See the C API reference.
    pub context: *mut core::ffi::c_void,
    /// The `x` field. See the C API reference.
    pub x: f32,
    /// The `limits` field. See the C API reference.
    pub limits: Limits32,
    /// The `result` field. See the C API reference.
    pub result: *mut Inverted32,
}
/// C form of `ricemath_hep_spectral::distribution_at`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_distribution_at_f32, DistributionAt32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: DistributionAt32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_distribution_at_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_distribution_at_f32(
    args: DistributionAt32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let callback = args.phi.ok_or(Fault(4, "phi", "null callback"))?;
            let value = rust::distribution_at(
                |t| {
                    let p = callback(t, args.context);
                    (p.first, p.second)
                },
                args.x,
                &rust::InversionLimits {
                    tolerance: args.limits.tolerance,
                    t_max: args.limits.t_max,
                    max_panels: args.limits.max_panels,
                },
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Inverted32 {
                    value: value.value,
                    error: value.error,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `CompoundPoissonScratchLen32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CompoundPoissonScratchLen32 {
    /// The `n` field. See the C API reference.
    pub n: usize,
    /// The `single_len` field. See the C API reference.
    pub single_len: usize,
    /// The `result` field. See the C API reference.
    pub result: *mut usize,
}
/// C form of `ricemath_hep_spectral::compound_poisson_scratch_len`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_compound_poisson_scratch_len_f32, CompoundPoissonScratchLen32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: CompoundPoissonScratchLen32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_compound_poisson_scratch_len_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_compound_poisson_scratch_len_f32(
    args: CompoundPoissonScratchLen32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::compound_poisson_scratch_len(args.n, args.single_len)?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `CompoundPoisson32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CompoundPoisson32 {
    /// The `mean` field. See the C API reference.
    pub mean: f32,
    /// The `single` field. See the C API reference.
    pub single: Input32,
    /// The `out` field. See the C API reference.
    pub out: Output32,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output32,
}
/// C form of `ricemath_hep_spectral::compound_poisson`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_compound_poisson_f32, CompoundPoisson32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: CompoundPoisson32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_compound_poisson_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_compound_poisson_f32(
    args: CompoundPoisson32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.single.data, args.single.len, false, "single"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let single = unsafe { input(args.single.data, args.single.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::compound_poisson(args.mean, single, out, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `CompoundPoissonPanjer32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CompoundPoissonPanjer32 {
    /// The `mean` field. See the C API reference.
    pub mean: f32,
    /// The `single` field. See the C API reference.
    pub single: Input32,
    /// The `out` field. See the C API reference.
    pub out: Output32,
}
/// C form of `ricemath_hep_spectral::compound_poisson_panjer`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_compound_poisson_panjer_f32, CompoundPoissonPanjer32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: CompoundPoissonPanjer32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_compound_poisson_panjer_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_compound_poisson_panjer_f32(
    args: CompoundPoissonPanjer32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.single.data, args.single.len, false, "single"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let single = unsafe { input(args.single.data, args.single.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            rust::compound_poisson_panjer(args.mean, single, out)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `CompoundPoissonU32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CompoundPoissonU32 {
    /// The `mean` field. See the C API reference.
    pub mean: f32,
    /// The `single` field. See the C API reference.
    pub single: Input32,
    /// The `std_mean` field. See the C API reference.
    pub std_mean: f32,
    /// The `std_single` field. See the C API reference.
    pub std_single: Input32,
    /// The `out` field. See the C API reference.
    pub out: Output32,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output32,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output32,
}
/// C form of `ricemath_hep_spectral::compound_poisson_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_compound_poisson_u_f32, CompoundPoissonU32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: CompoundPoissonU32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_compound_poisson_u_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_compound_poisson_u_f32(
    args: CompoundPoissonU32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.single.data, args.single.len, false, "single"),
        Region::new(
            args.std_single.data,
            args.std_single.len,
            false,
            "std_single",
        ),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let single = unsafe { input(args.single.data, args.single.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_single = unsafe { input(args.std_single.data, args.std_single.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::compound_poisson_u(
                args.mean,
                single,
                args.std_mean,
                std_single,
                out,
                out_std_dev,
                scratch,
            )?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `OptimalFilter32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct OptimalFilter32 {
    /// The `pulse` field. See the C API reference.
    pub pulse: Input32,
    /// The `slope` field. See the C API reference.
    pub slope: Input32,
    /// The `covariance` field. See the C API reference.
    pub covariance: Input32,
    /// The `amplitude_weights` field. See the C API reference.
    pub amplitude_weights: Output32,
    /// The `time_weights` field. See the C API reference.
    pub time_weights: Output32,
    /// The `work` field. See the C API reference.
    pub work: Output32,
    /// The `result` field. See the C API reference.
    pub result: *mut Pair32,
}
/// C form of `ricemath_hep_spectral::optimal_filter`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_optimal_filter_f32, OptimalFilter32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: OptimalFilter32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_optimal_filter_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_optimal_filter_f32(
    args: OptimalFilter32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.pulse.data, args.pulse.len, false, "pulse"),
        Region::new(args.slope.data, args.slope.len, false, "slope"),
        Region::new(
            args.covariance.data,
            args.covariance.len,
            false,
            "covariance",
        ),
        Region::new(
            args.amplitude_weights.data,
            args.amplitude_weights.len,
            true,
            "amplitude_weights",
        ),
        Region::new(
            args.amplitude_weights.staging,
            args.amplitude_weights.len,
            true,
            "amplitude_weights",
        ),
        Region::new(
            args.time_weights.data,
            args.time_weights.len,
            true,
            "time_weights",
        ),
        Region::new(
            args.time_weights.staging,
            args.time_weights.len,
            true,
            "time_weights",
        ),
        Region::new(args.work.data, args.work.len, true, "work"),
        Region::new(args.work.staging, args.work.len, true, "work"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let pulse = unsafe { input(args.pulse.data, args.pulse.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let slope = unsafe { input(args.slope.data, args.slope.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let covariance = unsafe { input(args.covariance.data, args.covariance.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let amplitude_weights = unsafe {
                stage(
                    args.amplitude_weights.data,
                    args.amplitude_weights.staging,
                    args.amplitude_weights.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let time_weights = unsafe {
                stage(
                    args.time_weights.data,
                    args.time_weights.staging,
                    args.time_weights.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let work = unsafe { stage(args.work.data, args.work.staging, args.work.len) };
            let value = rust::optimal_filter(
                pulse,
                slope,
                covariance,
                amplitude_weights,
                time_weights,
                work,
            )?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.amplitude_weights.staging,
                    args.amplitude_weights.data,
                    args.amplitude_weights.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.time_weights.staging,
                    args.time_weights.data,
                    args.time_weights.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.work.staging, args.work.data, args.work.len);
            }
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Pair32 {
                    first: value.0,
                    second: value.1,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `ApplyFilter32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ApplyFilter32 {
    /// The `samples` field. See the C API reference.
    pub samples: Input32,
    /// The `amplitude_weights` field. See the C API reference.
    pub amplitude_weights: Input32,
    /// The `time_weights` field. See the C API reference.
    pub time_weights: Input32,
    /// The `result` field. See the C API reference.
    pub result: *mut Pair32,
}
/// C form of `ricemath_hep_spectral::apply_filter`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_apply_filter_f32, ApplyFilter32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: ApplyFilter32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_apply_filter_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_apply_filter_f32(
    args: ApplyFilter32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.samples.data, args.samples.len, false, "samples"),
        Region::new(
            args.amplitude_weights.data,
            args.amplitude_weights.len,
            false,
            "amplitude_weights",
        ),
        Region::new(
            args.time_weights.data,
            args.time_weights.len,
            false,
            "time_weights",
        ),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let samples = unsafe { input(args.samples.data, args.samples.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let amplitude_weights =
                unsafe { input(args.amplitude_weights.data, args.amplitude_weights.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let time_weights = unsafe { input(args.time_weights.data, args.time_weights.len) };
            let value = rust::apply_filter(samples, amplitude_weights, time_weights)?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Pair32 {
                    first: value.0,
                    second: value.1,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `ApplyFilterU32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ApplyFilterU32 {
    /// The `samples` field. See the C API reference.
    pub samples: Input32,
    /// The `amplitude_weights` field. See the C API reference.
    pub amplitude_weights: Input32,
    /// The `time_weights` field. See the C API reference.
    pub time_weights: Input32,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input32,
    /// The `result` field. See the C API reference.
    pub result: *mut Quad32,
}
/// C form of `ricemath_hep_spectral::apply_filter_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_apply_filter_u_f32, ApplyFilterU32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: ApplyFilterU32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_apply_filter_u_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_apply_filter_u_f32(
    args: ApplyFilterU32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.samples.data, args.samples.len, false, "samples"),
        Region::new(
            args.amplitude_weights.data,
            args.amplitude_weights.len,
            false,
            "amplitude_weights",
        ),
        Region::new(
            args.time_weights.data,
            args.time_weights.len,
            false,
            "time_weights",
        ),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let samples = unsafe { input(args.samples.data, args.samples.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let amplitude_weights =
                unsafe { input(args.amplitude_weights.data, args.amplitude_weights.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let time_weights = unsafe { input(args.time_weights.data, args.time_weights.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            let value = rust::apply_filter_u(samples, amplitude_weights, time_weights, std_dev)?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Quad32 {
                    value: Pair32 {
                        first: value.0.0,
                        second: value.0.1,
                    },
                    std_dev: Pair32 {
                        first: value.1.0,
                        second: value.1.1,
                    },
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `SmearScratchLen32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SmearScratchLen32 {
    /// The `n` field. See the C API reference.
    pub n: usize,
    /// The `step` field. See the C API reference.
    pub step: f32,
    /// The `resolution` field. See the C API reference.
    pub resolution: f32,
    /// The `result` field. See the C API reference.
    pub result: *mut usize,
}
/// C form of `ricemath_hep_spectral::smear_scratch_len`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear_scratch_len_f32, SmearScratchLen32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: SmearScratchLen32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear_scratch_len_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear_scratch_len_f32(
    args: SmearScratchLen32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::smear_scratch_len(args.n, args.step, args.resolution)?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `SmearKernelScratchLen32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SmearKernelScratchLen32 {
    /// The `n` field. See the C API reference.
    pub n: usize,
    /// The `kernel_len` field. See the C API reference.
    pub kernel_len: usize,
    /// The `result` field. See the C API reference.
    pub result: *mut usize,
}
/// C form of `ricemath_hep_spectral::smear_kernel_scratch_len`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear_kernel_scratch_len_f32, SmearKernelScratchLen32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: SmearKernelScratchLen32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear_kernel_scratch_len_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear_kernel_scratch_len_f32(
    args: SmearKernelScratchLen32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let value = rust::smear_kernel_scratch_len(args.n, args.kernel_len)?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `Smear32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Smear32 {
    /// The `density` field. See the C API reference.
    pub density: Input32,
    /// The `step` field. See the C API reference.
    pub step: f32,
    /// The `resolution` field. See the C API reference.
    pub resolution: f32,
    /// The `out` field. See the C API reference.
    pub out: Output32,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output32,
}
/// C form of `ricemath_hep_spectral::smear`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear_f32, Smear32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: Smear32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear_f32(args: Smear32, detail: *mut Detail) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let density = unsafe { input(args.density.data, args.density.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::smear(density, args.step, args.resolution, out, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `SmearKernel32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SmearKernel32 {
    /// The `density` field. See the C API reference.
    pub density: Input32,
    /// The `kernel` field. See the C API reference.
    pub kernel: Input32,
    /// The `out` field. See the C API reference.
    pub out: Output32,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output32,
}
/// C form of `ricemath_hep_spectral::smear_kernel`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear_kernel_f32, SmearKernel32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: SmearKernel32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear_kernel_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear_kernel_f32(
    args: SmearKernel32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let density = unsafe { input(args.density.data, args.density.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let kernel = unsafe { input(args.kernel.data, args.kernel.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::smear_kernel(density, kernel, out, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `SmearU32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SmearU32 {
    /// The `density` field. See the C API reference.
    pub density: Input32,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input32,
    /// The `step` field. See the C API reference.
    pub step: f32,
    /// The `resolution` field. See the C API reference.
    pub resolution: f32,
    /// The `out` field. See the C API reference.
    pub out: Output32,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output32,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output32,
}
/// C form of `ricemath_hep_spectral::smear_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear_u_f32, SmearU32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: SmearU32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear_u_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear_u_f32(args: SmearU32, detail: *mut Detail) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let density = unsafe { input(args.density.data, args.density.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::smear_u(
                density,
                std_dev,
                args.step,
                args.resolution,
                out,
                out_std_dev,
                scratch,
            )?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `SmearKernelU32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SmearKernelU32 {
    /// The `density` field. See the C API reference.
    pub density: Input32,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input32,
    /// The `kernel` field. See the C API reference.
    pub kernel: Input32,
    /// The `out` field. See the C API reference.
    pub out: Output32,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output32,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output32,
}
/// C form of `ricemath_hep_spectral::smear_kernel_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_smear_kernel_u_f32, SmearKernelU32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: SmearKernelU32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_smear_kernel_u_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_smear_kernel_u_f32(
    args: SmearKernelU32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let density = unsafe { input(args.density.data, args.density.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let kernel = unsafe { input(args.kernel.data, args.kernel.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::smear_kernel_u(density, std_dev, kernel, out, out_std_dev, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `TransverseMomentum32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TransverseMomentum32 {
    /// The `f` field. See the C API reference.
    pub f: Integrand32,
    /// The `context` field. See the C API reference.
    pub context: *mut core::ffi::c_void,
    /// The `q` field. See the C API reference.
    pub q: f32,
    /// The `step` field. See the C API reference.
    pub step: f32,
    /// The `terms` field. See the C API reference.
    pub terms: usize,
    /// The `result` field. See the C API reference.
    pub result: *mut Inverted32,
}
/// C form of `ricemath_hep_spectral::transverse_momentum`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_transverse_momentum_f32, TransverseMomentum32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: TransverseMomentum32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_transverse_momentum_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_transverse_momentum_f32(
    args: TransverseMomentum32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            let callback = args.f.ok_or(Fault(4, "f", "null callback"))?;
            let value = rust::transverse_momentum(
                |t| callback(t, args.context),
                args.q,
                args.step,
                args.terms,
            )?;
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Inverted32 {
                    value: value.value,
                    error: value.error,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `BeamTune32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BeamTune32 {
    /// The `turns` field. See the C API reference.
    pub turns: Input32,
    /// The `work` field. See the C API reference.
    pub work: Output32,
    /// The `result` field. See the C API reference.
    pub result: *mut f32,
}
/// C form of `ricemath_hep_spectral::beam_tune`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_beam_tune_f32, BeamTune32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: BeamTune32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_beam_tune_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_beam_tune_f32(
    args: BeamTune32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.turns.data, args.turns.len, false, "turns"),
        Region::new(args.work.data, args.work.len, true, "work"),
        Region::new(args.work.staging, args.work.len, true, "work"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let turns = unsafe { input(args.turns.data, args.turns.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let work = unsafe { stage(args.work.data, args.work.staging, args.work.len) };
            let value = rust::beam_tune(turns, work)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.work.staging, args.work.data, args.work.len);
            }
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(value);
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `BeamTuneU32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BeamTuneU32 {
    /// The `turns` field. See the C API reference.
    pub turns: Input32,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input32,
    /// The `work` field. See the C API reference.
    pub work: Output32,
    /// The `result` field. See the C API reference.
    pub result: *mut Pair32,
}
/// C form of `ricemath_hep_spectral::beam_tune_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_beam_tune_u_f32, BeamTuneU32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: BeamTuneU32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_beam_tune_u_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_beam_tune_u_f32(
    args: BeamTuneU32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.turns.data, args.turns.len, false, "turns"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.work.data, args.work.len, true, "work"),
        Region::new(args.work.staging, args.work.len, true, "work"),
        Region::new(args.result, 1, true, "result"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let turns = unsafe { input(args.turns.data, args.turns.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let work = unsafe { stage(args.work.data, args.work.staging, args.work.len) };
            let value = rust::beam_tune_u(turns, std_dev, work)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.work.staging, args.work.data, args.work.len);
            }
            // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
            unsafe {
                args.result.write(Pair32 {
                    first: value.0,
                    second: value.1,
                });
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `WienerDeconvolve32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WienerDeconvolve32 {
    /// The `data` field. See the C API reference.
    pub data: Input32,
    /// The `response` field. See the C API reference.
    pub response: Input32,
    /// The `noise_power` field. See the C API reference.
    pub noise_power: Input32,
    /// The `signal_power` field. See the C API reference.
    pub signal_power: Input32,
    /// The `out` field. See the C API reference.
    pub out: Output32,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output32,
}
/// C form of `ricemath_hep_spectral::wiener_deconvolve`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_wiener_deconvolve_f32, WienerDeconvolve32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: WienerDeconvolve32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_wiener_deconvolve_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_wiener_deconvolve_f32(
    args: WienerDeconvolve32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.data.data, args.data.len, false, "data"),
        Region::new(args.response.data, args.response.len, false, "response"),
        Region::new(
            args.noise_power.data,
            args.noise_power.len,
            false,
            "noise_power",
        ),
        Region::new(
            args.signal_power.data,
            args.signal_power.len,
            false,
            "signal_power",
        ),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let data = unsafe { input(args.data.data, args.data.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let response = unsafe { input(args.response.data, args.response.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let noise_power = unsafe { input(args.noise_power.data, args.noise_power.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let signal_power = unsafe { input(args.signal_power.data, args.signal_power.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::wiener_deconvolve(data, response, noise_power, signal_power, out, scratch)?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

/// Arguments or values for `WienerDeconvolveU32`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WienerDeconvolveU32 {
    /// The `data` field. See the C API reference.
    pub data: Input32,
    /// The `response` field. See the C API reference.
    pub response: Input32,
    /// The `noise_power` field. See the C API reference.
    pub noise_power: Input32,
    /// The `signal_power` field. See the C API reference.
    pub signal_power: Input32,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: Input32,
    /// The `out` field. See the C API reference.
    pub out: Output32,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: Output32,
    /// The `scratch` field. See the C API reference.
    pub scratch: Output32,
}
/// C form of `ricemath_hep_spectral::wiener_deconvolve_u`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{rm_hepspectral_wiener_deconvolve_u_f32, WienerDeconvolveU32};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, core::ptr::null_mut()) };
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_hepspectral_wiener_deconvolve_u_f32(
    args: WienerDeconvolveU32,
    detail: *mut Detail,
) -> i32 {
    let regions = [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.data.data, args.data.len, false, "data"),
        Region::new(args.response.data, args.response.len, false, "response"),
        Region::new(
            args.noise_power.data,
            args.noise_power.len,
            false,
            "noise_power",
        ),
        Region::new(
            args.signal_power.data,
            args.signal_power.len,
            false,
            "signal_power",
        ),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.out.data, args.out.len, true, "out"),
        Region::new(args.out.staging, args.out.len, true, "out"),
        Region::new(
            args.out_std_dev.data,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(
            args.out_std_dev.staging,
            args.out_std_dev.len,
            true,
            "out_std_dev",
        ),
        Region::new(args.scratch.data, args.scratch.len, true, "scratch"),
        Region::new(args.scratch.staging, args.scratch.len, true, "scratch"),
    ];
    // SAFETY: Validation checks the optional detail range before it writes it.
    if let Err(status) = unsafe { validate(detail, &regions) } {
        return status;
    }
    let outcome =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
            // SAFETY: The caller supplies initialized data in the validated range.
            let data = unsafe { input(args.data.data, args.data.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let response = unsafe { input(args.response.data, args.response.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let noise_power = unsafe { input(args.noise_power.data, args.noise_power.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let signal_power = unsafe { input(args.signal_power.data, args.signal_power.len) };
            // SAFETY: The caller supplies initialized data in the validated range.
            let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let out_std_dev = unsafe {
                stage(
                    args.out_std_dev.data,
                    args.out_std_dev.staging,
                    args.out_std_dev.len,
                )
            };
            // SAFETY: The caller contract and checked disjoint ranges permit staging.
            let scratch =
                unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
            rust::wiener_deconvolve_u(
                data,
                response,
                noise_power,
                signal_power,
                std_dev,
                out,
                out_std_dev,
                scratch,
            )?;
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(args.out.staging, args.out.data, args.out.len);
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.out_std_dev.staging,
                    args.out_std_dev.data,
                    args.out_std_dev.len,
                );
            }
            // SAFETY: The validated destination and staging ranges are disjoint and live.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    args.scratch.staging,
                    args.scratch.data,
                    args.scratch.len,
                );
            }
            Ok(())
        }))
        .unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}
