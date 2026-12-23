//! Pointer and transactional error contracts.
use ricemath_hep_spectral_capi::*;

// Each row names the ABI, pointer field, and the setup needed to isolate its error.
macro_rules! null_case {
    ($test:ident, $Args:ident, $export:ident, $field:ident, $scalar:ident, $category:ident) => {
        #[test]
        fn $test() {
            // SAFETY: All ABI argument fields admit zero initialization.
            let mut args: $Args = unsafe { core::mem::zeroed() };
            let mut detail = Detail {
                kind: -1, name: [0; 64], reason: [0; 192], name_len: 0, reason_len: 0,
            };
            null_case!(@setup args, $field, $scalar, $category);
            // SAFETY: The boundary must reject null pointers before dereferencing them.
            let status = unsafe { $export(args, &raw mut detail) };
            assert_eq!(status, 4);
            assert_eq!(detail.kind, 4);
            assert_eq!(&detail.name[..detail.name_len], stringify!($field).as_bytes());
            null_case!(@check args, $field, $scalar, $category);
        }
    };
    (@setup $args:ident, $field:ident, $scalar:ident, result) => {
        $args.result = core::ptr::null_mut();
    };
    (@setup $args:ident, $field:ident, $scalar:ident, input) => {
        $args.$field.len = 1;
    };
    (@setup $args:ident, $field:ident, $scalar:ident, staging) => {
        $args.$field.len = 1;
        // This local keeps the sentinel live through the export call.
        let value: &mut $scalar = &mut 17.0;
        $args.$field.data = value;
    };
    (@setup $args:ident, $field:ident, $scalar:ident, callback) => {
        // SAFETY: The scalar result record admits zero initialization.
        let value = &mut unsafe { core::mem::zeroed() };
        $args.result = value;
    };
    (@check $args:ident, $field:ident, $scalar:ident, staging) => {
        let expected: $scalar = 17.0;
        // SAFETY: Setup made this a pointer to the live, initialized sentinel above.
        assert_eq!(unsafe { (*$args.$field.data).to_bits() }, expected.to_bits());
    };
    (@check $args:ident, $field:ident, $scalar:ident, $category:ident) => {};
}

