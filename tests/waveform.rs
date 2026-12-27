//! Circular waveform filters and exact independent sample errors.
#[cfg(test)]
mod common;

use ricemath_hep_spectral::{Error, Float, wiener_deconvolve, wiener_deconvolve_u};

#[cfg(test)]
fn replay<T: Float>() {
    for row in common::rows("wiener_deconvolve") {
        let args: Vec<Vec<T>> = row
            .args
            .iter()
            .map(|s| {
                common::list::<f64>(s)
                    .into_iter()
                    .map(T::from_f64)
                    .collect()
            })
            .collect();
        if !row.error.is_empty() {
            let n = args[0].len();
            let mut out = vec![T::ZERO; n];
            let mut scratch = vec![T::ZERO; 6 * n];
            let got = wiener_deconvolve(
                &args[0],
                &args[1],
                &args[2],
                &args[3],
                &mut out,
                &mut scratch,
            );
            assert_eq!(common::kind(&got.unwrap_err()), row.error);
            continue;
        }
        let expected = common::list::<f64>(row.value);
        let n = expected.len();
        let mut out = vec![T::ZERO; n];
        wiener_deconvolve(
            &args[0],
            &args[1],
            &args[2],
            &args[3],
            &mut out,
            &mut vec![T::ZERO; 6 * n],
        )
        .unwrap();
        let limit = 256.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
        for (a, b) in out.iter().zip(expected) {
            assert!((a.to_f64() - b).abs() <= limit, "{a} {b}");
        }
    }
}

#[test]
fn waveform_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn identity_response_at_other_sizes() {
    for n in [1, 2, 4, 6, 11, 16, 19, 32] {
        let data: Vec<f64> = (0..n)
            .map(|i| f64::from(i32::try_from(i).unwrap()).sin())
            .collect();
        let mut response = vec![0.0; n];
        response[0] = 1.0;
        let mut out = vec![0.0; n];
        wiener_deconvolve(
            &data,
            &response,
            &vec![0.0; n],
            &vec![1.0; n],
            &mut out,
            &mut vec![0.0; 6 * n],
        )
        .unwrap();
        for (a, b) in out.iter().zip(&data) {
            assert!((a - b).abs() < 1e-12);
        }
    }
}

#[test]
fn waveform_uncertainties_are_exact_and_values_keep_bits() {
    for n in [1, 4, 7, 16] {
        let data: Vec<f64> = (0..n)
            .map(|i| f64::from(i32::try_from(i).unwrap()) / 3.0)
            .collect();
        let response: Vec<f64> = (0..n)
            .map(|i| (-f64::from(i32::try_from(i).unwrap())).exp())
            .collect();
        let noise = vec![0.2; n];
        let signal = vec![1.0; n];
        let mut scratch = vec![0.0; 6 * n];
        let mut plain = vec![0.0; n];
        let mut out = plain.clone();
        let mut sd = plain.clone();
        wiener_deconvolve(&data, &response, &noise, &signal, &mut plain, &mut scratch).unwrap();
        for std_dev in [
            vec![0.0],
            vec![0.3],
            data.iter().map(|x| 0.1 + x.abs() / 10.0).collect(),
        ] {
            wiener_deconvolve_u(
                &data,
                &response,
                &noise,
                &signal,
                &std_dev,
                &mut out,
                &mut sd,
                &mut scratch,
            )
            .unwrap();
            assert!(
                out.iter()
                    .zip(&plain)
                    .all(|(a, b)| a.to_bits() == b.to_bits())
            );
            let mut variance = vec![0.0; n];
            for j in 0..n {
                let mut basis = vec![0.0; n];
                basis[j] = 1.0;
                wiener_deconvolve(&basis, &response, &noise, &signal, &mut out, &mut scratch)
                    .unwrap();
                for (v, a) in variance.iter_mut().zip(&out) {
                    *v += (a * std_dev[j % std_dev.len()]).powi(2);
                }
            }
            for (s, v) in sd.iter().zip(variance) {
                assert!((s * s - v).abs() < 1e-12);
            }
            if std_dev == [0.0] {
                assert!(sd.iter().all(|s| *s == 0.0));
            }
        }
    }
}

#[cfg(test)]
fn name(e: Error) -> &'static str {
    match e {
        Error::Length { name, .. } | Error::InvalidInput { name, .. } => name,
        _ => "other",
    }
}

#[test]
fn waveform_errors_name_arguments() {
    let mut out = [9.0; 2];
    let mut scratch = [0.0; 12];
    for (data, response, noise, signal, want) in [
        (
            &[][..],
            &[1.0, 0.0][..],
            &[0.0, 0.0][..],
            &[1.0, 1.0][..],
            "data",
        ),
        (
            &[f64::NAN, 0.0],
            &[1.0, 0.0],
            &[0.0, 0.0],
            &[1.0, 1.0],
            "data",
        ),
        (&[1.0, 0.0], &[1.0], &[0.0, 0.0], &[1.0, 1.0], "response"),
        (
            &[1.0, 0.0],
            &[f64::INFINITY, 0.0],
            &[0.0, 0.0],
            &[1.0, 1.0],
            "response",
        ),
        (
            &[1.0, 0.0],
            &[1.0, 0.0],
            &[-1.0, 0.0],
            &[1.0, 1.0],
            "noise_power",
        ),
        (
            &[1.0, 0.0],
            &[1.0, 0.0],
            &[0.0, 0.0],
            &[0.0, 1.0],
            "signal_power",
        ),
        (
            &[1.0, 0.0],
            &[0.0, 0.0],
            &[0.0, 0.0],
            &[1.0, 1.0],
            "response",
        ),
    ] {
        assert_eq!(
            name(
                wiener_deconvolve(data, response, noise, signal, &mut out, &mut scratch)
                    .unwrap_err()
            ),
            want
        );
        assert_eq!(out, [9.0; 2]);
    }
}

