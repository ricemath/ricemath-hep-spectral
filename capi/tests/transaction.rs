//! Errors preserve data even when Rust has changed its work buffers.
use ricemath_hep_spectral_capi::*;
#[test]
fn image_overflow_preserves_outputs_64() {
    let image = [f64::MAX];
    let kernel = [2.0_f64];
    let mut out = [17.0_f64];
    let mut scratch = [19.0_f64];
    let mut stage_out = [0.0_f64];
    let mut stage_scratch = [0.0_f64];
    let args = JetImageFilter64 {
        image: Input64 {
            data: image.as_ptr(),
            len: 1,
        },
        shape: [1, 1],
        kernel: Input64 {
            data: kernel.as_ptr(),
            len: 1,
        },
        kernel_shape: [1, 1],
        out: Output64 {
            data: out.as_mut_ptr(),
            staging: stage_out.as_mut_ptr(),
            len: 1,
        },
        scratch: Output64 {
            data: scratch.as_mut_ptr(),
            staging: stage_scratch.as_mut_ptr(),
            len: 1,
        },
    };
    assert_eq!(
        // SAFETY: All ranges are live, initialized, aligned, and disjoint.
        unsafe { rm_hepspectral_jet_image_filter(args, core::ptr::null_mut()) },
        3
    );
    assert_eq!(out[0].to_bits(), 17.0_f64.to_bits());
    assert_eq!(scratch[0].to_bits(), 19.0_f64.to_bits());
}
#[test]
fn covariance_failure_preserves_all_outputs_64() {
    let pulse = [1.0_f64, 0.0];
    let slope = [0.0_f64, 1.0];
    let covariance = [0.0_f64; 4];
    let mut a = [17.0_f64; 2];
    let mut b = [18.0_f64; 2];
    let mut work = [19.0_f64; 8];
    let mut sa = [0.0_f64; 2];
    let mut sb = [0.0_f64; 2];
    let mut sw = [0.0_f64; 8];
    let mut result = Pair64 {
        first: 97.0,
        second: 98.0,
    };
    let args = OptimalFilter64 {
        pulse: Input64 {
            data: pulse.as_ptr(),
            len: 2,
        },
        slope: Input64 {
            data: slope.as_ptr(),
            len: 2,
        },
        covariance: Input64 {
            data: covariance.as_ptr(),
            len: 4,
        },
        amplitude_weights: Output64 {
            data: a.as_mut_ptr(),
            staging: sa.as_mut_ptr(),
            len: 2,
        },
        time_weights: Output64 {
            data: b.as_mut_ptr(),
            staging: sb.as_mut_ptr(),
            len: 2,
        },
        work: Output64 {
            data: work.as_mut_ptr(),
            staging: sw.as_mut_ptr(),
            len: 8,
        },
        result: &raw mut result,
    };
    assert_eq!(
        // SAFETY: All ranges are live, initialized, aligned, and disjoint.
        unsafe { rm_hepspectral_optimal_filter(args, core::ptr::null_mut()) },
        1
    );
    assert!(a.iter().all(|v| v.to_bits() == 17.0_f64.to_bits()));
    assert!(b.iter().all(|v| v.to_bits() == 18.0_f64.to_bits()));
    assert!(work.iter().all(|v| v.to_bits() == 19.0_f64.to_bits()));
    assert_eq!(result.first.to_bits(), 97.0_f64.to_bits());
    assert_eq!(result.second.to_bits(), 98.0_f64.to_bits());
}
#[test]
fn rejected_scalar_preserves_result_64() {
    let mut result = Pair64 {
        first: 97.0,
        second: 98.0,
    };
    let args = LangausPdfU64 {
        x: 0.0,
        parameters: Langaus64 {
            location: 0.0,
            width: 1.0,
            sigma: 0.0,
        },
        std_dev: Langaus64 {
            location: -1.0,
            width: 0.0,
            sigma: 0.0,
        },
        result: &raw mut result,
    };
    assert_eq!(
        // SAFETY: The result is live, initialized, aligned, and exclusive.
        unsafe { rm_hepspectral_langaus_pdf_u(args, core::ptr::null_mut()) },
        1
    );
    assert_eq!(result.first.to_bits(), 97.0_f64.to_bits());
    assert_eq!(result.second.to_bits(), 98.0_f64.to_bits());
}
#[test]
fn overlapping_output_is_rejected_64() {
    let momenta = [[1.0_f64, 0.0, 0.0]];
    let mut out = [17.0_f64];
    let args = FoxWolfram64 {
        momenta: Triples64 {
            data: momenta.as_ptr(),
            len: 1,
        },
        out: Output64 {
            data: out.as_mut_ptr(),
            staging: out.as_mut_ptr(),
            len: 1,
        },
    };
    assert_eq!(
        // SAFETY: The pointer ranges are live; the boundary must reject their overlap before borrowing them.
        unsafe { rm_hepspectral_fox_wolfram(args, core::ptr::null_mut()) },
        1
    );
    assert_eq!(out[0].to_bits(), 17.0_f64.to_bits());
}
#[test]
fn image_overflow_preserves_outputs_32() {
    let image = [f32::MAX];
    let kernel = [2.0_f32];
    let mut out = [17.0_f32];
    let mut scratch = [19.0_f32];
    let mut stage_out = [0.0_f32];
    let mut stage_scratch = [0.0_f32];
    let args = JetImageFilter32 {
        image: Input32 {
            data: image.as_ptr(),
            len: 1,
        },
        shape: [1, 1],
        kernel: Input32 {
            data: kernel.as_ptr(),
            len: 1,
        },
        kernel_shape: [1, 1],
        out: Output32 {
            data: out.as_mut_ptr(),
            staging: stage_out.as_mut_ptr(),
            len: 1,
        },
        scratch: Output32 {
            data: scratch.as_mut_ptr(),
            staging: stage_scratch.as_mut_ptr(),
            len: 1,
        },
    };
    assert_eq!(
        // SAFETY: All ranges are live, initialized, aligned, and disjoint.
        unsafe { rm_hepspectral_jet_image_filter_f32(args, core::ptr::null_mut()) },
        3
    );
    assert_eq!(out[0].to_bits(), 17.0_f32.to_bits());
    assert_eq!(scratch[0].to_bits(), 19.0_f32.to_bits());
}
#[test]
fn covariance_failure_preserves_all_outputs_32() {
    let pulse = [1.0_f32, 0.0];
    let slope = [0.0_f32, 1.0];
    let covariance = [0.0_f32; 4];
    let mut a = [17.0_f32; 2];
    let mut b = [18.0_f32; 2];
    let mut work = [19.0_f32; 8];
    let mut sa = [0.0_f32; 2];
    let mut sb = [0.0_f32; 2];
    let mut sw = [0.0_f32; 8];
    let mut result = Pair32 {
        first: 97.0,
        second: 98.0,
    };
    let args = OptimalFilter32 {
        pulse: Input32 {
            data: pulse.as_ptr(),
            len: 2,
        },
        slope: Input32 {
            data: slope.as_ptr(),
            len: 2,
        },
        covariance: Input32 {
            data: covariance.as_ptr(),
            len: 4,
        },
        amplitude_weights: Output32 {
            data: a.as_mut_ptr(),
            staging: sa.as_mut_ptr(),
            len: 2,
        },
        time_weights: Output32 {
            data: b.as_mut_ptr(),
            staging: sb.as_mut_ptr(),
            len: 2,
        },
        work: Output32 {
            data: work.as_mut_ptr(),
            staging: sw.as_mut_ptr(),
            len: 8,
        },
        result: &raw mut result,
    };
    assert_eq!(
        // SAFETY: All ranges are live, initialized, aligned, and disjoint.
        unsafe { rm_hepspectral_optimal_filter_f32(args, core::ptr::null_mut()) },
        1
    );
    assert!(a.iter().all(|v| v.to_bits() == 17.0_f32.to_bits()));
    assert!(b.iter().all(|v| v.to_bits() == 18.0_f32.to_bits()));
    assert!(work.iter().all(|v| v.to_bits() == 19.0_f32.to_bits()));
    assert_eq!(result.first.to_bits(), 97.0_f32.to_bits());
    assert_eq!(result.second.to_bits(), 98.0_f32.to_bits());
}
#[test]
fn rejected_scalar_preserves_result_32() {
    let mut result = Pair32 {
        first: 97.0,
        second: 98.0,
    };
    let args = LangausPdfU32 {
        x: 0.0,
        parameters: Langaus32 {
            location: 0.0,
            width: 1.0,
            sigma: 0.0,
        },
        std_dev: Langaus32 {
            location: -1.0,
            width: 0.0,
            sigma: 0.0,
        },
        result: &raw mut result,
    };
    assert_eq!(
        // SAFETY: The result is live, initialized, aligned, and exclusive.
        unsafe { rm_hepspectral_langaus_pdf_u_f32(args, core::ptr::null_mut()) },
        1
    );
    assert_eq!(result.first.to_bits(), 97.0_f32.to_bits());
    assert_eq!(result.second.to_bits(), 98.0_f32.to_bits());
}
#[test]
fn overlapping_output_is_rejected_32() {
    let momenta = [[1.0_f32, 0.0, 0.0]];
    let mut out = [17.0_f32];
    let args = FoxWolfram32 {
        momenta: Triples32 {
            data: momenta.as_ptr(),
            len: 1,
        },
        out: Output32 {
            data: out.as_mut_ptr(),
            staging: out.as_mut_ptr(),
            len: 1,
        },
    };
    assert_eq!(
        // SAFETY: The pointer ranges are live; the boundary must reject their overlap before borrowing them.
        unsafe { rm_hepspectral_fox_wolfram_f32(args, core::ptr::null_mut()) },
        1
    );
    assert_eq!(out[0].to_bits(), 17.0_f32.to_bits());
}

