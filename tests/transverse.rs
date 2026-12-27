//! Transverse momentum fixtures and analytic scaling checks.
#[cfg(test)]
mod common;
use ricemath_hep_spectral::{Error, Float, transverse_momentum};

#[cfg(test)]
fn replay<T: Float>() {
    for row in common::rows("transverse_momentum") {
        let q = T::from_f64(row.args[1].parse().unwrap());
        let got = transverse_momentum(
            |b: T| {
                let b = b.to_f64();
                T::from_f64(if row.args[0] == "gauss" {
                    libm::exp(-b * b / 2.0)
                } else {
                    1.0 / ((1.0 + b * b) * libm::sqrt(1.0 + b * b))
                })
            },
            q,
            T::from_f64(0.001),
            4096,
        );
        if !row.error.is_empty() {
            assert_eq!(common::kind(&got.unwrap_err()), row.error);
            continue;
        }
        let got = got.unwrap();
        let want: f64 = row.value.parse().unwrap();
        let scale: f64 = row.scale.parse().unwrap();
        let limit = (512.0 * T::EPSILON.to_f64()).max(1e-10) * scale;
        assert!(
            (got.value.to_f64() - want).abs() <= limit,
            "{} {q}: {got:?} {want}",
            row.args[0]
        );
        assert!(got.error.is_finite() && got.error >= T::ZERO);
        assert!((got.value.to_f64() - want).abs() <= got.error.to_f64() + limit);
    }
}

#[test]
fn fixtures_in_both_precisions() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn other_scales_and_term_counts() {
    for (a, q, terms) in [(0.7_f64, 0.3_f64, 2048), (1.9, 2.3, 3072), (0.3, 0.9, 4096)] {
        let got = transverse_momentum(|b| libm::exp(-a * b * b / 2.0), q, 0.001, terms).unwrap();
        let want = libm::exp(-q * q / (2.0 * a)) / a;
        assert!((got.value - want).abs() < 1e-9, "{got:?} {want}");
        let scaled =
            transverse_momentum(|b| -3.0 * libm::exp(-a * b * b / 2.0), q, 0.001, terms).unwrap();
        assert!((scaled.value + 3.0 * got.value).abs() < 1e-12);
    }
}

#[cfg(test)]
fn named(result: Result<ricemath_hep_spectral::Inverted<f64>, Error>) -> &'static str {
    match result {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
        other => panic!("{other:?}"),
    }
}

#[test]
fn invalid_arguments_and_extremes_do_not_panic() {
    for x in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(named(transverse_momentum(|b| b, x, 0.01, 32)), "q");
        assert_eq!(named(transverse_momentum(|b| b, 1.0, x, 32)), "step");
    }
    assert_eq!(named(transverse_momentum(|b| b, 1.0, 0.01, 0)), "terms");
    assert_eq!(named(transverse_momentum(|_| f64::NAN, 1.0, 0.01, 32)), "f");
    for (q, h) in [
        (f64::MIN_POSITIVE, 0.01),
        (f64::MAX, 0.01),
        (1.0, f64::MAX),
        (1.0, f64::MIN_POSITIVE),
    ] {
        let result = transverse_momentum(|b| libm::exp(-b), q, h, 16);
        if let Ok(got) = result {
            assert!(got.value.is_finite() && got.error.is_finite());
        }
    }
}