#[test]
fn waveform_std_dev_errors() {
    let mut out = [9.0; 2];
    let mut scratch = [0.0; 12];
    for s in [
        vec![],
        vec![0.1; 3],
        vec![-1.0],
        vec![f64::NAN],
        vec![f64::INFINITY],
    ] {
        assert_eq!(
            name(
                wiener_deconvolve_u(
                    &[1.0, 0.0],
                    &[1.0, 0.0],
                    &[0.0; 2],
                    &[1.0; 2],
                    &s,
                    &mut out,
                    &mut [0.0; 2],
                    &mut scratch
                )
                .unwrap_err()
            ),
            "std_dev"
        );
    }
}

#[test]
fn waveform_buffer_errors() {
    let mut out = [9.0; 2];
    let mut scratch = [0.0; 12];
    assert_eq!(
        name(
            wiener_deconvolve(
                &[1.0; 2],
                &[1.0, 0.0],
                &[0.0; 2],
                &[1.0; 2],
                &mut [],
                &mut scratch
            )
            .unwrap_err()
        ),
        "out"
    );
    assert_eq!(
        name(
            wiener_deconvolve(
                &[1.0; 2],
                &[1.0, 0.0],
                &[0.0; 2],
                &[1.0; 2],
                &mut out,
                &mut []
            )
            .unwrap_err()
        ),
        "scratch"
    );
    assert_eq!(
        name(
            wiener_deconvolve_u(
                &[1.0; 2],
                &[1.0, 0.0],
                &[0.0; 2],
                &[1.0; 2],
                &[0.0],
                &mut out,
                &mut [],
                &mut scratch
            )
            .unwrap_err()
        ),
        "out_std_dev"
    );
}

#[test]
fn waveform_truncated_and_nonfinite_spectra_do_not_panic() {
    for len in [0, 1, 3] {
        let power = vec![1.0; len];
        let mut out = [9.0; 2];
        assert_eq!(
            name(
                wiener_deconvolve(
                    &[1.0; 2],
                    &[1.0, 0.0],
                    &power,
                    &[1.0; 2],
                    &mut out,
                    &mut [0.0; 12]
                )
                .unwrap_err()
            ),
            "noise_power"
        );
        assert_eq!(
            name(
                wiener_deconvolve(
                    &[1.0; 2],
                    &[1.0, 0.0],
                    &[0.0; 2],
                    &power,
                    &mut out,
                    &mut [0.0; 12]
                )
                .unwrap_err()
            ),
            "signal_power"
        );
        assert_eq!(out, [9.0; 2]);
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut out = [9.0; 2];
        assert_eq!(
            name(
                wiener_deconvolve(
                    &[1.0; 2],
                    &[1.0, 0.0],
                    &[value, 0.0],
                    &[1.0; 2],
                    &mut out,
                    &mut [0.0; 12]
                )
                .unwrap_err()
            ),
            "noise_power"
        );
        assert_eq!(
            name(
                wiener_deconvolve(
                    &[1.0; 2],
                    &[1.0, 0.0],
                    &[0.0; 2],
                    &[value, 1.0],
                    &mut out,
                    &mut [0.0; 12]
                )
                .unwrap_err()
            ),
            "signal_power"
        );
    }
}

#[test]
fn asymmetric_spectrum_uses_real_filter_uncertainty() {
    let data = [1.0_f64, 2.0, 3.0];
    let response = [1.0, 0.2, 0.1];
    let noise = [0.1, 0.3, 0.6];
    let signal = [1.0; 3];
    let sd = [0.2, 0.3, 0.1];
    let mut out = [0.0; 3];
    let mut uncertainty = [0.0; 3];
    let mut scratch = [0.0; 18];
    wiener_deconvolve_u(
        &data,
        &response,
        &noise,
        &signal,
        &sd,
        &mut out,
        &mut uncertainty,
        &mut scratch,
    )
    .unwrap();
    let mut variance = [0.0; 3];
    for j in 0..3 {
        let mut basis = [0.0; 3];
        basis[j] = 1.0;
        wiener_deconvolve(&basis, &response, &noise, &signal, &mut out, &mut scratch).unwrap();
        for k in 0..3 {
            variance[k] += (out[k] * sd[j]).powi(2);
        }
    }
    for k in 0..3 {
        assert!((uncertainty[k].powi(2) - variance[k]).abs() < 1e-14);
    }
}
