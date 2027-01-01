//! Concrete C exports. Declared in the C header.
use crate::boundary::{Detail, Fault, Region, commit, finish, input, stage, validate};
use ricemath_hep_spectral as rust;

// Keep the checks, panic barrier, status mapping, and documentation in one place.
// Empty batch arguments succeed; other zeroed argument records give an error.
macro_rules! c_export {
    ($name:ident, $Args:ident, $args:ident, $detail:ident,
     [$($region:expr),* $(,)?], $body:block) => {
        c_export! { $name, $Args, $args, $detail, [$($region),*], $body, "assert_ne!" }
    };
    ($name:ident, $Args:ident, $args:ident, $detail:ident,
     [$($region:expr),* $(,)?], $body:block, $assertion:literal) => {
        #[doc = concat!("C form of `", stringify!($name), "`. See `docs/c-api.md`.

",
            "# Errors
Returns the status kind. Outputs change only on success.

",
            "# Safety
All nonempty ranges must be live and initialized. Writable ranges must be ",
            "disjoint. Callbacks must return normally and must not change writable buffers.

",
            "# Examples
```
use ricemath_hep_spectral_capi::{", stringify!($name), ", ",
            stringify!($Args), "};
// SAFETY: All argument fields admit zero.
let args: ",
            stringify!($Args), " = unsafe { core::mem::zeroed() };
",
            "// SAFETY: The boundary rejects nonempty null ranges before use.
", $assertion, "(unsafe { ",
            stringify!($name), "(args, core::ptr::null_mut()) }, 0);
```")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($args: $Args, $detail: *mut Detail) -> i32 {
            let regions = [$($region),*];
            // SAFETY: Validation checks the optional detail range before it writes it.
            if let Err(status) = unsafe { validate($detail, &regions) } {
                return status;
            }
            let outcome = std::panic::catch_unwind(core::panic::AssertUnwindSafe(
                || -> Result<(), Fault> { $body }
            )).unwrap_or(Err(Fault(5, "internal", "Rust panic")));
            // SAFETY: The optional detail object passed validation and is disjoint.
            unsafe { finish($detail, outcome) }
        }
    };
}

