//! Independent Rust bit reference for the Python uncertainty calls.
use ricemath_hep_spectral::*;

fn emit(name: &str, values: &[f64], errors: &[f64]) {
    let bits: Vec<String> = values.iter().chain(errors).map(|v| format!("{:016x}", v.to_bits())).collect();
    println!("{name}:{}", bits.join(","));
}

fn main() -> Result<(), Error> {
    let x = [1.0_f64, 2.0, 3.0, 2.0];
    let mut out = [0.0; 4];
    let mut sd = [0.0; 4];
    let mut work = vec![0.0; smear_scratch_len(4, 1.0, 0.5)?];
    smear_u(&x, &[0.001], 1.0, 0.5, &mut out, &mut sd, &mut work)?;
    emit("smear", &out, &sd);
    let mut work = vec![0.0; smear_kernel_scratch_len(4, 3)?];
    smear_kernel_u(&x, &[0.001], &[0.25, 0.5, 0.25], &mut out, &mut sd, &mut work)?;
    emit("smear_kernel", &out, &sd);
    wiener_deconvolve_u(&x, &[1.0, 0.0, 0.0, 0.0], &[0.1; 4], &[1.0; 4], &[0.001],
                        &mut out, &mut sd, &mut [0.0; 24])?;
    emit("wiener_deconvolve", &out, &sd);
    jet_image_filter_u(&x, &[0.001], [2, 2], &[1.0], [1, 1], &mut out, &mut sd, &mut [0.0; 2])?;
    emit("jet_image_filter", &out, &sd);
    let mut moments = [0.0; 7];
    let mut errors = [0.0; 7];
    fox_wolfram_u(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], &[[0.001; 3]],
                  &mut moments, &mut errors)?;
    emit("fox_wolfram", &moments, &errors);
    let turns: [f64; 32] = core::array::from_fn(|j| [1.0, 0.0, -1.0, 0.0][j % 4]);
    let (value, error) = beam_tune_u(&turns, &[0.001], &mut [0.0; 32])?;
    emit("beam_tune", &[value], &[error]);
    let parameters = Langaus { location: 0.0, width: 1.0, sigma: 0.5 };
    let std_dev = Langaus { location: 0.001, width: 0.001, sigma: 0.001 };
    let (value, error) = langaus_pdf_u(1.0, parameters, std_dev)?;
    emit("langaus_pdf", &[value], &[error]);
    let (value, error) = langaus_cdf_u(1.0, parameters, std_dev)?;
    emit("langaus_cdf", &[value], &[error]);
    let (values, deviations) = apply_filter_u(&x, &[1.0; 4], &[0.25; 4], &[0.001])?;
    emit("apply_filter", &[values.0, values.1],
                         &[deviations.0, deviations.1]);
    let mut out = [0.0; 40];
    let mut sd = [0.0; 40];
    let mut work = vec![0.0; compound_poisson_scratch_len(40, 2)?];
    compound_poisson_u(1.0, &[0.0, 1.0], 0.0, &[0.001], &mut out, &mut sd, &mut work)?;
    emit("compound_poisson", &out, &sd);
    Ok(())
}
