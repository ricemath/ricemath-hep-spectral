//! Constrained pulse filters and their variances.
#[cfg(test)]
mod common;
use ricemath_hep_spectral::{Error, Float, apply_filter, apply_filter_u, optimal_filter};

#[cfg(test)]
fn replay<T: Float>() {
    for row in common::rows("optimal_filter") {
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
        let n = args[0].len();
        let mut a = vec![T::ZERO; n];
        let mut b = a.clone();
        let variances = optimal_filter(
            &args[0],
            &args[1],
            &args[2],
            &mut a,
            &mut b,
            &mut vec![T::ZERO; n * n + 2 * n],
        );
        if !row.error.is_empty() {
            assert_eq!(common::kind(&variances.unwrap_err()), row.error);
            continue;
        }
        let variances = variances.unwrap();
        let limit = 512.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
        for (got, want) in a.iter().chain(&b).zip(common::list::<f64>(row.value)) {
            assert!((got.to_f64() - want).abs() < limit, "{got} {want}");
        }
        for (weights, var) in [(&a, variances.0), (&b, variances.1)] {
            let mut direct = T::ZERO;
            for i in 0..n {
                for j in 0..n {
                    direct = direct + weights[i] * args[2][i * n + j] * weights[j];
                }
            }
            assert!((direct.to_f64() - var.to_f64()).abs() < limit);
        }
    }
}
#[test]
fn pulse_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn shifted_pulse_and_minimum_variance_at_other_sizes() {
    for n in [2, 4, 6, 8, 13] {
        let p: Vec<f64> = (0..n)
            .map(|i| 1.0 + f64::from(i32::try_from(i).unwrap()))
            .collect();
        let s: Vec<f64> = (0..n)
            .map(|i| if i % 2 == 0 { 1.0 } else { -1.0 })
            .collect();
        let mut c = vec![0.0; n * n];
        for i in 0..n {
            c[i * n + i] = 1.0;
        }
        let mut a = vec![0.0; n];
        let mut b = a.clone();
        let (va, vb) =
            optimal_filter(&p, &s, &c, &mut a, &mut b, &mut vec![0.0; n * n + 2 * n]).unwrap();
        for amplitude in [-2.0, 0.0, 3.0] {
            for time in [-0.01, 0.0, 0.02] {
                let samples: Vec<f64> = p
                    .iter()
                    .zip(&s)
                    .map(|(p, s)| amplitude * (p - time * s))
                    .collect();
                let (x, y) = apply_filter(&samples, &a, &b).unwrap();
                assert!((x - amplitude).abs() < 1e-12);
                assert!((y - amplitude * time).abs() < 1e-12);
            }
        }
        // Project a perturbation off both constraints. It cannot lower either variance.
        if n > 2 {
            let mut v = vec![0.0; n];
            v[0] = 1.0;
            let vp = p[0];
            let vs = s[0];
            for i in 0..n {
                v[i] = v[i] - vp * a[i] + vs * b[i];
            }
            let ca: f64 = a.iter().zip(&v).map(|(a, v)| (a + v).powi(2)).sum();
            let cb: f64 = b.iter().zip(&v).map(|(b, v)| (b + v).powi(2)).sum();
            assert!(ca >= va - 1e-12 && cb >= vb - 1e-12);
        }
    }
}