null_case! { langaus_pdf_result_data_null, LangausPdf64, rm_hepspectral_langaus_pdf, result, f64, result }
null_case! { langaus_cdf_result_data_null, LangausCdf64, rm_hepspectral_langaus_cdf, result, f64, result }
null_case! { langaus_pdf_u_result_data_null, LangausPdfU64, rm_hepspectral_langaus_pdf_u, result, f64, result }
null_case! { langaus_cdf_u_result_data_null, LangausCdfU64, rm_hepspectral_langaus_cdf_u, result, f64, result }
null_case! { langaus_mode_result_data_null, LangausMode64, rm_hepspectral_langaus_mode, result, f64, result }
null_case! { fox_wolfram_momenta_data_null, FoxWolfram64, rm_hepspectral_fox_wolfram, momenta, f64, input }
null_case! { fox_wolfram_out_data_null, FoxWolfram64, rm_hepspectral_fox_wolfram, out, f64, input }
null_case! { fox_wolfram_out_staging_null, FoxWolfram64, rm_hepspectral_fox_wolfram, out, f64, staging }
null_case! { jet_image_filter_image_data_null, JetImageFilter64, rm_hepspectral_jet_image_filter, image, f64, input }
null_case! { jet_image_filter_kernel_data_null, JetImageFilter64, rm_hepspectral_jet_image_filter, kernel, f64, input }
null_case! { jet_image_filter_out_data_null, JetImageFilter64, rm_hepspectral_jet_image_filter, out, f64, input }
null_case! { jet_image_filter_out_staging_null, JetImageFilter64, rm_hepspectral_jet_image_filter, out, f64, staging }
null_case! { jet_image_filter_scratch_data_null, JetImageFilter64, rm_hepspectral_jet_image_filter, scratch, f64, input }
null_case! { jet_image_filter_scratch_staging_null, JetImageFilter64, rm_hepspectral_jet_image_filter, scratch, f64, staging }
null_case! { jet_image_filter_u_image_data_null, JetImageFilterU64, rm_hepspectral_jet_image_filter_u, image, f64, input }
null_case! { jet_image_filter_u_std_dev_data_null, JetImageFilterU64, rm_hepspectral_jet_image_filter_u, std_dev, f64, input }
null_case! { jet_image_filter_u_kernel_data_null, JetImageFilterU64, rm_hepspectral_jet_image_filter_u, kernel, f64, input }
null_case! { jet_image_filter_u_out_data_null, JetImageFilterU64, rm_hepspectral_jet_image_filter_u, out, f64, input }
null_case! { jet_image_filter_u_out_staging_null, JetImageFilterU64, rm_hepspectral_jet_image_filter_u, out, f64, staging }
null_case! { jet_image_filter_u_out_std_dev_data_null, JetImageFilterU64, rm_hepspectral_jet_image_filter_u, out_std_dev, f64, input }
null_case! { jet_image_filter_u_out_std_dev_staging_null, JetImageFilterU64, rm_hepspectral_jet_image_filter_u, out_std_dev, f64, staging }
null_case! { jet_image_filter_u_scratch_data_null, JetImageFilterU64, rm_hepspectral_jet_image_filter_u, scratch, f64, input }
null_case! { jet_image_filter_u_scratch_staging_null, JetImageFilterU64, rm_hepspectral_jet_image_filter_u, scratch, f64, staging }
null_case! { fox_wolfram_u_momenta_data_null, FoxWolframU64, rm_hepspectral_fox_wolfram_u, momenta, f64, input }
null_case! { fox_wolfram_u_std_dev_data_null, FoxWolframU64, rm_hepspectral_fox_wolfram_u, std_dev, f64, input }
null_case! { fox_wolfram_u_out_data_null, FoxWolframU64, rm_hepspectral_fox_wolfram_u, out, f64, input }
null_case! { fox_wolfram_u_out_staging_null, FoxWolframU64, rm_hepspectral_fox_wolfram_u, out, f64, staging }
null_case! { fox_wolfram_u_out_std_dev_data_null, FoxWolframU64, rm_hepspectral_fox_wolfram_u, out_std_dev, f64, input }
null_case! { fox_wolfram_u_out_std_dev_staging_null, FoxWolframU64, rm_hepspectral_fox_wolfram_u, out_std_dev, f64, staging }
null_case! { density_at_phi_data_null, DensityAt64, rm_hepspectral_density_at, phi, f64, callback }
null_case! { density_at_result_data_null, DensityAt64, rm_hepspectral_density_at, result, f64, result }
null_case! { distribution_at_phi_data_null, DistributionAt64, rm_hepspectral_distribution_at, phi, f64, callback }
null_case! { distribution_at_result_data_null, DistributionAt64, rm_hepspectral_distribution_at, result, f64, result }
null_case! { compound_poisson_scratch_len_result_data_null, CompoundPoissonScratchLen64, rm_hepspectral_compound_poisson_scratch_len, result, f64, result }
null_case! { compound_poisson_single_data_null, CompoundPoisson64, rm_hepspectral_compound_poisson, single, f64, input }
null_case! { compound_poisson_out_data_null, CompoundPoisson64, rm_hepspectral_compound_poisson, out, f64, input }
null_case! { compound_poisson_out_staging_null, CompoundPoisson64, rm_hepspectral_compound_poisson, out, f64, staging }
null_case! { compound_poisson_scratch_data_null, CompoundPoisson64, rm_hepspectral_compound_poisson, scratch, f64, input }
null_case! { compound_poisson_scratch_staging_null, CompoundPoisson64, rm_hepspectral_compound_poisson, scratch, f64, staging }
null_case! { compound_poisson_panjer_single_data_null, CompoundPoissonPanjer64, rm_hepspectral_compound_poisson_panjer, single, f64, input }
null_case! { compound_poisson_panjer_out_data_null, CompoundPoissonPanjer64, rm_hepspectral_compound_poisson_panjer, out, f64, input }
null_case! { compound_poisson_panjer_out_staging_null, CompoundPoissonPanjer64, rm_hepspectral_compound_poisson_panjer, out, f64, staging }
null_case! { compound_poisson_u_single_data_null, CompoundPoissonU64, rm_hepspectral_compound_poisson_u, single, f64, input }
null_case! { compound_poisson_u_std_single_data_null, CompoundPoissonU64, rm_hepspectral_compound_poisson_u, std_single, f64, input }
null_case! { compound_poisson_u_out_data_null, CompoundPoissonU64, rm_hepspectral_compound_poisson_u, out, f64, input }
null_case! { compound_poisson_u_out_staging_null, CompoundPoissonU64, rm_hepspectral_compound_poisson_u, out, f64, staging }
null_case! { compound_poisson_u_out_std_dev_data_null, CompoundPoissonU64, rm_hepspectral_compound_poisson_u, out_std_dev, f64, input }
null_case! { compound_poisson_u_out_std_dev_staging_null, CompoundPoissonU64, rm_hepspectral_compound_poisson_u, out_std_dev, f64, staging }
null_case! { compound_poisson_u_scratch_data_null, CompoundPoissonU64, rm_hepspectral_compound_poisson_u, scratch, f64, input }
null_case! { compound_poisson_u_scratch_staging_null, CompoundPoissonU64, rm_hepspectral_compound_poisson_u, scratch, f64, staging }
null_case! { optimal_filter_pulse_data_null, OptimalFilter64, rm_hepspectral_optimal_filter, pulse, f64, input }
null_case! { optimal_filter_slope_data_null, OptimalFilter64, rm_hepspectral_optimal_filter, slope, f64, input }
null_case! { optimal_filter_covariance_data_null, OptimalFilter64, rm_hepspectral_optimal_filter, covariance, f64, input }
null_case! { optimal_filter_amplitude_weights_data_null, OptimalFilter64, rm_hepspectral_optimal_filter, amplitude_weights, f64, input }
null_case! { optimal_filter_amplitude_weights_staging_null, OptimalFilter64, rm_hepspectral_optimal_filter, amplitude_weights, f64, staging }
null_case! { optimal_filter_time_weights_data_null, OptimalFilter64, rm_hepspectral_optimal_filter, time_weights, f64, input }
null_case! { optimal_filter_time_weights_staging_null, OptimalFilter64, rm_hepspectral_optimal_filter, time_weights, f64, staging }
null_case! { optimal_filter_work_data_null, OptimalFilter64, rm_hepspectral_optimal_filter, work, f64, input }
null_case! { optimal_filter_work_staging_null, OptimalFilter64, rm_hepspectral_optimal_filter, work, f64, staging }
null_case! { optimal_filter_result_data_null, OptimalFilter64, rm_hepspectral_optimal_filter, result, f64, result }
null_case! { apply_filter_samples_data_null, ApplyFilter64, rm_hepspectral_apply_filter, samples, f64, input }
null_case! { apply_filter_amplitude_weights_data_null, ApplyFilter64, rm_hepspectral_apply_filter, amplitude_weights, f64, input }
null_case! { apply_filter_time_weights_data_null, ApplyFilter64, rm_hepspectral_apply_filter, time_weights, f64, input }
null_case! { apply_filter_result_data_null, ApplyFilter64, rm_hepspectral_apply_filter, result, f64, result }
null_case! { apply_filter_u_samples_data_null, ApplyFilterU64, rm_hepspectral_apply_filter_u, samples, f64, input }
null_case! { apply_filter_u_amplitude_weights_data_null, ApplyFilterU64, rm_hepspectral_apply_filter_u, amplitude_weights, f64, input }
null_case! { apply_filter_u_time_weights_data_null, ApplyFilterU64, rm_hepspectral_apply_filter_u, time_weights, f64, input }
null_case! { apply_filter_u_std_dev_data_null, ApplyFilterU64, rm_hepspectral_apply_filter_u, std_dev, f64, input }
null_case! { apply_filter_u_result_data_null, ApplyFilterU64, rm_hepspectral_apply_filter_u, result, f64, result }
null_case! { smear_scratch_len_result_data_null, SmearScratchLen64, rm_hepspectral_smear_scratch_len, result, f64, result }
null_case! { smear_kernel_scratch_len_result_data_null, SmearKernelScratchLen64, rm_hepspectral_smear_kernel_scratch_len, result, f64, result }
null_case! { smear_density_data_null, Smear64, rm_hepspectral_smear, density, f64, input }
null_case! { smear_out_data_null, Smear64, rm_hepspectral_smear, out, f64, input }
null_case! { smear_out_staging_null, Smear64, rm_hepspectral_smear, out, f64, staging }
null_case! { smear_scratch_data_null, Smear64, rm_hepspectral_smear, scratch, f64, input }
null_case! { smear_scratch_staging_null, Smear64, rm_hepspectral_smear, scratch, f64, staging }
null_case! { smear_kernel_density_data_null, SmearKernel64, rm_hepspectral_smear_kernel, density, f64, input }
null_case! { smear_kernel_kernel_data_null, SmearKernel64, rm_hepspectral_smear_kernel, kernel, f64, input }
null_case! { smear_kernel_out_data_null, SmearKernel64, rm_hepspectral_smear_kernel, out, f64, input }
null_case! { smear_kernel_out_staging_null, SmearKernel64, rm_hepspectral_smear_kernel, out, f64, staging }
null_case! { smear_kernel_scratch_data_null, SmearKernel64, rm_hepspectral_smear_kernel, scratch, f64, input }
null_case! { smear_kernel_scratch_staging_null, SmearKernel64, rm_hepspectral_smear_kernel, scratch, f64, staging }
null_case! { smear_u_density_data_null, SmearU64, rm_hepspectral_smear_u, density, f64, input }
null_case! { smear_u_std_dev_data_null, SmearU64, rm_hepspectral_smear_u, std_dev, f64, input }
null_case! { smear_u_out_data_null, SmearU64, rm_hepspectral_smear_u, out, f64, input }
null_case! { smear_u_out_staging_null, SmearU64, rm_hepspectral_smear_u, out, f64, staging }
null_case! { smear_u_out_std_dev_data_null, SmearU64, rm_hepspectral_smear_u, out_std_dev, f64, input }
null_case! { smear_u_out_std_dev_staging_null, SmearU64, rm_hepspectral_smear_u, out_std_dev, f64, staging }
null_case! { smear_u_scratch_data_null, SmearU64, rm_hepspectral_smear_u, scratch, f64, input }
null_case! { smear_u_scratch_staging_null, SmearU64, rm_hepspectral_smear_u, scratch, f64, staging }
null_case! { smear_kernel_u_density_data_null, SmearKernelU64, rm_hepspectral_smear_kernel_u, density, f64, input }
null_case! { smear_kernel_u_std_dev_data_null, SmearKernelU64, rm_hepspectral_smear_kernel_u, std_dev, f64, input }
null_case! { smear_kernel_u_kernel_data_null, SmearKernelU64, rm_hepspectral_smear_kernel_u, kernel, f64, input }
null_case! { smear_kernel_u_out_data_null, SmearKernelU64, rm_hepspectral_smear_kernel_u, out, f64, input }
null_case! { smear_kernel_u_out_staging_null, SmearKernelU64, rm_hepspectral_smear_kernel_u, out, f64, staging }
null_case! { smear_kernel_u_out_std_dev_data_null, SmearKernelU64, rm_hepspectral_smear_kernel_u, out_std_dev, f64, input }
null_case! { smear_kernel_u_out_std_dev_staging_null, SmearKernelU64, rm_hepspectral_smear_kernel_u, out_std_dev, f64, staging }
null_case! { smear_kernel_u_scratch_data_null, SmearKernelU64, rm_hepspectral_smear_kernel_u, scratch, f64, input }
null_case! { smear_kernel_u_scratch_staging_null, SmearKernelU64, rm_hepspectral_smear_kernel_u, scratch, f64, staging }
null_case! { transverse_momentum_f_data_null, TransverseMomentum64, rm_hepspectral_transverse_momentum, f, f64, callback }
null_case! { transverse_momentum_result_data_null, TransverseMomentum64, rm_hepspectral_transverse_momentum, result, f64, result }
null_case! { beam_tune_turns_data_null, BeamTune64, rm_hepspectral_beam_tune, turns, f64, input }
null_case! { beam_tune_work_data_null, BeamTune64, rm_hepspectral_beam_tune, work, f64, input }
null_case! { beam_tune_work_staging_null, BeamTune64, rm_hepspectral_beam_tune, work, f64, staging }
null_case! { beam_tune_result_data_null, BeamTune64, rm_hepspectral_beam_tune, result, f64, result }
null_case! { beam_tune_u_turns_data_null, BeamTuneU64, rm_hepspectral_beam_tune_u, turns, f64, input }
null_case! { beam_tune_u_std_dev_data_null, BeamTuneU64, rm_hepspectral_beam_tune_u, std_dev, f64, input }
null_case! { beam_tune_u_work_data_null, BeamTuneU64, rm_hepspectral_beam_tune_u, work, f64, input }
null_case! { beam_tune_u_work_staging_null, BeamTuneU64, rm_hepspectral_beam_tune_u, work, f64, staging }
null_case! { beam_tune_u_result_data_null, BeamTuneU64, rm_hepspectral_beam_tune_u, result, f64, result }
null_case! { wiener_deconvolve_data_data_null, WienerDeconvolve64, rm_hepspectral_wiener_deconvolve, data, f64, input }
null_case! { wiener_deconvolve_response_data_null, WienerDeconvolve64, rm_hepspectral_wiener_deconvolve, response, f64, input }
null_case! { wiener_deconvolve_noise_power_data_null, WienerDeconvolve64, rm_hepspectral_wiener_deconvolve, noise_power, f64, input }
null_case! { wiener_deconvolve_signal_power_data_null, WienerDeconvolve64, rm_hepspectral_wiener_deconvolve, signal_power, f64, input }
null_case! { wiener_deconvolve_out_data_null, WienerDeconvolve64, rm_hepspectral_wiener_deconvolve, out, f64, input }
null_case! { wiener_deconvolve_out_staging_null, WienerDeconvolve64, rm_hepspectral_wiener_deconvolve, out, f64, staging }
null_case! { wiener_deconvolve_scratch_data_null, WienerDeconvolve64, rm_hepspectral_wiener_deconvolve, scratch, f64, input }
null_case! { wiener_deconvolve_scratch_staging_null, WienerDeconvolve64, rm_hepspectral_wiener_deconvolve, scratch, f64, staging }
null_case! { wiener_deconvolve_u_data_data_null, WienerDeconvolveU64, rm_hepspectral_wiener_deconvolve_u, data, f64, input }
null_case! { wiener_deconvolve_u_response_data_null, WienerDeconvolveU64, rm_hepspectral_wiener_deconvolve_u, response, f64, input }
null_case! { wiener_deconvolve_u_noise_power_data_null, WienerDeconvolveU64, rm_hepspectral_wiener_deconvolve_u, noise_power, f64, input }
null_case! { wiener_deconvolve_u_signal_power_data_null, WienerDeconvolveU64, rm_hepspectral_wiener_deconvolve_u, signal_power, f64, input }
null_case! { wiener_deconvolve_u_std_dev_data_null, WienerDeconvolveU64, rm_hepspectral_wiener_deconvolve_u, std_dev, f64, input }
null_case! { wiener_deconvolve_u_out_data_null, WienerDeconvolveU64, rm_hepspectral_wiener_deconvolve_u, out, f64, input }
null_case! { wiener_deconvolve_u_out_staging_null, WienerDeconvolveU64, rm_hepspectral_wiener_deconvolve_u, out, f64, staging }
null_case! { wiener_deconvolve_u_out_std_dev_data_null, WienerDeconvolveU64, rm_hepspectral_wiener_deconvolve_u, out_std_dev, f64, input }
null_case! { wiener_deconvolve_u_out_std_dev_staging_null, WienerDeconvolveU64, rm_hepspectral_wiener_deconvolve_u, out_std_dev, f64, staging }
null_case! { wiener_deconvolve_u_scratch_data_null, WienerDeconvolveU64, rm_hepspectral_wiener_deconvolve_u, scratch, f64, input }
null_case! { wiener_deconvolve_u_scratch_staging_null, WienerDeconvolveU64, rm_hepspectral_wiener_deconvolve_u, scratch, f64, staging }
null_case! { langaus_pdf_f32_result_data_null, LangausPdf32, rm_hepspectral_langaus_pdf_f32, result, f32, result }
null_case! { langaus_cdf_f32_result_data_null, LangausCdf32, rm_hepspectral_langaus_cdf_f32, result, f32, result }
null_case! { langaus_pdf_u_f32_result_data_null, LangausPdfU32, rm_hepspectral_langaus_pdf_u_f32, result, f32, result }
null_case! { langaus_cdf_u_f32_result_data_null, LangausCdfU32, rm_hepspectral_langaus_cdf_u_f32, result, f32, result }
null_case! { langaus_mode_f32_result_data_null, LangausMode32, rm_hepspectral_langaus_mode_f32, result, f32, result }
null_case! { fox_wolfram_f32_momenta_data_null, FoxWolfram32, rm_hepspectral_fox_wolfram_f32, momenta, f32, input }
null_case! { fox_wolfram_f32_out_data_null, FoxWolfram32, rm_hepspectral_fox_wolfram_f32, out, f32, input }
null_case! { fox_wolfram_f32_out_staging_null, FoxWolfram32, rm_hepspectral_fox_wolfram_f32, out, f32, staging }
null_case! { jet_image_filter_f32_image_data_null, JetImageFilter32, rm_hepspectral_jet_image_filter_f32, image, f32, input }
null_case! { jet_image_filter_f32_kernel_data_null, JetImageFilter32, rm_hepspectral_jet_image_filter_f32, kernel, f32, input }
null_case! { jet_image_filter_f32_out_data_null, JetImageFilter32, rm_hepspectral_jet_image_filter_f32, out, f32, input }
null_case! { jet_image_filter_f32_out_staging_null, JetImageFilter32, rm_hepspectral_jet_image_filter_f32, out, f32, staging }
null_case! { jet_image_filter_f32_scratch_data_null, JetImageFilter32, rm_hepspectral_jet_image_filter_f32, scratch, f32, input }
null_case! { jet_image_filter_f32_scratch_staging_null, JetImageFilter32, rm_hepspectral_jet_image_filter_f32, scratch, f32, staging }
null_case! { jet_image_filter_u_f32_image_data_null, JetImageFilterU32, rm_hepspectral_jet_image_filter_u_f32, image, f32, input }
null_case! { jet_image_filter_u_f32_std_dev_data_null, JetImageFilterU32, rm_hepspectral_jet_image_filter_u_f32, std_dev, f32, input }
null_case! { jet_image_filter_u_f32_kernel_data_null, JetImageFilterU32, rm_hepspectral_jet_image_filter_u_f32, kernel, f32, input }
null_case! { jet_image_filter_u_f32_out_data_null, JetImageFilterU32, rm_hepspectral_jet_image_filter_u_f32, out, f32, input }
null_case! { jet_image_filter_u_f32_out_staging_null, JetImageFilterU32, rm_hepspectral_jet_image_filter_u_f32, out, f32, staging }
null_case! { jet_image_filter_u_f32_out_std_dev_data_null, JetImageFilterU32, rm_hepspectral_jet_image_filter_u_f32, out_std_dev, f32, input }
null_case! { jet_image_filter_u_f32_out_std_dev_staging_null, JetImageFilterU32, rm_hepspectral_jet_image_filter_u_f32, out_std_dev, f32, staging }
null_case! { jet_image_filter_u_f32_scratch_data_null, JetImageFilterU32, rm_hepspectral_jet_image_filter_u_f32, scratch, f32, input }
null_case! { jet_image_filter_u_f32_scratch_staging_null, JetImageFilterU32, rm_hepspectral_jet_image_filter_u_f32, scratch, f32, staging }
null_case! { fox_wolfram_u_f32_momenta_data_null, FoxWolframU32, rm_hepspectral_fox_wolfram_u_f32, momenta, f32, input }
null_case! { fox_wolfram_u_f32_std_dev_data_null, FoxWolframU32, rm_hepspectral_fox_wolfram_u_f32, std_dev, f32, input }
null_case! { fox_wolfram_u_f32_out_data_null, FoxWolframU32, rm_hepspectral_fox_wolfram_u_f32, out, f32, input }
null_case! { fox_wolfram_u_f32_out_staging_null, FoxWolframU32, rm_hepspectral_fox_wolfram_u_f32, out, f32, staging }
null_case! { fox_wolfram_u_f32_out_std_dev_data_null, FoxWolframU32, rm_hepspectral_fox_wolfram_u_f32, out_std_dev, f32, input }
null_case! { fox_wolfram_u_f32_out_std_dev_staging_null, FoxWolframU32, rm_hepspectral_fox_wolfram_u_f32, out_std_dev, f32, staging }
null_case! { density_at_f32_phi_data_null, DensityAt32, rm_hepspectral_density_at_f32, phi, f32, callback }
null_case! { density_at_f32_result_data_null, DensityAt32, rm_hepspectral_density_at_f32, result, f32, result }
null_case! { distribution_at_f32_phi_data_null, DistributionAt32, rm_hepspectral_distribution_at_f32, phi, f32, callback }
null_case! { distribution_at_f32_result_data_null, DistributionAt32, rm_hepspectral_distribution_at_f32, result, f32, result }
null_case! { compound_poisson_scratch_len_f32_result_data_null, CompoundPoissonScratchLen32, rm_hepspectral_compound_poisson_scratch_len_f32, result, f32, result }
null_case! { compound_poisson_f32_single_data_null, CompoundPoisson32, rm_hepspectral_compound_poisson_f32, single, f32, input }
null_case! { compound_poisson_f32_out_data_null, CompoundPoisson32, rm_hepspectral_compound_poisson_f32, out, f32, input }
null_case! { compound_poisson_f32_out_staging_null, CompoundPoisson32, rm_hepspectral_compound_poisson_f32, out, f32, staging }
null_case! { compound_poisson_f32_scratch_data_null, CompoundPoisson32, rm_hepspectral_compound_poisson_f32, scratch, f32, input }
null_case! { compound_poisson_f32_scratch_staging_null, CompoundPoisson32, rm_hepspectral_compound_poisson_f32, scratch, f32, staging }
null_case! { compound_poisson_panjer_f32_single_data_null, CompoundPoissonPanjer32, rm_hepspectral_compound_poisson_panjer_f32, single, f32, input }
null_case! { compound_poisson_panjer_f32_out_data_null, CompoundPoissonPanjer32, rm_hepspectral_compound_poisson_panjer_f32, out, f32, input }
null_case! { compound_poisson_panjer_f32_out_staging_null, CompoundPoissonPanjer32, rm_hepspectral_compound_poisson_panjer_f32, out, f32, staging }
null_case! { compound_poisson_u_f32_single_data_null, CompoundPoissonU32, rm_hepspectral_compound_poisson_u_f32, single, f32, input }
null_case! { compound_poisson_u_f32_std_single_data_null, CompoundPoissonU32, rm_hepspectral_compound_poisson_u_f32, std_single, f32, input }
null_case! { compound_poisson_u_f32_out_data_null, CompoundPoissonU32, rm_hepspectral_compound_poisson_u_f32, out, f32, input }
null_case! { compound_poisson_u_f32_out_staging_null, CompoundPoissonU32, rm_hepspectral_compound_poisson_u_f32, out, f32, staging }
null_case! { compound_poisson_u_f32_out_std_dev_data_null, CompoundPoissonU32, rm_hepspectral_compound_poisson_u_f32, out_std_dev, f32, input }
null_case! { compound_poisson_u_f32_out_std_dev_staging_null, CompoundPoissonU32, rm_hepspectral_compound_poisson_u_f32, out_std_dev, f32, staging }
null_case! { compound_poisson_u_f32_scratch_data_null, CompoundPoissonU32, rm_hepspectral_compound_poisson_u_f32, scratch, f32, input }
null_case! { compound_poisson_u_f32_scratch_staging_null, CompoundPoissonU32, rm_hepspectral_compound_poisson_u_f32, scratch, f32, staging }
null_case! { optimal_filter_f32_pulse_data_null, OptimalFilter32, rm_hepspectral_optimal_filter_f32, pulse, f32, input }
null_case! { optimal_filter_f32_slope_data_null, OptimalFilter32, rm_hepspectral_optimal_filter_f32, slope, f32, input }
null_case! { optimal_filter_f32_covariance_data_null, OptimalFilter32, rm_hepspectral_optimal_filter_f32, covariance, f32, input }
null_case! { optimal_filter_f32_amplitude_weights_data_null, OptimalFilter32, rm_hepspectral_optimal_filter_f32, amplitude_weights, f32, input }
null_case! { optimal_filter_f32_amplitude_weights_staging_null, OptimalFilter32, rm_hepspectral_optimal_filter_f32, amplitude_weights, f32, staging }
null_case! { optimal_filter_f32_time_weights_data_null, OptimalFilter32, rm_hepspectral_optimal_filter_f32, time_weights, f32, input }
null_case! { optimal_filter_f32_time_weights_staging_null, OptimalFilter32, rm_hepspectral_optimal_filter_f32, time_weights, f32, staging }
null_case! { optimal_filter_f32_work_data_null, OptimalFilter32, rm_hepspectral_optimal_filter_f32, work, f32, input }
null_case! { optimal_filter_f32_work_staging_null, OptimalFilter32, rm_hepspectral_optimal_filter_f32, work, f32, staging }
null_case! { optimal_filter_f32_result_data_null, OptimalFilter32, rm_hepspectral_optimal_filter_f32, result, f32, result }
null_case! { apply_filter_f32_samples_data_null, ApplyFilter32, rm_hepspectral_apply_filter_f32, samples, f32, input }
null_case! { apply_filter_f32_amplitude_weights_data_null, ApplyFilter32, rm_hepspectral_apply_filter_f32, amplitude_weights, f32, input }
null_case! { apply_filter_f32_time_weights_data_null, ApplyFilter32, rm_hepspectral_apply_filter_f32, time_weights, f32, input }
null_case! { apply_filter_f32_result_data_null, ApplyFilter32, rm_hepspectral_apply_filter_f32, result, f32, result }
null_case! { apply_filter_u_f32_samples_data_null, ApplyFilterU32, rm_hepspectral_apply_filter_u_f32, samples, f32, input }
null_case! { apply_filter_u_f32_amplitude_weights_data_null, ApplyFilterU32, rm_hepspectral_apply_filter_u_f32, amplitude_weights, f32, input }
null_case! { apply_filter_u_f32_time_weights_data_null, ApplyFilterU32, rm_hepspectral_apply_filter_u_f32, time_weights, f32, input }
null_case! { apply_filter_u_f32_std_dev_data_null, ApplyFilterU32, rm_hepspectral_apply_filter_u_f32, std_dev, f32, input }
null_case! { apply_filter_u_f32_result_data_null, ApplyFilterU32, rm_hepspectral_apply_filter_u_f32, result, f32, result }
null_case! { smear_scratch_len_f32_result_data_null, SmearScratchLen32, rm_hepspectral_smear_scratch_len_f32, result, f32, result }
null_case! { smear_kernel_scratch_len_f32_result_data_null, SmearKernelScratchLen32, rm_hepspectral_smear_kernel_scratch_len_f32, result, f32, result }
null_case! { smear_f32_density_data_null, Smear32, rm_hepspectral_smear_f32, density, f32, input }
null_case! { smear_f32_out_data_null, Smear32, rm_hepspectral_smear_f32, out, f32, input }
null_case! { smear_f32_out_staging_null, Smear32, rm_hepspectral_smear_f32, out, f32, staging }
null_case! { smear_f32_scratch_data_null, Smear32, rm_hepspectral_smear_f32, scratch, f32, input }
null_case! { smear_f32_scratch_staging_null, Smear32, rm_hepspectral_smear_f32, scratch, f32, staging }
null_case! { smear_kernel_f32_density_data_null, SmearKernel32, rm_hepspectral_smear_kernel_f32, density, f32, input }
null_case! { smear_kernel_f32_kernel_data_null, SmearKernel32, rm_hepspectral_smear_kernel_f32, kernel, f32, input }
null_case! { smear_kernel_f32_out_data_null, SmearKernel32, rm_hepspectral_smear_kernel_f32, out, f32, input }
null_case! { smear_kernel_f32_out_staging_null, SmearKernel32, rm_hepspectral_smear_kernel_f32, out, f32, staging }
null_case! { smear_kernel_f32_scratch_data_null, SmearKernel32, rm_hepspectral_smear_kernel_f32, scratch, f32, input }
null_case! { smear_kernel_f32_scratch_staging_null, SmearKernel32, rm_hepspectral_smear_kernel_f32, scratch, f32, staging }
null_case! { smear_u_f32_density_data_null, SmearU32, rm_hepspectral_smear_u_f32, density, f32, input }
null_case! { smear_u_f32_std_dev_data_null, SmearU32, rm_hepspectral_smear_u_f32, std_dev, f32, input }
null_case! { smear_u_f32_out_data_null, SmearU32, rm_hepspectral_smear_u_f32, out, f32, input }
null_case! { smear_u_f32_out_staging_null, SmearU32, rm_hepspectral_smear_u_f32, out, f32, staging }
null_case! { smear_u_f32_out_std_dev_data_null, SmearU32, rm_hepspectral_smear_u_f32, out_std_dev, f32, input }
null_case! { smear_u_f32_out_std_dev_staging_null, SmearU32, rm_hepspectral_smear_u_f32, out_std_dev, f32, staging }
null_case! { smear_u_f32_scratch_data_null, SmearU32, rm_hepspectral_smear_u_f32, scratch, f32, input }
null_case! { smear_u_f32_scratch_staging_null, SmearU32, rm_hepspectral_smear_u_f32, scratch, f32, staging }
null_case! { smear_kernel_u_f32_density_data_null, SmearKernelU32, rm_hepspectral_smear_kernel_u_f32, density, f32, input }
null_case! { smear_kernel_u_f32_std_dev_data_null, SmearKernelU32, rm_hepspectral_smear_kernel_u_f32, std_dev, f32, input }
null_case! { smear_kernel_u_f32_kernel_data_null, SmearKernelU32, rm_hepspectral_smear_kernel_u_f32, kernel, f32, input }
null_case! { smear_kernel_u_f32_out_data_null, SmearKernelU32, rm_hepspectral_smear_kernel_u_f32, out, f32, input }
null_case! { smear_kernel_u_f32_out_staging_null, SmearKernelU32, rm_hepspectral_smear_kernel_u_f32, out, f32, staging }
null_case! { smear_kernel_u_f32_out_std_dev_data_null, SmearKernelU32, rm_hepspectral_smear_kernel_u_f32, out_std_dev, f32, input }
null_case! { smear_kernel_u_f32_out_std_dev_staging_null, SmearKernelU32, rm_hepspectral_smear_kernel_u_f32, out_std_dev, f32, staging }
null_case! { smear_kernel_u_f32_scratch_data_null, SmearKernelU32, rm_hepspectral_smear_kernel_u_f32, scratch, f32, input }
null_case! { smear_kernel_u_f32_scratch_staging_null, SmearKernelU32, rm_hepspectral_smear_kernel_u_f32, scratch, f32, staging }
null_case! { transverse_momentum_f32_f_data_null, TransverseMomentum32, rm_hepspectral_transverse_momentum_f32, f, f32, callback }
null_case! { transverse_momentum_f32_result_data_null, TransverseMomentum32, rm_hepspectral_transverse_momentum_f32, result, f32, result }
null_case! { beam_tune_f32_turns_data_null, BeamTune32, rm_hepspectral_beam_tune_f32, turns, f32, input }
null_case! { beam_tune_f32_work_data_null, BeamTune32, rm_hepspectral_beam_tune_f32, work, f32, input }
null_case! { beam_tune_f32_work_staging_null, BeamTune32, rm_hepspectral_beam_tune_f32, work, f32, staging }
null_case! { beam_tune_f32_result_data_null, BeamTune32, rm_hepspectral_beam_tune_f32, result, f32, result }
null_case! { beam_tune_u_f32_turns_data_null, BeamTuneU32, rm_hepspectral_beam_tune_u_f32, turns, f32, input }
null_case! { beam_tune_u_f32_std_dev_data_null, BeamTuneU32, rm_hepspectral_beam_tune_u_f32, std_dev, f32, input }
null_case! { beam_tune_u_f32_work_data_null, BeamTuneU32, rm_hepspectral_beam_tune_u_f32, work, f32, input }
null_case! { beam_tune_u_f32_work_staging_null, BeamTuneU32, rm_hepspectral_beam_tune_u_f32, work, f32, staging }
null_case! { beam_tune_u_f32_result_data_null, BeamTuneU32, rm_hepspectral_beam_tune_u_f32, result, f32, result }
null_case! { wiener_deconvolve_f32_data_data_null, WienerDeconvolve32, rm_hepspectral_wiener_deconvolve_f32, data, f32, input }
null_case! { wiener_deconvolve_f32_response_data_null, WienerDeconvolve32, rm_hepspectral_wiener_deconvolve_f32, response, f32, input }
null_case! { wiener_deconvolve_f32_noise_power_data_null, WienerDeconvolve32, rm_hepspectral_wiener_deconvolve_f32, noise_power, f32, input }
null_case! { wiener_deconvolve_f32_signal_power_data_null, WienerDeconvolve32, rm_hepspectral_wiener_deconvolve_f32, signal_power, f32, input }
null_case! { wiener_deconvolve_f32_out_data_null, WienerDeconvolve32, rm_hepspectral_wiener_deconvolve_f32, out, f32, input }
null_case! { wiener_deconvolve_f32_out_staging_null, WienerDeconvolve32, rm_hepspectral_wiener_deconvolve_f32, out, f32, staging }
null_case! { wiener_deconvolve_f32_scratch_data_null, WienerDeconvolve32, rm_hepspectral_wiener_deconvolve_f32, scratch, f32, input }
null_case! { wiener_deconvolve_f32_scratch_staging_null, WienerDeconvolve32, rm_hepspectral_wiener_deconvolve_f32, scratch, f32, staging }
null_case! { wiener_deconvolve_u_f32_data_data_null, WienerDeconvolveU32, rm_hepspectral_wiener_deconvolve_u_f32, data, f32, input }
null_case! { wiener_deconvolve_u_f32_response_data_null, WienerDeconvolveU32, rm_hepspectral_wiener_deconvolve_u_f32, response, f32, input }
null_case! { wiener_deconvolve_u_f32_noise_power_data_null, WienerDeconvolveU32, rm_hepspectral_wiener_deconvolve_u_f32, noise_power, f32, input }
null_case! { wiener_deconvolve_u_f32_signal_power_data_null, WienerDeconvolveU32, rm_hepspectral_wiener_deconvolve_u_f32, signal_power, f32, input }
null_case! { wiener_deconvolve_u_f32_std_dev_data_null, WienerDeconvolveU32, rm_hepspectral_wiener_deconvolve_u_f32, std_dev, f32, input }
null_case! { wiener_deconvolve_u_f32_out_data_null, WienerDeconvolveU32, rm_hepspectral_wiener_deconvolve_u_f32, out, f32, input }
null_case! { wiener_deconvolve_u_f32_out_staging_null, WienerDeconvolveU32, rm_hepspectral_wiener_deconvolve_u_f32, out, f32, staging }
null_case! { wiener_deconvolve_u_f32_out_std_dev_data_null, WienerDeconvolveU32, rm_hepspectral_wiener_deconvolve_u_f32, out_std_dev, f32, input }
null_case! { wiener_deconvolve_u_f32_out_std_dev_staging_null, WienerDeconvolveU32, rm_hepspectral_wiener_deconvolve_u_f32, out_std_dev, f32, staging }
null_case! { wiener_deconvolve_u_f32_scratch_data_null, WienerDeconvolveU32, rm_hepspectral_wiener_deconvolve_u_f32, scratch, f32, input }
null_case! { wiener_deconvolve_u_f32_scratch_staging_null, WienerDeconvolveU32, rm_hepspectral_wiener_deconvolve_u_f32, scratch, f32, staging }