// One implementation serves both concrete floating point ABIs.
macro_rules! precision {
    ($Input64:ident, $f64:ident, $Triples64:ident, $Output64:ident, $Langaus64:ident, $Limits64:ident, $Pair64:ident, $Quad64:ident, $Inverted64:ident, $Phi64:ident, $Integrand64:ident, $LangausPdf64:ident, $rm_hepspectral_langaus_pdf:ident, $LangausCdf64:ident, $rm_hepspectral_langaus_cdf:ident, $LangausPdfU64:ident, $rm_hepspectral_langaus_pdf_u:ident, $LangausCdfU64:ident, $rm_hepspectral_langaus_cdf_u:ident, $LangausMode64:ident, $rm_hepspectral_langaus_mode:ident, $FoxWolfram64:ident, $rm_hepspectral_fox_wolfram:ident, $JetImageFilter64:ident, $rm_hepspectral_jet_image_filter:ident, $JetImageFilterU64:ident, $rm_hepspectral_jet_image_filter_u:ident, $FoxWolframU64:ident, $rm_hepspectral_fox_wolfram_u:ident, $DensityAt64:ident, $rm_hepspectral_density_at:ident, $DistributionAt64:ident, $rm_hepspectral_distribution_at:ident, $CompoundPoissonScratchLen64:ident, $rm_hepspectral_compound_poisson_scratch_len:ident, $CompoundPoisson64:ident, $rm_hepspectral_compound_poisson:ident, $CompoundPoissonPanjer64:ident, $rm_hepspectral_compound_poisson_panjer:ident, $CompoundPoissonU64:ident, $rm_hepspectral_compound_poisson_u:ident, $OptimalFilter64:ident, $rm_hepspectral_optimal_filter:ident, $ApplyFilter64:ident, $rm_hepspectral_apply_filter:ident, $ApplyFilterU64:ident, $rm_hepspectral_apply_filter_u:ident, $SmearScratchLen64:ident, $rm_hepspectral_smear_scratch_len:ident, $SmearKernelScratchLen64:ident, $rm_hepspectral_smear_kernel_scratch_len:ident, $Smear64:ident, $rm_hepspectral_smear:ident, $SmearKernel64:ident, $rm_hepspectral_smear_kernel:ident, $SmearU64:ident, $rm_hepspectral_smear_u:ident, $SmearKernelU64:ident, $rm_hepspectral_smear_kernel_u:ident, $TransverseMomentum64:ident, $rm_hepspectral_transverse_momentum:ident, $BeamTune64:ident, $rm_hepspectral_beam_tune:ident, $BeamTuneU64:ident, $rm_hepspectral_beam_tune_u:ident, $WienerDeconvolve64:ident, $rm_hepspectral_wiener_deconvolve:ident, $WienerDeconvolveU64:ident, $rm_hepspectral_wiener_deconvolve_u:ident) => {
/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $Input64 {
    /// The `data` field. See the C API reference.
    pub data: *const $f64,
    /// The `len` field. See the C API reference.
    pub len: usize,
}
/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $Triples64 {
    /// The `data` field. See the C API reference.
    pub data: *const [$f64; 3],
    /// The `len` field. See the C API reference.
    pub len: usize,
}
/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $Output64 {
    /// The `data` field. See the C API reference.
    pub data: *mut $f64,
    /// The `staging` field. See the C API reference.
    pub staging: *mut $f64,
    /// The `len` field. See the C API reference.
    pub len: usize,
}
/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $Langaus64 {
    /// The `location` field. See the C API reference.
    pub location: $f64,
    /// The `width` field. See the C API reference.
    pub width: $f64,
    /// The `sigma` field. See the C API reference.
    pub sigma: $f64,
}
/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $Limits64 {
    /// The `tolerance` field. See the C API reference.
    pub tolerance: $f64,
    /// The `t_max` field. See the C API reference.
    pub t_max: $f64,
    /// The `max_panels` field. See the C API reference.
    pub max_panels: usize,
}
/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $Pair64 {
    /// The `first` field. See the C API reference.
    pub first: $f64,
    /// The `second` field. See the C API reference.
    pub second: $f64,
}
/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $Quad64 {
    /// The `value` field. See the C API reference.
    pub value: $Pair64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Pair64,
}
/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $Inverted64 {
    /// The `value` field. See the C API reference.
    pub value: $f64,
    /// The `error` field. See the C API reference.
    pub error: $f64,
}
/// Characteristic function callback, with a caller context.
pub type $Phi64 = Option<extern "C" fn($f64, *mut core::ffi::c_void) -> $Pair64>;
/// Real integrand callback, with a caller context.
pub type $Integrand64 = Option<extern "C" fn($f64, *mut core::ffi::c_void) -> $f64>;
/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $LangausPdf64 {
    /// The `x` field. See the C API reference.
    pub x: $f64,
    /// The `parameters` field. See the C API reference.
    pub parameters: $Langaus64,
    /// The `result` field. See the C API reference.
    pub result: *mut $f64,
}
c_export! { $rm_hepspectral_langaus_pdf, $LangausPdf64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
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
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $LangausCdf64 {
    /// The `x` field. See the C API reference.
    pub x: $f64,
    /// The `parameters` field. See the C API reference.
    pub parameters: $Langaus64,
    /// The `result` field. See the C API reference.
    pub result: *mut $f64,
}
c_export! { $rm_hepspectral_langaus_cdf, $LangausCdf64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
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
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $LangausPdfU64 {
    /// The `x` field. See the C API reference.
    pub x: $f64,
    /// The `parameters` field. See the C API reference.
    pub parameters: $Langaus64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Langaus64,
    /// The `result` field. See the C API reference.
    pub result: *mut $Pair64,
}
c_export! { $rm_hepspectral_langaus_pdf_u, $LangausPdfU64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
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
        args.result.write($Pair64::from(value));
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $LangausCdfU64 {
    /// The `x` field. See the C API reference.
    pub x: $f64,
    /// The `parameters` field. See the C API reference.
    pub parameters: $Langaus64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Langaus64,
    /// The `result` field. See the C API reference.
    pub result: *mut $Pair64,
}
c_export! { $rm_hepspectral_langaus_cdf_u, $LangausCdfU64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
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
        args.result.write($Pair64::from(value));
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $LangausMode64 {
    /// The `parameters` field. See the C API reference.
    pub parameters: $Langaus64,
    /// The `result` field. See the C API reference.
    pub result: *mut $f64,
}
c_export! { $rm_hepspectral_langaus_mode, $LangausMode64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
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
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $FoxWolfram64 {
    /// The `momenta` field. See the C API reference.
    pub momenta: $Triples64,
    /// The `out` field. See the C API reference.
    pub out: $Output64,
}
c_export! { $rm_hepspectral_fox_wolfram, $FoxWolfram64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        args.out.data_region("out"),
        args.out.staging_region("out"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
    rust::fox_wolfram(momenta, out)?;
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.out.staging, args.out.data, args.out.len);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $JetImageFilter64 {
    /// The `image` field. See the C API reference.
    pub image: $Input64,
    /// The `shape` field. See the C API reference.
    pub shape: [usize; 2],
    /// The `kernel` field. See the C API reference.
    pub kernel: $Input64,
    /// The `kernel_shape` field. See the C API reference.
    pub kernel_shape: [usize; 2],
    /// The `out` field. See the C API reference.
    pub out: $Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: $Output64,
}
c_export! { $rm_hepspectral_jet_image_filter, $JetImageFilter64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.image.data, args.image.len, false, "image"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        args.out.data_region("out"),
        args.out.staging_region("out"),
        args.scratch.data_region("scratch"),
        args.scratch.staging_region("scratch"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let image = unsafe { input(args.image.data, args.image.len) };
    // SAFETY: The caller supplies initialized data in the validated range.
    let kernel = unsafe { input(args.kernel.data, args.kernel.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let scratch = unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
    rust::jet_image_filter(image, args.shape, kernel, args.kernel_shape, out, scratch)?;
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.out.staging, args.out.data, args.out.len);
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.scratch.staging, args.scratch.data, args.scratch.len);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $JetImageFilterU64 {
    /// The `image` field. See the C API reference.
    pub image: $Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Input64,
    /// The `shape` field. See the C API reference.
    pub shape: [usize; 2],
    /// The `kernel` field. See the C API reference.
    pub kernel: $Input64,
    /// The `kernel_shape` field. See the C API reference.
    pub kernel_shape: [usize; 2],
    /// The `out` field. See the C API reference.
    pub out: $Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: $Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: $Output64,
}
c_export! { $rm_hepspectral_jet_image_filter_u, $JetImageFilterU64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.image.data, args.image.len, false, "image"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        args.out.data_region("out"),
        args.out.staging_region("out"),
        args.out_std_dev.data_region("out_std_dev"),
        args.out_std_dev.staging_region("out_std_dev"),
        args.scratch.data_region("scratch"),
        args.scratch.staging_region("scratch"),
    ], {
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
    let scratch = unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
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
        commit(args.out.staging, args.out.data, args.out.len);
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(
            args.out_std_dev.staging,
            args.out_std_dev.data,
            args.out_std_dev.len,
        );
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.scratch.staging, args.scratch.data, args.scratch.len);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $FoxWolframU64 {
    /// The `momenta` field. See the C API reference.
    pub momenta: $Triples64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Triples64,
    /// The `out` field. See the C API reference.
    pub out: $Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: $Output64,
}
c_export! { $rm_hepspectral_fox_wolfram_u, $FoxWolframU64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        args.out.data_region("out"),
        args.out.staging_region("out"),
        args.out_std_dev.data_region("out_std_dev"),
        args.out_std_dev.staging_region("out_std_dev"),
    ], {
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
        commit(args.out.staging, args.out.data, args.out.len);
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(
            args.out_std_dev.staging,
            args.out_std_dev.data,
            args.out_std_dev.len,
        );
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $DensityAt64 {
    /// The `phi` field. See the C API reference.
    pub phi: $Phi64,
    /// The `context` field. See the C API reference.
    pub context: *mut core::ffi::c_void,
    /// The `x` field. See the C API reference.
    pub x: $f64,
    /// The `limits` field. See the C API reference.
    pub limits: $Limits64,
    /// The `result` field. See the C API reference.
    pub result: *mut $Inverted64,
}
c_export! { $rm_hepspectral_density_at, $DensityAt64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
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
        args.result.write($Inverted64::from(value));
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $DistributionAt64 {
    /// The `phi` field. See the C API reference.
    pub phi: $Phi64,
    /// The `context` field. See the C API reference.
    pub context: *mut core::ffi::c_void,
    /// The `x` field. See the C API reference.
    pub x: $f64,
    /// The `limits` field. See the C API reference.
    pub limits: $Limits64,
    /// The `result` field. See the C API reference.
    pub result: *mut $Inverted64,
}
c_export! { $rm_hepspectral_distribution_at, $DistributionAt64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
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
        args.result.write($Inverted64::from(value));
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $CompoundPoissonScratchLen64 {
    /// The `n` field. See the C API reference.
    pub n: usize,
    /// The `single_len` field. See the C API reference.
    pub single_len: usize,
    /// The `result` field. See the C API reference.
    pub result: *mut usize,
}
c_export! { $rm_hepspectral_compound_poisson_scratch_len, $CompoundPoissonScratchLen64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
    let value = rust::compound_poisson_scratch_len(args.n, args.single_len)?;
    // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
    unsafe {
        args.result.write(value);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $CompoundPoisson64 {
    /// The `mean` field. See the C API reference.
    pub mean: $f64,
    /// The `single` field. See the C API reference.
    pub single: $Input64,
    /// The `out` field. See the C API reference.
    pub out: $Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: $Output64,
}
c_export! { $rm_hepspectral_compound_poisson, $CompoundPoisson64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.single.data, args.single.len, false, "single"),
        args.out.data_region("out"),
        args.out.staging_region("out"),
        args.scratch.data_region("scratch"),
        args.scratch.staging_region("scratch"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let single = unsafe { input(args.single.data, args.single.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let scratch = unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
    rust::compound_poisson(args.mean, single, out, scratch)?;
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.out.staging, args.out.data, args.out.len);
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.scratch.staging, args.scratch.data, args.scratch.len);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $CompoundPoissonPanjer64 {
    /// The `mean` field. See the C API reference.
    pub mean: $f64,
    /// The `single` field. See the C API reference.
    pub single: $Input64,
    /// The `out` field. See the C API reference.
    pub out: $Output64,
}
c_export! { $rm_hepspectral_compound_poisson_panjer, $CompoundPoissonPanjer64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.single.data, args.single.len, false, "single"),
        args.out.data_region("out"),
        args.out.staging_region("out"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let single = unsafe { input(args.single.data, args.single.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
    rust::compound_poisson_panjer(args.mean, single, out)?;
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.out.staging, args.out.data, args.out.len);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $CompoundPoissonU64 {
    /// The `mean` field. See the C API reference.
    pub mean: $f64,
    /// The `single` field. See the C API reference.
    pub single: $Input64,
    /// The `std_mean` field. See the C API reference.
    pub std_mean: $f64,
    /// The `std_single` field. See the C API reference.
    pub std_single: $Input64,
    /// The `out` field. See the C API reference.
    pub out: $Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: $Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: $Output64,
}
c_export! { $rm_hepspectral_compound_poisson_u, $CompoundPoissonU64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.single.data, args.single.len, false, "single"),
        Region::new(
            args.std_single.data,
            args.std_single.len,
            false,
            "std_single",
        ),
        args.out.data_region("out"),
        args.out.staging_region("out"),
        args.out_std_dev.data_region("out_std_dev"),
        args.out_std_dev.staging_region("out_std_dev"),
        args.scratch.data_region("scratch"),
        args.scratch.staging_region("scratch"),
    ], {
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
    let scratch = unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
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
        commit(args.out.staging, args.out.data, args.out.len);
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(
            args.out_std_dev.staging,
            args.out_std_dev.data,
            args.out_std_dev.len,
        );
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.scratch.staging, args.scratch.data, args.scratch.len);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $OptimalFilter64 {
    /// The `pulse` field. See the C API reference.
    pub pulse: $Input64,
    /// The `slope` field. See the C API reference.
    pub slope: $Input64,
    /// The `covariance` field. See the C API reference.
    pub covariance: $Input64,
    /// The `amplitude_weights` field. See the C API reference.
    pub amplitude_weights: $Output64,
    /// The `time_weights` field. See the C API reference.
    pub time_weights: $Output64,
    /// The `work` field. See the C API reference.
    pub work: $Output64,
    /// The `result` field. See the C API reference.
    pub result: *mut $Pair64,
}
c_export! { $rm_hepspectral_optimal_filter, $OptimalFilter64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.pulse.data, args.pulse.len, false, "pulse"),
        Region::new(args.slope.data, args.slope.len, false, "slope"),
        Region::new(
            args.covariance.data,
            args.covariance.len,
            false,
            "covariance",
        ),
        args.amplitude_weights.data_region("amplitude_weights"),
        args.amplitude_weights.staging_region("amplitude_weights"),
        args.time_weights.data_region("time_weights"),
        args.time_weights.staging_region("time_weights"),
        args.work.data_region("work"),
        args.work.staging_region("work"),
        Region::new(args.result, 1, true, "result"),
    ], {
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
        commit(
            args.amplitude_weights.staging,
            args.amplitude_weights.data,
            args.amplitude_weights.len,
        );
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(
            args.time_weights.staging,
            args.time_weights.data,
            args.time_weights.len,
        );
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.work.staging, args.work.data, args.work.len);
    }
    // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
    unsafe {
        args.result.write($Pair64::from(value));
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $ApplyFilter64 {
    /// The `samples` field. See the C API reference.
    pub samples: $Input64,
    /// The `amplitude_weights` field. See the C API reference.
    pub amplitude_weights: $Input64,
    /// The `time_weights` field. See the C API reference.
    pub time_weights: $Input64,
    /// The `result` field. See the C API reference.
    pub result: *mut $Pair64,
}
c_export! { $rm_hepspectral_apply_filter, $ApplyFilter64, args, detail, [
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
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let samples = unsafe { input(args.samples.data, args.samples.len) };
    // SAFETY: The caller supplies initialized data in the validated range.
    let amplitude_weights = unsafe { input(args.amplitude_weights.data, args.amplitude_weights.len) };
    // SAFETY: The caller supplies initialized data in the validated range.
    let time_weights = unsafe { input(args.time_weights.data, args.time_weights.len) };
    let value = rust::apply_filter(samples, amplitude_weights, time_weights)?;
    // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
    unsafe {
        args.result.write($Pair64::from(value));
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $ApplyFilterU64 {
    /// The `samples` field. See the C API reference.
    pub samples: $Input64,
    /// The `amplitude_weights` field. See the C API reference.
    pub amplitude_weights: $Input64,
    /// The `time_weights` field. See the C API reference.
    pub time_weights: $Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Input64,
    /// The `result` field. See the C API reference.
    pub result: *mut $Quad64,
}
c_export! { $rm_hepspectral_apply_filter_u, $ApplyFilterU64, args, detail, [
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
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let samples = unsafe { input(args.samples.data, args.samples.len) };
    // SAFETY: The caller supplies initialized data in the validated range.
    let amplitude_weights = unsafe { input(args.amplitude_weights.data, args.amplitude_weights.len) };
    // SAFETY: The caller supplies initialized data in the validated range.
    let time_weights = unsafe { input(args.time_weights.data, args.time_weights.len) };
    // SAFETY: The caller supplies initialized data in the validated range.
    let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
    let value = rust::apply_filter_u(samples, amplitude_weights, time_weights, std_dev)?;
    // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
    unsafe {
        args.result.write($Quad64::from(value));
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $SmearScratchLen64 {
    /// The `n` field. See the C API reference.
    pub n: usize,
    /// The `step` field. See the C API reference.
    pub step: $f64,
    /// The `resolution` field. See the C API reference.
    pub resolution: $f64,
    /// The `result` field. See the C API reference.
    pub result: *mut usize,
}
c_export! { $rm_hepspectral_smear_scratch_len, $SmearScratchLen64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
    let value = rust::smear_scratch_len(args.n, args.step, args.resolution)?;
    // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
    unsafe {
        args.result.write(value);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $SmearKernelScratchLen64 {
    /// The `n` field. See the C API reference.
    pub n: usize,
    /// The `kernel_len` field. See the C API reference.
    pub kernel_len: usize,
    /// The `result` field. See the C API reference.
    pub result: *mut usize,
}
c_export! { $rm_hepspectral_smear_kernel_scratch_len, $SmearKernelScratchLen64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
    let value = rust::smear_kernel_scratch_len(args.n, args.kernel_len)?;
    // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
    unsafe {
        args.result.write(value);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $Smear64 {
    /// The `density` field. See the C API reference.
    pub density: $Input64,
    /// The `step` field. See the C API reference.
    pub step: $f64,
    /// The `resolution` field. See the C API reference.
    pub resolution: $f64,
    /// The `out` field. See the C API reference.
    pub out: $Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: $Output64,
}
c_export! { $rm_hepspectral_smear, $Smear64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        args.out.data_region("out"),
        args.out.staging_region("out"),
        args.scratch.data_region("scratch"),
        args.scratch.staging_region("scratch"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let density = unsafe { input(args.density.data, args.density.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let scratch = unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
    rust::smear(density, args.step, args.resolution, out, scratch)?;
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.out.staging, args.out.data, args.out.len);
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.scratch.staging, args.scratch.data, args.scratch.len);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $SmearKernel64 {
    /// The `density` field. See the C API reference.
    pub density: $Input64,
    /// The `kernel` field. See the C API reference.
    pub kernel: $Input64,
    /// The `out` field. See the C API reference.
    pub out: $Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: $Output64,
}
c_export! { $rm_hepspectral_smear_kernel, $SmearKernel64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        args.out.data_region("out"),
        args.out.staging_region("out"),
        args.scratch.data_region("scratch"),
        args.scratch.staging_region("scratch"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let density = unsafe { input(args.density.data, args.density.len) };
    // SAFETY: The caller supplies initialized data in the validated range.
    let kernel = unsafe { input(args.kernel.data, args.kernel.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let out = unsafe { stage(args.out.data, args.out.staging, args.out.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let scratch = unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
    rust::smear_kernel(density, kernel, out, scratch)?;
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.out.staging, args.out.data, args.out.len);
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.scratch.staging, args.scratch.data, args.scratch.len);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $SmearU64 {
    /// The `density` field. See the C API reference.
    pub density: $Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Input64,
    /// The `step` field. See the C API reference.
    pub step: $f64,
    /// The `resolution` field. See the C API reference.
    pub resolution: $f64,
    /// The `out` field. See the C API reference.
    pub out: $Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: $Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: $Output64,
}
c_export! { $rm_hepspectral_smear_u, $SmearU64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        args.out.data_region("out"),
        args.out.staging_region("out"),
        args.out_std_dev.data_region("out_std_dev"),
        args.out_std_dev.staging_region("out_std_dev"),
        args.scratch.data_region("scratch"),
        args.scratch.staging_region("scratch"),
    ], {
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
    let scratch = unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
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
        commit(args.out.staging, args.out.data, args.out.len);
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(
            args.out_std_dev.staging,
            args.out_std_dev.data,
            args.out_std_dev.len,
        );
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.scratch.staging, args.scratch.data, args.scratch.len);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $SmearKernelU64 {
    /// The `density` field. See the C API reference.
    pub density: $Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Input64,
    /// The `kernel` field. See the C API reference.
    pub kernel: $Input64,
    /// The `out` field. See the C API reference.
    pub out: $Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: $Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: $Output64,
}
c_export! { $rm_hepspectral_smear_kernel_u, $SmearKernelU64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.density.data, args.density.len, false, "density"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.kernel.data, args.kernel.len, false, "kernel"),
        args.out.data_region("out"),
        args.out.staging_region("out"),
        args.out_std_dev.data_region("out_std_dev"),
        args.out_std_dev.staging_region("out_std_dev"),
        args.scratch.data_region("scratch"),
        args.scratch.staging_region("scratch"),
    ], {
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
    let scratch = unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
    rust::smear_kernel_u(density, std_dev, kernel, out, out_std_dev, scratch)?;
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.out.staging, args.out.data, args.out.len);
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(
            args.out_std_dev.staging,
            args.out_std_dev.data,
            args.out_std_dev.len,
        );
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.scratch.staging, args.scratch.data, args.scratch.len);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $TransverseMomentum64 {
    /// The `f` field. See the C API reference.
    pub f: $Integrand64,
    /// The `context` field. See the C API reference.
    pub context: *mut core::ffi::c_void,
    /// The `q` field. See the C API reference.
    pub q: $f64,
    /// The `step` field. See the C API reference.
    pub step: $f64,
    /// The `terms` field. See the C API reference.
    pub terms: usize,
    /// The `result` field. See the C API reference.
    pub result: *mut $Inverted64,
}
c_export! { $rm_hepspectral_transverse_momentum, $TransverseMomentum64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
    let callback = args.f.ok_or(Fault(4, "f", "null callback"))?;
    let value = rust::transverse_momentum(
        |t| callback(t, args.context),
        args.q,
        args.step,
        args.terms,
    )?;
    // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
    unsafe {
        args.result.write($Inverted64::from(value));
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $BeamTune64 {
    /// The `turns` field. See the C API reference.
    pub turns: $Input64,
    /// The `work` field. See the C API reference.
    pub work: $Output64,
    /// The `result` field. See the C API reference.
    pub result: *mut $f64,
}
c_export! { $rm_hepspectral_beam_tune, $BeamTune64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.turns.data, args.turns.len, false, "turns"),
        args.work.data_region("work"),
        args.work.staging_region("work"),
        Region::new(args.result, 1, true, "result"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let turns = unsafe { input(args.turns.data, args.turns.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let work = unsafe { stage(args.work.data, args.work.staging, args.work.len) };
    let value = rust::beam_tune(turns, work)?;
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.work.staging, args.work.data, args.work.len);
    }
    // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
    unsafe {
        args.result.write(value);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $BeamTuneU64 {
    /// The `turns` field. See the C API reference.
    pub turns: $Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Input64,
    /// The `work` field. See the C API reference.
    pub work: $Output64,
    /// The `result` field. See the C API reference.
    pub result: *mut $Pair64,
}
c_export! { $rm_hepspectral_beam_tune_u, $BeamTuneU64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.turns.data, args.turns.len, false, "turns"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        args.work.data_region("work"),
        args.work.staging_region("work"),
        Region::new(args.result, 1, true, "result"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let turns = unsafe { input(args.turns.data, args.turns.len) };
    // SAFETY: The caller supplies initialized data in the validated range.
    let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
    // SAFETY: The caller contract and checked disjoint ranges permit staging.
    let work = unsafe { stage(args.work.data, args.work.staging, args.work.len) };
    let value = rust::beam_tune_u(turns, std_dev, work)?;
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.work.staging, args.work.data, args.work.len);
    }
    // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
    unsafe {
        args.result.write($Pair64::from(value));
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $WienerDeconvolve64 {
    /// The `data` field. See the C API reference.
    pub data: $Input64,
    /// The `response` field. See the C API reference.
    pub response: $Input64,
    /// The `noise_power` field. See the C API reference.
    pub noise_power: $Input64,
    /// The `signal_power` field. See the C API reference.
    pub signal_power: $Input64,
    /// The `out` field. See the C API reference.
    pub out: $Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: $Output64,
}
c_export! { $rm_hepspectral_wiener_deconvolve, $WienerDeconvolve64, args, detail, [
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
        args.out.data_region("out"),
        args.out.staging_region("out"),
        args.scratch.data_region("scratch"),
        args.scratch.staging_region("scratch"),
    ], {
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
    let scratch = unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
    rust::wiener_deconvolve(data, response, noise_power, signal_power, out, scratch)?;
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.out.staging, args.out.data, args.out.len);
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.scratch.staging, args.scratch.data, args.scratch.len);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $WienerDeconvolveU64 {
    /// The `data` field. See the C API reference.
    pub data: $Input64,
    /// The `response` field. See the C API reference.
    pub response: $Input64,
    /// The `noise_power` field. See the C API reference.
    pub noise_power: $Input64,
    /// The `signal_power` field. See the C API reference.
    pub signal_power: $Input64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Input64,
    /// The `out` field. See the C API reference.
    pub out: $Output64,
    /// The `out_std_dev` field. See the C API reference.
    pub out_std_dev: $Output64,
    /// The `scratch` field. See the C API reference.
    pub scratch: $Output64,
}
c_export! { $rm_hepspectral_wiener_deconvolve_u, $WienerDeconvolveU64, args, detail, [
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
        args.out.data_region("out"),
        args.out.staging_region("out"),
        args.out_std_dev.data_region("out_std_dev"),
        args.out_std_dev.staging_region("out_std_dev"),
        args.scratch.data_region("scratch"),
        args.scratch.staging_region("scratch"),
    ], {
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
    let scratch = unsafe { stage(args.scratch.data, args.scratch.staging, args.scratch.len) };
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
        commit(args.out.staging, args.out.data, args.out.len);
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(
            args.out_std_dev.staging,
            args.out_std_dev.data,
            args.out_std_dev.len,
        );
    }
    // SAFETY: The validated destination and staging ranges are disjoint and live.
    unsafe {
        commit(args.scratch.staging, args.scratch.data, args.scratch.len);
    }
    Ok(())
    }
}

impl From<($f64, $f64)> for $Pair64 {
    fn from(value: ($f64, $f64)) -> Self {
        Self {
            first: value.0,
            second: value.1,
        }
    }
}
impl From<rust::Inverted<$f64>> for $Inverted64 {
    fn from(value: rust::Inverted<$f64>) -> Self {
        Self {
            value: value.value,
            error: value.error,
        }
    }
}
impl From<(($f64, $f64), ($f64, $f64))> for $Quad64 {
    fn from(value: (($f64, $f64), ($f64, $f64))) -> Self {
        Self {
            value: value.0.into(),
            std_dev: value.1.into(),
        }
    }
}
impl $Output64 {
    fn data_region(self, name: &'static str) -> Result<Region, Fault> {
        Region::new(self.data, self.len, true, name)
    }
    fn staging_region(self, name: &'static str) -> Result<Region, Fault> {
        Region::new(self.staging, self.len, true, name)
    }
}
    };
}

precision!(
    Input64,
    f64,
    Triples64,
    Output64,
    Langaus64,
    Limits64,
    Pair64,
    Quad64,
    Inverted64,
    Phi64,
    Integrand64,
    LangausPdf64,
    rm_hepspectral_langaus_pdf,
    LangausCdf64,
    rm_hepspectral_langaus_cdf,
    LangausPdfU64,
    rm_hepspectral_langaus_pdf_u,
    LangausCdfU64,
    rm_hepspectral_langaus_cdf_u,
    LangausMode64,
    rm_hepspectral_langaus_mode,
    FoxWolfram64,
    rm_hepspectral_fox_wolfram,
    JetImageFilter64,
    rm_hepspectral_jet_image_filter,
    JetImageFilterU64,
    rm_hepspectral_jet_image_filter_u,
    FoxWolframU64,
    rm_hepspectral_fox_wolfram_u,
    DensityAt64,
    rm_hepspectral_density_at,
    DistributionAt64,
    rm_hepspectral_distribution_at,
    CompoundPoissonScratchLen64,
    rm_hepspectral_compound_poisson_scratch_len,
    CompoundPoisson64,
    rm_hepspectral_compound_poisson,
    CompoundPoissonPanjer64,
    rm_hepspectral_compound_poisson_panjer,
    CompoundPoissonU64,
    rm_hepspectral_compound_poisson_u,
    OptimalFilter64,
    rm_hepspectral_optimal_filter,
    ApplyFilter64,
    rm_hepspectral_apply_filter,
    ApplyFilterU64,
    rm_hepspectral_apply_filter_u,
    SmearScratchLen64,
    rm_hepspectral_smear_scratch_len,
    SmearKernelScratchLen64,
    rm_hepspectral_smear_kernel_scratch_len,
    Smear64,
    rm_hepspectral_smear,
    SmearKernel64,
    rm_hepspectral_smear_kernel,
    SmearU64,
    rm_hepspectral_smear_u,
    SmearKernelU64,
    rm_hepspectral_smear_kernel_u,
    TransverseMomentum64,
    rm_hepspectral_transverse_momentum,
    BeamTune64,
    rm_hepspectral_beam_tune,
    BeamTuneU64,
    rm_hepspectral_beam_tune_u,
    WienerDeconvolve64,
    rm_hepspectral_wiener_deconvolve,
    WienerDeconvolveU64,
    rm_hepspectral_wiener_deconvolve_u
);
precision!(
    Input32,
    f32,
    Triples32,
    Output32,
    Langaus32,
    Limits32,
    Pair32,
    Quad32,
    Inverted32,
    Phi32,
    Integrand32,
    LangausPdf32,
    rm_hepspectral_langaus_pdf_f32,
    LangausCdf32,
    rm_hepspectral_langaus_cdf_f32,
    LangausPdfU32,
    rm_hepspectral_langaus_pdf_u_f32,
    LangausCdfU32,
    rm_hepspectral_langaus_cdf_u_f32,
    LangausMode32,
    rm_hepspectral_langaus_mode_f32,
    FoxWolfram32,
    rm_hepspectral_fox_wolfram_f32,
    JetImageFilter32,
    rm_hepspectral_jet_image_filter_f32,
    JetImageFilterU32,
    rm_hepspectral_jet_image_filter_u_f32,
    FoxWolframU32,
    rm_hepspectral_fox_wolfram_u_f32,
    DensityAt32,
    rm_hepspectral_density_at_f32,
    DistributionAt32,
    rm_hepspectral_distribution_at_f32,
    CompoundPoissonScratchLen32,
    rm_hepspectral_compound_poisson_scratch_len_f32,
    CompoundPoisson32,
    rm_hepspectral_compound_poisson_f32,
    CompoundPoissonPanjer32,
    rm_hepspectral_compound_poisson_panjer_f32,
    CompoundPoissonU32,
    rm_hepspectral_compound_poisson_u_f32,
    OptimalFilter32,
    rm_hepspectral_optimal_filter_f32,
    ApplyFilter32,
    rm_hepspectral_apply_filter_f32,
    ApplyFilterU32,
    rm_hepspectral_apply_filter_u_f32,
    SmearScratchLen32,
    rm_hepspectral_smear_scratch_len_f32,
    SmearKernelScratchLen32,
    rm_hepspectral_smear_kernel_scratch_len_f32,
    Smear32,
    rm_hepspectral_smear_f32,
    SmearKernel32,
    rm_hepspectral_smear_kernel_f32,
    SmearU32,
    rm_hepspectral_smear_u_f32,
    SmearKernelU32,
    rm_hepspectral_smear_kernel_u_f32,
    TransverseMomentum32,
    rm_hepspectral_transverse_momentum_f32,
    BeamTune32,
    rm_hepspectral_beam_tune_f32,
    BeamTuneU32,
    rm_hepspectral_beam_tune_u_f32,
    WienerDeconvolve32,
    rm_hepspectral_wiener_deconvolve_f32,
    WienerDeconvolveU32,
    rm_hepspectral_wiener_deconvolve_u_f32
);

// Event shape exports: results go to fixed-size caller arrays.
macro_rules! shapes {
    ($f64:ident, $Triples64:ident, $ThrustArgs64:ident, $rm_hepspectral_thrust:ident, $ThrustUArgs64:ident, $rm_hepspectral_thrust_u:ident, $SphericityArgs64:ident, $rm_hepspectral_sphericity:ident, $SphericityUArgs64:ident, $rm_hepspectral_sphericity_u:ident, $LinearTensorArgs64:ident, $rm_hepspectral_linear_tensor:ident, $LinearTensorUArgs64:ident, $rm_hepspectral_linear_tensor_u:ident, $IsoLen64:ident, $rm_hepspectral_event_isotropy_work_len:ident, $Iso64:ident, $rm_hepspectral_event_isotropy:ident) => {
/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $ThrustArgs64 {
    /// The `momenta` field. See the C API reference.
    pub momenta: $Triples64,
    /// The `out` field: 12 values. See the C API reference.
    pub out: *mut $f64,
}
c_export! { $rm_hepspectral_thrust, $ThrustArgs64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.out, 12, true, "out"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
    let result = rust::thrust(momenta)?;
    let shape = result;
    let values = [shape.thrust, shape.axis[0], shape.axis[1], shape.axis[2], shape.major, shape.major_axis[0], shape.major_axis[1], shape.major_axis[2], shape.minor, shape.minor_axis[0], shape.minor_axis[1], shape.minor_axis[2]];
    // SAFETY: The checked output ranges are live, aligned, writable, and disjoint.
    unsafe {
        for (i, v) in values.iter().enumerate() {
            args.out.add(i).write(*v);
        }
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $ThrustUArgs64 {
    /// The `momenta` field. See the C API reference.
    pub momenta: $Triples64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Triples64,
    /// The `out` field: 12 values. See the C API reference.
    pub out: *mut $f64,
    /// The `out_std_dev` field: 1 values. See the C API reference.
    pub out_std_dev: *mut $f64,
}
c_export! { $rm_hepspectral_thrust_u, $ThrustUArgs64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.out, 12, true, "out"),
        Region::new(args.out_std_dev, 1, true, "out_std_dev"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
    // SAFETY: The caller supplies initialized data in the validated range.
    let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
    let result = rust::thrust_u(momenta, std_dev)?;
    let shape = result.0;
    let values = [shape.thrust, shape.axis[0], shape.axis[1], shape.axis[2], shape.major, shape.major_axis[0], shape.major_axis[1], shape.major_axis[2], shape.minor, shape.minor_axis[0], shape.minor_axis[1], shape.minor_axis[2]];
    // SAFETY: The checked output ranges are live, aligned, writable, and disjoint.
    unsafe {
        for (i, v) in values.iter().enumerate() {
            args.out.add(i).write(*v);
        }
        args.out_std_dev.write(result.1);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $SphericityArgs64 {
    /// The `momenta` field. See the C API reference.
    pub momenta: $Triples64,
    /// The `out` field: 5 values. See the C API reference.
    pub out: *mut $f64,
}
c_export! { $rm_hepspectral_sphericity, $SphericityArgs64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.out, 5, true, "out"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
    let result = rust::sphericity(momenta)?;
    let shape = result;
    let values = [shape.sphericity, shape.aplanarity, shape.eigenvalues[0], shape.eigenvalues[1], shape.eigenvalues[2]];
    // SAFETY: The checked output ranges are live, aligned, writable, and disjoint.
    unsafe {
        for (i, v) in values.iter().enumerate() {
            args.out.add(i).write(*v);
        }
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $SphericityUArgs64 {
    /// The `momenta` field. See the C API reference.
    pub momenta: $Triples64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Triples64,
    /// The `out` field: 5 values. See the C API reference.
    pub out: *mut $f64,
    /// The `out_std_dev` field: 2 values. See the C API reference.
    pub out_std_dev: *mut $f64,
}
c_export! { $rm_hepspectral_sphericity_u, $SphericityUArgs64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.out, 5, true, "out"),
        Region::new(args.out_std_dev, 2, true, "out_std_dev"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
    // SAFETY: The caller supplies initialized data in the validated range.
    let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
    let result = rust::sphericity_u(momenta, std_dev)?;
    let shape = result.0;
    let values = [shape.sphericity, shape.aplanarity, shape.eigenvalues[0], shape.eigenvalues[1], shape.eigenvalues[2]];
    // SAFETY: The checked output ranges are live, aligned, writable, and disjoint.
    unsafe {
        for (i, v) in values.iter().enumerate() {
            args.out.add(i).write(*v);
        }
        args.out_std_dev.write(result.1[0]);
        args.out_std_dev.add(1).write(result.1[1]);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $LinearTensorArgs64 {
    /// The `momenta` field. See the C API reference.
    pub momenta: $Triples64,
    /// The `out` field: 5 values. See the C API reference.
    pub out: *mut $f64,
}
c_export! { $rm_hepspectral_linear_tensor, $LinearTensorArgs64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.out, 5, true, "out"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
    let result = rust::linear_tensor(momenta)?;
    let shape = result;
    let values = [shape.c, shape.d, shape.eigenvalues[0], shape.eigenvalues[1], shape.eigenvalues[2]];
    // SAFETY: The checked output ranges are live, aligned, writable, and disjoint.
    unsafe {
        for (i, v) in values.iter().enumerate() {
            args.out.add(i).write(*v);
        }
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $LinearTensorUArgs64 {
    /// The `momenta` field. See the C API reference.
    pub momenta: $Triples64,
    /// The `std_dev` field. See the C API reference.
    pub std_dev: $Triples64,
    /// The `out` field: 5 values. See the C API reference.
    pub out: *mut $f64,
    /// The `out_std_dev` field: 2 values. See the C API reference.
    pub out_std_dev: *mut $f64,
}
c_export! { $rm_hepspectral_linear_tensor_u, $LinearTensorUArgs64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.std_dev.data, args.std_dev.len, false, "std_dev"),
        Region::new(args.out, 5, true, "out"),
        Region::new(args.out_std_dev, 2, true, "out_std_dev"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
    // SAFETY: The caller supplies initialized data in the validated range.
    let std_dev = unsafe { input(args.std_dev.data, args.std_dev.len) };
    let result = rust::linear_tensor_u(momenta, std_dev)?;
    let shape = result.0;
    let values = [shape.c, shape.d, shape.eigenvalues[0], shape.eigenvalues[1], shape.eigenvalues[2]];
    // SAFETY: The checked output ranges are live, aligned, writable, and disjoint.
    unsafe {
        for (i, v) in values.iter().enumerate() {
            args.out.add(i).write(*v);
        }
        args.out_std_dev.write(result.1[0]);
        args.out_std_dev.add(1).write(result.1[1]);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $IsoLen64 {
    /// The `particles` field. See the C API reference.
    pub particles: usize,
    /// The `result` field. See the C API reference.
    pub result: *mut usize,
}
c_export! { $rm_hepspectral_event_isotropy_work_len, $IsoLen64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.result, 1, true, "result"),
    ], {
    let value = rust::event_isotropy_work_len(args.particles);
    // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
    unsafe {
        args.result.write(value);
    }
    Ok(())
    }
}

/// C arguments or values. See the C API reference.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct $Iso64 {
    /// The `momenta` field. See the C API reference.
    pub momenta: $Triples64,
    /// The `ring_points` field. See the C API reference.
    pub ring_points: usize,
    /// The `work` field: scratch, may change on error. See the C API reference.
    pub work: *mut $f64,
    /// The `work_len` field. See the C API reference.
    pub work_len: usize,
    /// The `out` field: one value. See the C API reference.
    pub out: *mut $f64,
}
c_export! { $rm_hepspectral_event_isotropy, $Iso64, args, detail, [
        Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
        Region::new(args.momenta.data, args.momenta.len, false, "momenta"),
        Region::new(args.work, args.work_len, true, "work"),
        Region::new(args.out, 1, true, "out"),
    ], {
    // SAFETY: The caller supplies initialized data in the validated range.
    let momenta = unsafe { input(args.momenta.data, args.momenta.len) };
    let work_ptr = if args.work_len == 0 {
        core::ptr::NonNull::<$f64>::dangling().as_ptr()
    } else {
        args.work
    };
    // SAFETY: The checked work range is live, aligned, initialized, writable, and disjoint.
    let work = unsafe { core::slice::from_raw_parts_mut(work_ptr, args.work_len) };
    let value = rust::event_isotropy(momenta, args.ring_points, rust::RingMetric::Arc, work)?;
    // SAFETY: The checked scalar output is live, aligned, writable, and disjoint.
    unsafe {
        args.out.write(value);
    }
    Ok(())
    }
}
    };
}

shapes!(
    f64,
    Triples64,
    ThrustArgs64,
    rm_hepspectral_thrust,
    ThrustUArgs64,
    rm_hepspectral_thrust_u,
    SphericityArgs64,
    rm_hepspectral_sphericity,
    SphericityUArgs64,
    rm_hepspectral_sphericity_u,
    LinearTensorArgs64,
    rm_hepspectral_linear_tensor,
    LinearTensorUArgs64,
    rm_hepspectral_linear_tensor_u,
    IsoLen64,
    rm_hepspectral_event_isotropy_work_len,
    Iso64,
    rm_hepspectral_event_isotropy
);
shapes!(
    f32,
    Triples32,
    ThrustArgs32,
    rm_hepspectral_thrust_f32,
    ThrustUArgs32,
    rm_hepspectral_thrust_u_f32,
    SphericityArgs32,
    rm_hepspectral_sphericity_f32,
    SphericityUArgs32,
    rm_hepspectral_sphericity_u_f32,
    LinearTensorArgs32,
    rm_hepspectral_linear_tensor_f32,
    LinearTensorUArgs32,
    rm_hepspectral_linear_tensor_u_f32,
    IsoLen32,
    rm_hepspectral_event_isotropy_work_len_f32,
    Iso32,
    rm_hepspectral_event_isotropy_f32
);

/// C arguments for a batch call: one input range, shared parameters, and a result range of the same length.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LangausBatch64 {
    /// The `x` values. See the C API reference.
    pub x: Input64,
    /// The `parameters` field. See the C API reference.
    pub parameters: Langaus64,
    /// The `result` range: `x.len` values. An invalid element gets NaN.
    pub result: *mut f64,
}

// One body serves both batch calls. A bad element is NaN in the result and gives the error kind.
macro_rules! batch_export {
    ($name:ident, $rust:ident) => {
        c_export! { $name, LangausBatch64, args, detail, [
                Region::new(detail, usize::from(!detail.is_null()), true, "detail"),
                Region::new(args.x.data, args.x.len, false, "x"),
                Region::new(args.result, args.x.len, true, "result"),
            ], {
            // SAFETY: The checked input range is live, aligned, and initialized.
            let x = unsafe { input(args.x.data, args.x.len) };
            let out = if x.is_empty() {
                &mut []
            } else {
                // SAFETY: The checked result range is live, aligned, writable, and disjoint.
                unsafe { core::slice::from_raw_parts_mut(args.result, x.len()) }
            };
            rust::$rust(
                x,
                rust::Langaus {
                    location: args.parameters.location,
                    width: args.parameters.width,
                    sigma: args.parameters.sigma,
                },
                out,
            )
            .map_err(|e| Fault::from(e.error))
            }, "assert_eq!"
        }
    };
}

batch_export!(rm_hepspectral_langaus_pdf_batch, langaus_pdf_batch);
batch_export!(rm_hepspectral_langaus_cdf_batch, langaus_cdf_batch);