#[test]
fn apply_uncertainty_direct_sum_and_bits() {
    let x = [2.0_f64, -3.0, 1.0];
    let a = [0.2, 0.3, 0.5];
    let b = [-1.0, 2.0, 0.0];
    let plain = apply_filter(&x, &a, &b).unwrap();
    for sd in [vec![0.0], vec![0.2], vec![0.1, 0.2, 0.3]] {
        let (value, uncertainty) = apply_filter_u(&x, &a, &b, &sd).unwrap();
        assert_eq!(plain.0.to_bits(), value.0.to_bits());
        assert_eq!(plain.1.to_bits(), value.1.to_bits());
        for (weights, got) in [(&a, uncertainty.0), (&b, uncertainty.1)] {
            let want: f64 = weights
                .iter()
                .enumerate()
                .map(|(i, w)| (w * sd[i % sd.len()]).powi(2))
                .sum();
            assert!((got * got - want).abs() < 1e-14);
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
fn pulse_errors_name_arguments() {
    let mut a = [0.0; 2];
    let mut b = a;
    let mut work = [0.0; 8];
    for (p, s, c, want) in [
        (&[][..], &[0.0, 1.0][..], &[1.0, 0.0, 0.0, 1.0][..], "pulse"),
        (&[1.0, 0.0], &[1.0], &[1.0, 0.0, 0.0, 1.0], "slope"),
        (
            &[f64::NAN, 0.0],
            &[0.0, 1.0],
            &[1.0, 0.0, 0.0, 1.0],
            "pulse",
        ),
        (
            &[1.0, 0.0],
            &[0.0, 1.0],
            &[1.0, 1.0, 0.0, 1.0],
            "covariance",
        ),
        (
            &[1.0, 0.0],
            &[0.0, 1.0],
            &[-1.0, 0.0, 0.0, 1.0],
            "covariance",
        ),
        (&[1.0, 0.0], &[2.0, 0.0], &[1.0, 0.0, 0.0, 1.0], "slope"),
    ] {
        assert_eq!(
            name(optimal_filter(p, s, c, &mut a, &mut b, &mut work).unwrap_err()),
            want
        );
    }
}

#[test]
fn pulse_buffer_errors() {
    let mut a = [0.0; 2];
    let mut b = a;
    let mut work = [0.0; 8];
    assert_eq!(
        name(
            optimal_filter(
                &[1.0, 0.0],
                &[0.0, 1.0],
                &[1.0, 0.0, 0.0, 1.0],
                &mut [],
                &mut b,
                &mut work
            )
            .unwrap_err()
        ),
        "amplitude_weights"
    );
    assert_eq!(
        name(
            optimal_filter(
                &[1.0, 0.0],
                &[0.0, 1.0],
                &[1.0, 0.0, 0.0, 1.0],
                &mut a,
                &mut [],
                &mut work
            )
            .unwrap_err()
        ),
        "time_weights"
    );
    assert_eq!(
        name(
            optimal_filter(
                &[1.0, 0.0],
                &[0.0, 1.0],
                &[1.0, 0.0, 0.0, 1.0],
                &mut a,
                &mut b,
                &mut []
            )
            .unwrap_err()
        ),
        "work"
    );
}

#[test]
fn apply_filter_input_errors() {
    let a = [0.0; 2];
    let b = a;
    assert_eq!(
        name(apply_filter(&[1.0], &[], &[1.0]).unwrap_err()),
        "amplitude_weights"
    );
    assert_eq!(
        name(apply_filter(&[1.0], &[1.0], &[]).unwrap_err()),
        "time_weights"
    );
    assert_eq!(
        name(apply_filter(&[f64::NAN], &[1.0], &[1.0]).unwrap_err()),
        "samples"
    );
    for sd in [
        vec![],
        vec![0.0; 3],
        vec![-0.1],
        vec![f64::NAN],
        vec![f64::INFINITY],
    ] {
        assert_eq!(
            name(apply_filter_u(&[1.0; 2], &a, &b, &sd).unwrap_err()),
            "std_dev"
        );
    }
}

#[test]
fn real_pulse_shift_error_is_second_order() {
    for n in [4, 9, 12] {
        let x: Vec<f64> = (0..n)
            .map(|i| (f64::from(i) - f64::from(n) / 2.0) * 0.4)
            .collect();
        let p: Vec<f64> = x.iter().map(|x| (-x * x / 2.0).exp()).collect();
        let s: Vec<f64> = x.iter().zip(&p).map(|(x, p)| -x * p).collect();
        let covariance: Vec<f64> = (0..n * n)
            .map(|i| if i / n == i % n { 1.0 } else { 0.1 })
            .collect();
        let mut a = vec![0.0; p.len()];
        let mut b = a.clone();
        optimal_filter(
            &p,
            &s,
            &covariance,
            &mut a,
            &mut b,
            &mut vec![0.0; p.len() * p.len() + 2 * p.len()],
        )
        .unwrap();
        let mut previous = None;
        for time in [0.02, 0.01, 0.005] {
            let samples: Vec<f64> = x
                .iter()
                .map(|x| 3.0 * (-(x - time).powi(2) / 2.0).exp())
                .collect();
            let (amp, t) = apply_filter(&samples, &a, &b).unwrap();
            let error = (amp - 3.0).abs() + (t - 3.0 * time).abs();
            assert!(error < 10.0 * time * time);
            if let Some(before) = previous {
                assert!(error < 0.3 * before);
            }
            previous = Some(error);
        }
    }
}

#[test]
fn pulse_truncated_and_nonfinite_arguments_do_not_panic() {
    let p = [1.0, 0.0];
    let s = [0.0, 1.0];
    let c = [1.0, 0.0, 0.0, 1.0];
    for len in 0..4 {
        let mut a = [9.0; 3];
        let mut b = a;
        let mut cov = c.to_vec();
        cov.resize(len, 0.0);
        assert_eq!(
            name(optimal_filter(&p, &s, &cov, &mut a, &mut b, &mut [0.0; 8]).unwrap_err()),
            "covariance"
        );
        assert_eq!(a, [9.0; 3]);
        assert_eq!(b, [9.0; 3]);
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut a = [9.0; 2];
        let mut b = a;
        assert_eq!(
            name(optimal_filter(&p, &[value, 1.0], &c, &mut a, &mut b, &mut [0.0; 8]).unwrap_err()),
            "slope"
        );
        assert_eq!(
            name(
                optimal_filter(
                    &p,
                    &s,
                    &[value, 0.0, 0.0, 1.0],
                    &mut a,
                    &mut b,
                    &mut [0.0; 8]
                )
                .unwrap_err()
            ),
            "covariance"
        );
        assert_eq!(
            name(apply_filter(&p, &[value, 0.0], &s).unwrap_err()),
            "amplitude_weights"
        );
        assert_eq!(
            name(apply_filter(&p, &s, &[value, 0.0]).unwrap_err()),
            "time_weights"
        );
    }
    assert_eq!(
        name(apply_filter::<f64>(&[], &[], &[]).unwrap_err()),
        "samples"
    );
}
