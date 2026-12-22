//! Landau with Gaussian resolution: fixtures and independent properties.

#[cfg(test)]
mod common;

use ricemath_hep_spectral::{
    Error, Float, Langaus, langaus_cdf, langaus_cdf_u, langaus_mode, langaus_pdf, langaus_pdf_u,
};

#[cfg(test)]
fn replay<T: Float>() {
    for row in common::rows("langaus") {
        let x = T::from_f64(row.args[0].parse().unwrap());
        let sigma = T::from_f64(row.args[1].parse().unwrap());
        let p = Langaus {
            location: T::ZERO,
            width: T::ONE,
            sigma,
        };
        let expected: Vec<f64> = common::list(row.value);
        let limit = 256.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
        for (got, want) in [langaus_pdf(x, p).unwrap(), langaus_cdf(x, p).unwrap()]
            .into_iter()
            .zip(expected)
        {
            assert!(
                (got.to_f64() - want).abs() <= limit,
                "{x} {sigma}: {got} {want}"
            );
        }
    }
}

#[test]
fn langaus_replays_every_fixture_in_both_precisions() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn distribution_derivative_is_density_and_scales() {
    for sigma in [0.0, 0.03, 0.7, 3.5, 20.0] {
        for z in [-7.0_f64, -2.3, 0.4, 7.0, 30.0, 100.0, 1000.0] {
            let p = Langaus {
                location: 1.7,
                width: 2.3,
                sigma: sigma * 2.3,
            };
            let x = p.location + p.width * z;
            let h = 0.0001 * (1.0 + z.abs());
            let pdf = langaus_pdf(x, p).unwrap();
            let derivative =
                (langaus_cdf(x + h, p).unwrap() - langaus_cdf(x - h, p).unwrap()) / (2.0 * h);
            assert!(
                (derivative - pdf).abs() < 2e-8 * pdf + 2e-11,
                "{z} {sigma}: {derivative} {pdf}"
            );
            let standard = Langaus {
                location: 0.0,
                width: 1.0,
                sigma,
            };
            assert!((pdf * p.width - langaus_pdf(z, standard).unwrap()).abs() < 1e-13);
            let cdf = langaus_cdf(x, p).unwrap();
            assert!((0.0..=1.0).contains(&cdf));
            assert!(pdf >= 0.0);
        }
    }
}

#[test]
fn mode_is_a_maximum_and_location_is_not_the_mode() {
    for sigma in [0.0, 0.5, 2.0, 10.0] {
        let p = Langaus {
            location: 3.0,
            width: 2.0,
            sigma,
        };
        let mode = langaus_mode(p).unwrap();
        let peak = langaus_pdf(mode, p).unwrap();
        assert!(peak > langaus_pdf(mode - 0.01, p).unwrap());
        assert!(peak > langaus_pdf(mode + 0.01, p).unwrap());
        if sigma == 0.0 {
            assert!(mode < p.location);
        }
    }
}

#[cfg(test)]
fn error_name<T>(result: Result<T, Error>) -> &'static str {
    match result.err().unwrap() {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        other => panic!("{other:?}"),
    }
}

#[test]
fn invalid_inputs_name_the_argument() {
    let p = Langaus {
        location: 0.0,
        width: 1.0,
        sigma: 0.5,
    };
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(error_name(langaus_pdf(bad, p)), "x");
        assert_eq!(error_name(langaus_cdf(bad, p)), "x");
    }
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        for sd in [
            Langaus { location: bad, ..p },
            Langaus { width: bad, ..p },
            Langaus { sigma: bad, ..p },
        ] {
            assert_eq!(error_name(langaus_pdf_u(0.0, p, sd)), "std_dev");
            assert_eq!(error_name(langaus_cdf_u(0.0, p, sd)), "std_dev");
        }
        assert_eq!(
            error_name(langaus_pdf(0.0, Langaus { width: bad, ..p })),
            "width"
        );
        assert_eq!(
            error_name(langaus_cdf(0.0, Langaus { sigma: bad, ..p })),
            "sigma"
        );
    }
    assert_eq!(
        error_name(langaus_pdf(0.0, Langaus { width: 0.0, ..p })),
        "width"
    );
    assert_eq!(
        error_name(langaus_mode(Langaus {
            location: f64::NAN,
            ..p
        })),
        "location"
    );
}

#[cfg(test)]
fn uniform(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    (f64::from(u32::try_from(*seed >> 32).unwrap()) + 0.5) / 4_294_967_296.0
}

#[test]
fn uncertainty_matches_fixed_seed_scatter_and_value_bits() {
    let p = Langaus {
        location: 0.3_f64,
        width: 1.4,
        sigma: 0.8,
    };
    let sd = Langaus {
        location: 0.002,
        width: 0.001,
        sigma: 0.003,
    };
    let zero = Langaus {
        location: 0.0,
        width: 0.0,
        sigma: 0.0,
    };
    for x in [-1.0, 2.0, 20.0] {
        let plain = [langaus_pdf(x, p).unwrap(), langaus_cdf(x, p).unwrap()];
        let measured = [
            langaus_pdf_u(x, p, sd).unwrap(),
            langaus_cdf_u(x, p, sd).unwrap(),
        ];
        let exact = [
            langaus_pdf_u(x, p, zero).unwrap(),
            langaus_cdf_u(x, p, zero).unwrap(),
        ];
        for i in 0..2 {
            assert_eq!(measured[i].0.to_bits(), plain[i].to_bits());
            assert_eq!(exact[i].0.to_bits(), plain[i].to_bits());
            assert_eq!(exact[i].1, 0.0);
        }
        let mut seed = 97;
        let mut sum = [0.0; 2];
        let mut squares = [0.0; 2];
        let n = 600;
        for _ in 0..n {
            let mut noise = || (2.0 * uniform(&mut seed) - 1.0) * 3.0_f64.sqrt();
            let draw = Langaus {
                location: p.location + sd.location * noise(),
                width: p.width + sd.width * noise(),
                sigma: p.sigma + sd.sigma * noise(),
            };
            let values = [langaus_pdf(x, draw).unwrap(), langaus_cdf(x, draw).unwrap()];
            for i in 0..2 {
                let delta = values[i] - plain[i];
                sum[i] += delta;
                squares[i] += delta * delta;
            }
        }
        for i in 0..2 {
            let count = f64::from(n);
            let scatter = ((squares[i] - sum[i] * sum[i] / count) / (count - 1.0)).sqrt();
            assert!(
                (scatter / measured[i].1 - 1.0).abs() < 0.12,
                "{x} {i}: {scatter} {:?}",
                measured[i]
            );
        }
    }
}