#[test]
fn empty_null_outputs_match_rust() {
    let momenta = [[1.0_f64, 0.0, 0.0]];
    let expected = ricemath_hep_spectral::fox_wolfram(&momenta, &mut []);
    let args = FoxWolfram64 {
        momenta: Triples64 {
            data: momenta.as_ptr(),
            len: 1,
        },
        out: Output64 {
            data: core::ptr::null_mut(),
            staging: core::ptr::null_mut(),
            len: 0,
        },
    };
    // SAFETY: Empty output ranges can be null. The nonempty input is live and initialized.
    let status = unsafe { rm_hepspectral_fox_wolfram(args, core::ptr::null_mut()) };
    assert_eq!(status == 0, expected.is_ok());
}

#[test]
fn huge_lengths_and_unaligned_inputs_are_rejected() {
    let momenta = [[1.0_f64, 0.0, 0.0]];
    let mut out = [17.0_f64];
    let mut staging = [0.0_f64];
    let mut args = FoxWolfram64 {
        momenta: Triples64 {
            data: momenta.as_ptr(),
            len: usize::MAX,
        },
        out: Output64 {
            data: out.as_mut_ptr(),
            staging: staging.as_mut_ptr(),
            len: 1,
        },
    };
    // SAFETY: The boundary must reject the excessive range before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram(args, core::ptr::null_mut()) };
    assert_eq!(status, 2);
    let aligned = [0_u64; 4];
    args.momenta.data = aligned.as_ptr().cast::<u8>().wrapping_add(1).cast();
    args.momenta.len = 1;
    // SAFETY: The boundary must reject this unaligned range before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram(args, core::ptr::null_mut()) };
    assert_eq!(status, 1);
    assert_eq!(out[0].to_bits(), 17.0_f64.to_bits());
}
