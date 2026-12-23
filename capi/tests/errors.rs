//! Pointer and transactional error contracts.
use ricemath_hep_spectral_capi::*;
#[test]
fn langaus_pdf_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: LangausPdf64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_langaus_pdf(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn langaus_cdf_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: LangausCdf64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_langaus_cdf(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn langaus_pdf_u_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: LangausPdfU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_langaus_pdf_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn langaus_cdf_u_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: LangausCdfU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_langaus_cdf_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn langaus_mode_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: LangausMode64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_langaus_mode(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn fox_wolfram_momenta_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolfram64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.momenta.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"momenta");
}
#[test]
fn fox_wolfram_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolfram64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn fox_wolfram_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolfram64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn jet_image_filter_image_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.image.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"image");
}
#[test]
fn jet_image_filter_kernel_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.kernel.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"kernel");
}
#[test]
fn jet_image_filter_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn jet_image_filter_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn jet_image_filter_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn jet_image_filter_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f64;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn jet_image_filter_u_image_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.image.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"image");
}
#[test]
fn jet_image_filter_u_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn jet_image_filter_u_kernel_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.kernel.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"kernel");
}
#[test]
fn jet_image_filter_u_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn jet_image_filter_u_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn jet_image_filter_u_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn jet_image_filter_u_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f64;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn jet_image_filter_u_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn jet_image_filter_u_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f64;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn fox_wolfram_u_momenta_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.momenta.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"momenta");
}
#[test]
fn fox_wolfram_u_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn fox_wolfram_u_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn fox_wolfram_u_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn fox_wolfram_u_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn fox_wolfram_u_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f64;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn density_at_phi_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DensityAt64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    // SAFETY: This result type admits zero initialization.
    let mut result: Inverted64 = unsafe { core::mem::zeroed() };
    args.result = &raw mut result;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_density_at(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"phi");
}
#[test]
fn density_at_context_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DensityAt64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_density_at(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"context");
}
#[test]
fn density_at_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DensityAt64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_density_at(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn distribution_at_phi_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DistributionAt64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    // SAFETY: This result type admits zero initialization.
    let mut result: Inverted64 = unsafe { core::mem::zeroed() };
    args.result = &raw mut result;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_distribution_at(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"phi");
}
#[test]
fn distribution_at_context_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DistributionAt64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_distribution_at(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"context");
}
#[test]
fn distribution_at_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DistributionAt64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_distribution_at(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn compound_poisson_scratch_len_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonScratchLen64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_scratch_len(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn compound_poisson_single_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoisson64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.single.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"single");
}
#[test]
fn compound_poisson_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoisson64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn compound_poisson_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoisson64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn compound_poisson_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoisson64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn compound_poisson_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoisson64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f64;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn compound_poisson_panjer_single_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonPanjer64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.single.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_panjer(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"single");
}
#[test]
fn compound_poisson_panjer_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonPanjer64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_panjer(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn compound_poisson_panjer_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonPanjer64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_panjer(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn compound_poisson_u_single_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.single.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"single");
}
#[test]
fn compound_poisson_u_std_single_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_single.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_single");
}
#[test]
fn compound_poisson_u_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn compound_poisson_u_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn compound_poisson_u_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn compound_poisson_u_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f64;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn compound_poisson_u_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn compound_poisson_u_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f64;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn optimal_filter_pulse_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.pulse.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"pulse");
}
#[test]
fn optimal_filter_slope_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.slope.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"slope");
}
#[test]
fn optimal_filter_covariance_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.covariance.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"covariance");
}
#[test]
fn optimal_filter_amplitude_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.amplitude_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"amplitude_weights");
}
#[test]
fn optimal_filter_amplitude_weights_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.amplitude_weights.len = 1;
    let mut value = 17.0_f64;
    args.amplitude_weights.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"amplitude_weights");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn optimal_filter_time_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.time_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"time_weights");
}
#[test]
fn optimal_filter_time_weights_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.time_weights.len = 1;
    let mut value = 17.0_f64;
    args.time_weights.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"time_weights");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn optimal_filter_work_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
}
#[test]
fn optimal_filter_work_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    let mut value = 17.0_f64;
    args.work.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn optimal_filter_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn apply_filter_samples_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.samples.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"samples");
}
#[test]
fn apply_filter_amplitude_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.amplitude_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"amplitude_weights");
}
#[test]
fn apply_filter_time_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.time_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"time_weights");
}
#[test]
fn apply_filter_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilter64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn apply_filter_u_samples_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.samples.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"samples");
}
#[test]
fn apply_filter_u_amplitude_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.amplitude_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"amplitude_weights");
}
#[test]
fn apply_filter_u_time_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.time_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"time_weights");
}
#[test]
fn apply_filter_u_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn apply_filter_u_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilterU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn smear_scratch_len_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearScratchLen64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_scratch_len(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn smear_kernel_scratch_len_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelScratchLen64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_scratch_len(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn smear_density_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: Smear64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.density.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"density");
}
#[test]
fn smear_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: Smear64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn smear_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: Smear64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn smear_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: Smear64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn smear_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: Smear64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f64;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn smear_kernel_density_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.density.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"density");
}
#[test]
fn smear_kernel_kernel_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.kernel.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"kernel");
}
#[test]
fn smear_kernel_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn smear_kernel_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn smear_kernel_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn smear_kernel_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f64;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn smear_u_density_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.density.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"density");
}
#[test]
fn smear_u_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn smear_u_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn smear_u_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn smear_u_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn smear_u_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f64;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn smear_u_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn smear_u_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f64;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn smear_kernel_u_density_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.density.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"density");
}
#[test]
fn smear_kernel_u_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn smear_kernel_u_kernel_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.kernel.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"kernel");
}
#[test]
fn smear_kernel_u_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn smear_kernel_u_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn smear_kernel_u_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn smear_kernel_u_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f64;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn smear_kernel_u_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn smear_kernel_u_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f64;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn transverse_momentum_f_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: TransverseMomentum64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    // SAFETY: This result type admits zero initialization.
    let mut result: Inverted64 = unsafe { core::mem::zeroed() };
    args.result = &raw mut result;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_transverse_momentum(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"f");
}
#[test]
fn transverse_momentum_context_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: TransverseMomentum64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_transverse_momentum(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"context");
}
#[test]
fn transverse_momentum_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: TransverseMomentum64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_transverse_momentum(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn beam_tune_turns_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTune64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.turns.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"turns");
}
#[test]
fn beam_tune_work_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTune64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
}
#[test]
fn beam_tune_work_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTune64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    let mut value = 17.0_f64;
    args.work.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn beam_tune_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTune64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn beam_tune_u_turns_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTuneU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.turns.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"turns");
}
#[test]
fn beam_tune_u_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTuneU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn beam_tune_u_work_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTuneU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
}
#[test]
fn beam_tune_u_work_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTuneU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    let mut value = 17.0_f64;
    args.work.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn beam_tune_u_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTuneU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn wiener_deconvolve_data_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.data.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"data");
}
#[test]
fn wiener_deconvolve_response_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.response.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"response");
}
#[test]
fn wiener_deconvolve_noise_power_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.noise_power.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"noise_power");
}
#[test]
fn wiener_deconvolve_signal_power_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.signal_power.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"signal_power");
}
#[test]
fn wiener_deconvolve_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn wiener_deconvolve_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn wiener_deconvolve_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn wiener_deconvolve_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f64;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn wiener_deconvolve_u_data_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.data.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"data");
}
#[test]
fn wiener_deconvolve_u_response_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.response.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"response");
}
#[test]
fn wiener_deconvolve_u_noise_power_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.noise_power.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"noise_power");
}
#[test]
fn wiener_deconvolve_u_signal_power_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.signal_power.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"signal_power");
}
#[test]
fn wiener_deconvolve_u_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn wiener_deconvolve_u_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn wiener_deconvolve_u_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f64;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn wiener_deconvolve_u_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn wiener_deconvolve_u_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f64;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn wiener_deconvolve_u_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn wiener_deconvolve_u_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU64 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f64;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f64.to_bits());
}
#[test]
fn langaus_pdf_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: LangausPdf32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_langaus_pdf_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn langaus_cdf_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: LangausCdf32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_langaus_cdf_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn langaus_pdf_u_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: LangausPdfU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_langaus_pdf_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn langaus_cdf_u_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: LangausCdfU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_langaus_cdf_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn langaus_mode_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: LangausMode32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_langaus_mode_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn fox_wolfram_f32_momenta_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolfram32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.momenta.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"momenta");
}
#[test]
fn fox_wolfram_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolfram32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn fox_wolfram_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolfram32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn jet_image_filter_f32_image_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.image.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"image");
}
#[test]
fn jet_image_filter_f32_kernel_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.kernel.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"kernel");
}
#[test]
fn jet_image_filter_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn jet_image_filter_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn jet_image_filter_f32_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn jet_image_filter_f32_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f32;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn jet_image_filter_u_f32_image_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.image.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"image");
}
#[test]
fn jet_image_filter_u_f32_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn jet_image_filter_u_f32_kernel_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.kernel.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"kernel");
}
#[test]
fn jet_image_filter_u_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn jet_image_filter_u_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn jet_image_filter_u_f32_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn jet_image_filter_u_f32_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f32;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn jet_image_filter_u_f32_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn jet_image_filter_u_f32_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: JetImageFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f32;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_jet_image_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn fox_wolfram_u_f32_momenta_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.momenta.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"momenta");
}
#[test]
fn fox_wolfram_u_f32_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn fox_wolfram_u_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn fox_wolfram_u_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn fox_wolfram_u_f32_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn fox_wolfram_u_f32_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: FoxWolframU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f32;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_fox_wolfram_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn density_at_f32_phi_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DensityAt32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    // SAFETY: This result type admits zero initialization.
    let mut result: Inverted32 = unsafe { core::mem::zeroed() };
    args.result = &raw mut result;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_density_at_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"phi");
}
#[test]
fn density_at_f32_context_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DensityAt32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_density_at_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"context");
}
#[test]
fn density_at_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DensityAt32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_density_at_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn distribution_at_f32_phi_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DistributionAt32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    // SAFETY: This result type admits zero initialization.
    let mut result: Inverted32 = unsafe { core::mem::zeroed() };
    args.result = &raw mut result;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_distribution_at_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"phi");
}
#[test]
fn distribution_at_f32_context_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DistributionAt32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_distribution_at_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"context");
}
#[test]
fn distribution_at_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: DistributionAt32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_distribution_at_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn compound_poisson_scratch_len_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonScratchLen32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_scratch_len_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn compound_poisson_f32_single_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoisson32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.single.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"single");
}
#[test]
fn compound_poisson_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoisson32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn compound_poisson_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoisson32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn compound_poisson_f32_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoisson32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn compound_poisson_f32_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoisson32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f32;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn compound_poisson_panjer_f32_single_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonPanjer32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.single.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_panjer_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"single");
}
#[test]
fn compound_poisson_panjer_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonPanjer32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_panjer_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn compound_poisson_panjer_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonPanjer32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_panjer_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn compound_poisson_u_f32_single_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.single.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"single");
}
#[test]
fn compound_poisson_u_f32_std_single_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_single.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_single");
}
#[test]
fn compound_poisson_u_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn compound_poisson_u_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn compound_poisson_u_f32_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn compound_poisson_u_f32_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f32;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn compound_poisson_u_f32_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn compound_poisson_u_f32_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: CompoundPoissonU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f32;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_compound_poisson_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn optimal_filter_f32_pulse_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.pulse.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"pulse");
}
#[test]
fn optimal_filter_f32_slope_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.slope.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"slope");
}
#[test]
fn optimal_filter_f32_covariance_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.covariance.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"covariance");
}
#[test]
fn optimal_filter_f32_amplitude_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.amplitude_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"amplitude_weights");
}
#[test]
fn optimal_filter_f32_amplitude_weights_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.amplitude_weights.len = 1;
    let mut value = 17.0_f32;
    args.amplitude_weights.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"amplitude_weights");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn optimal_filter_f32_time_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.time_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"time_weights");
}
#[test]
fn optimal_filter_f32_time_weights_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.time_weights.len = 1;
    let mut value = 17.0_f32;
    args.time_weights.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"time_weights");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn optimal_filter_f32_work_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
}
#[test]
fn optimal_filter_f32_work_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    let mut value = 17.0_f32;
    args.work.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn optimal_filter_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: OptimalFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_optimal_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn apply_filter_f32_samples_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.samples.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"samples");
}
#[test]
fn apply_filter_f32_amplitude_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.amplitude_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"amplitude_weights");
}
#[test]
fn apply_filter_f32_time_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.time_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"time_weights");
}
#[test]
fn apply_filter_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilter32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn apply_filter_u_f32_samples_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.samples.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"samples");
}
#[test]
fn apply_filter_u_f32_amplitude_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.amplitude_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"amplitude_weights");
}
#[test]
fn apply_filter_u_f32_time_weights_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.time_weights.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"time_weights");
}
#[test]
fn apply_filter_u_f32_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn apply_filter_u_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: ApplyFilterU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_apply_filter_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn smear_scratch_len_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearScratchLen32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_scratch_len_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn smear_kernel_scratch_len_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelScratchLen32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_scratch_len_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn smear_f32_density_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: Smear32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.density.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"density");
}
#[test]
fn smear_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: Smear32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn smear_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: Smear32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn smear_f32_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: Smear32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn smear_f32_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: Smear32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f32;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn smear_kernel_f32_density_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.density.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"density");
}
#[test]
fn smear_kernel_f32_kernel_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.kernel.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"kernel");
}
#[test]
fn smear_kernel_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn smear_kernel_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn smear_kernel_f32_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn smear_kernel_f32_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernel32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f32;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn smear_u_f32_density_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.density.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"density");
}
#[test]
fn smear_u_f32_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn smear_u_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn smear_u_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn smear_u_f32_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn smear_u_f32_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f32;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn smear_u_f32_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn smear_u_f32_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f32;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn smear_kernel_u_f32_density_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.density.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"density");
}
#[test]
fn smear_kernel_u_f32_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn smear_kernel_u_f32_kernel_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.kernel.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"kernel");
}
#[test]
fn smear_kernel_u_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn smear_kernel_u_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn smear_kernel_u_f32_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn smear_kernel_u_f32_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f32;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn smear_kernel_u_f32_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn smear_kernel_u_f32_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: SmearKernelU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f32;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_smear_kernel_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn transverse_momentum_f32_f_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: TransverseMomentum32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    // SAFETY: This result type admits zero initialization.
    let mut result: Inverted32 = unsafe { core::mem::zeroed() };
    args.result = &raw mut result;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_transverse_momentum_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"f");
}
#[test]
fn transverse_momentum_f32_context_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: TransverseMomentum32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_transverse_momentum_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"context");
}
#[test]
fn transverse_momentum_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: TransverseMomentum32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_transverse_momentum_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn beam_tune_f32_turns_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTune32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.turns.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"turns");
}
#[test]
fn beam_tune_f32_work_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTune32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
}
#[test]
fn beam_tune_f32_work_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTune32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    let mut value = 17.0_f32;
    args.work.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn beam_tune_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTune32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn beam_tune_u_f32_turns_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTuneU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.turns.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"turns");
}
#[test]
fn beam_tune_u_f32_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTuneU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn beam_tune_u_f32_work_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTuneU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
}
#[test]
fn beam_tune_u_f32_work_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTuneU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.work.len = 1;
    let mut value = 17.0_f32;
    args.work.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"work");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn beam_tune_u_f32_result_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: BeamTuneU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.result = core::ptr::null_mut();
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_beam_tune_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"result");
}
#[test]
fn wiener_deconvolve_f32_data_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.data.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"data");
}
#[test]
fn wiener_deconvolve_f32_response_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.response.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"response");
}
#[test]
fn wiener_deconvolve_f32_noise_power_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.noise_power.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"noise_power");
}
#[test]
fn wiener_deconvolve_f32_signal_power_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.signal_power.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"signal_power");
}
#[test]
fn wiener_deconvolve_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn wiener_deconvolve_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn wiener_deconvolve_f32_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn wiener_deconvolve_f32_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolve32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f32;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn wiener_deconvolve_u_f32_data_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.data.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"data");
}
#[test]
fn wiener_deconvolve_u_f32_response_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.response.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"response");
}
#[test]
fn wiener_deconvolve_u_f32_noise_power_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.noise_power.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"noise_power");
}
#[test]
fn wiener_deconvolve_u_f32_signal_power_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.signal_power.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"signal_power");
}
#[test]
fn wiener_deconvolve_u_f32_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"std_dev");
}
#[test]
fn wiener_deconvolve_u_f32_out_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
}
#[test]
fn wiener_deconvolve_u_f32_out_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out.len = 1;
    let mut value = 17.0_f32;
    args.out.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn wiener_deconvolve_u_f32_out_std_dev_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
}
#[test]
fn wiener_deconvolve_u_f32_out_std_dev_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.out_std_dev.len = 1;
    let mut value = 17.0_f32;
    args.out_std_dev.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"out_std_dev");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
#[test]
fn wiener_deconvolve_u_f32_scratch_data_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
}
#[test]
fn wiener_deconvolve_u_f32_scratch_staging_null() {
    // SAFETY: The ABI argument fields admit all-zero initialization.
    let mut args: WienerDeconvolveU32 = unsafe { core::mem::zeroed() };
    let mut detail = Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    };
    args.scratch.len = 1;
    let mut value = 17.0_f32;
    args.scratch.data = &raw mut value;
    // SAFETY: Invalid null pointers must be rejected before any dereference.
    let status = unsafe { rm_hepspectral_wiener_deconvolve_u_f32(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
    assert_eq!(&detail.name[..detail.name_len], b"scratch");
    assert_eq!(value.to_bits(), 17.0_f32.to_bits());
}
