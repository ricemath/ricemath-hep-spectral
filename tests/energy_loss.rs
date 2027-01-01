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
        if !row.error.is_empty() {
            for result in [langaus_pdf(x, p), langaus_cdf(x, p)] {
                assert_eq!(common::kind(&result.unwrap_err()), row.error);
            }
            continue;
        }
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

#[cfg(test)]
fn laplace_tail(x: f64, sigma: f64, n: u32) -> (f64, f64) {
    // Independent contour: t = -i*u, u = y^4/x. The finite cutoff is safe
    // here because x >= 20 and sigma <= 2; its exponent is below -70.
    let end = 3.0;
    let h = end / f64::from(n);
    let mut pdf = 0.0;
    let mut survival = 0.0;
    for k in 1..=n {
        let y = f64::from(k) * h;
        let u = y.powi(4) / x;
        let jacobian = 4.0 * y.powi(3) / x;
        let weight = if k == n {
            1.0
        } else if k % 2 == 0 {
            2.0
        } else {
            4.0
        };
        let integrand = (-u * u.ln() - x * u + 0.5 * (sigma * u).powi(2)).exp()
            * (core::f64::consts::PI * u).sin()
            * jacobian;
        pdf += weight * integrand;
        survival += weight * integrand / u;
    }
    let factor = h / (3.0 * core::f64::consts::PI);
    (pdf * factor, 1.0 - survival * factor)
}

#[test]
fn tail_accuracy_through_one_thousand() {
    let mut maximum: f64 = 0.0;
    for x in [20.0, 50.0, 100.0, 300.0, 1000.0] {
        for sigma in [0.0, 0.5, 2.0] {
            let p = Langaus {
                location: 0.0,
                width: 1.0,
                sigma,
            };
            let reference = laplace_tail(x, sigma, 8192);
            let refined = laplace_tail(x, sigma, 16384);
            assert!((reference.0 / refined.0 - 1.0).abs() < 1e-12);
            let pdf = langaus_pdf(x, p).unwrap();
            let error = (pdf / refined.0 - 1.0).abs();
            maximum = maximum.max(error);
            // Enforce the measured density limit stated in spec/langaus.yaml.
            // This separate contour check must not accept a wider f64 budget.
            assert!(error < 7e-14, "{x} {sigma}: {pdf} {} {error}", refined.0);
            assert!((langaus_cdf(x, p).unwrap() - refined.1).abs() < 2e-13);
            let narrow = Langaus {
                location: 0.0_f32,
                width: 1.0,
                sigma: f32::from_f64(sigma),
            };
            assert!(
                (f64::from(langaus_pdf(f32::from_f64(x), narrow).unwrap()) / refined.0 - 1.0).abs()
                    < 4.0 * f64::from(f32::EPSILON)
            );
        }
    }
    println!("maximum relative density error, standard x=20..1000: {maximum:e}");
}

#[test]
fn report_density_timing_against_laplace_integration() {
    let p = Langaus {
        location: 0.0,
        width: 1.0,
        sigma: 0.5,
    };
    let iterations = 30;
    let start = std::time::Instant::now();
    for _ in 0..iterations {
        core::hint::black_box(langaus_pdf(core::hint::black_box(100.0), p).unwrap());
    }
    let density_time = start.elapsed();
    let start = std::time::Instant::now();
    for _ in 0..iterations {
        core::hint::black_box(laplace_tail(core::hint::black_box(100.0), 0.5, 8192));
    }
    println!(
        "{iterations} calls: density {density_time:?}; Laplace integration {:?}",
        start.elapsed()
    );
}

#[test]
fn parameter_derivatives_match_separate_perturbations() {
    for x in [-2.0, 0.7, 30.0, 1000.0] {
        let p = Langaus {
            location: 0.2_f64,
            width: 1.3,
            sigma: 0.7,
        };
        for field in 0..3 {
            let mut plus = p;
            let mut minus = p;
            let mut sd = Langaus {
                location: 0.0,
                width: 0.0,
                sigma: 0.0,
            };
            let h = 1e-4;
            match field {
                0 => {
                    plus.location += h;
                    minus.location -= h;
                    sd.location = 1.0;
                }
                1 => {
                    plus.width += h;
                    minus.width -= h;
                    sd.width = 1.0;
                }
                _ => {
                    plus.sigma += h;
                    minus.sigma -= h;
                    sd.sigma = 1.0;
                }
            }
            let differences = [
                (langaus_pdf(x, plus).unwrap() - langaus_pdf(x, minus).unwrap()) / (2.0 * h),
                (langaus_cdf(x, plus).unwrap() - langaus_cdf(x, minus).unwrap()) / (2.0 * h),
            ];
            let uncertainties = [
                langaus_pdf_u(x, p, sd).unwrap().1,
                langaus_cdf_u(x, p, sd).unwrap().1,
            ];
            for (difference, uncertainty) in differences.into_iter().zip(uncertainties) {
                assert!(
                    (difference.abs() - uncertainty).abs() < 2e-8 * uncertainty + 3e-11,
                    "{x} {field}: {difference} {uncertainty}"
                );
            }
        }
    }
    let p = Langaus {
        location: 0.0_f32,
        width: 1.0,
        sigma: 0.0,
    };
    let sd = Langaus {
        location: 0.0,
        width: 0.0,
        sigma: 1.0,
    };
    let pdf = langaus_pdf_u(2.0, p, sd).unwrap();
    let cdf = langaus_cdf_u(2.0, p, sd).unwrap();
    assert_eq!(pdf.0.to_bits(), langaus_pdf(2.0, p).unwrap().to_bits());
    assert_eq!(cdf.0.to_bits(), langaus_cdf(2.0, p).unwrap().to_bits());
    assert_eq!(pdf.1, 0.0);
    assert_eq!(cdf.1, 0.0);
}

#[test]
fn extreme_finite_inputs_return_finite_values_or_overflow() {
    for x in [-f64::MAX, -100.0, 0.0, f64::MAX] {
        for width in [f64::MIN_POSITIVE, 1.0, f64::MAX] {
            for sigma in [0.0, 1.0, f64::MAX] {
                let p = Langaus {
                    location: 0.0,
                    width,
                    sigma,
                };
                for result in [langaus_pdf(x, p), langaus_cdf(x, p)] {
                    match result {
                        Ok(value) => assert!(value.is_finite() && value >= 0.0),
                        Err(error) => assert!(matches!(error, Error::Overflow { .. })),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn mode_u_has_the_plain_value_and_the_slopes_of_the_mode() {
    use ricemath_hep_spectral::langaus_mode_u;
    let p = Langaus {
        location: 1.0_f64,
        width: 0.5,
        sigma: 0.3,
    };
    let sd = Langaus {
        location: 0.02,
        width: 0.01,
        sigma: 0.015,
    };
    let (value, u) = langaus_mode_u(p, sd).unwrap();
    assert_eq!(value.to_bits(), langaus_mode(p).unwrap().to_bits());
    let d = 1e-4;
    let at = |l: f64, w: f64, s: f64| {
        langaus_mode(Langaus {
            location: l,
            width: w,
            sigma: s,
        })
        .unwrap()
    };
    let dw = (at(1.0, 0.5 + d, 0.3) - at(1.0, 0.5 - d, 0.3)) / (2.0 * d);
    let ds = (at(1.0, 0.5, 0.3 + d) - at(1.0, 0.5, 0.3 - d)) / (2.0 * d);
    let want = (0.02_f64.powi(2) + (dw * 0.01).powi(2) + (ds * 0.015).powi(2)).sqrt();
    assert!((u - want).abs() <= 1e-6 * want, "{u} {want}");
    let zero = Langaus {
        location: 0.0,
        width: 0.0,
        sigma: 0.0,
    };
    assert_eq!(langaus_mode_u(p, zero).unwrap().1, 0.0);
    let only = Langaus {
        location: 0.5,
        ..zero
    };
    assert!((langaus_mode_u(p, only).unwrap().1 - 0.5).abs() < 1e-15);
    let edge = Langaus { sigma: 0.0, ..p };
    assert!(langaus_mode_u(edge, sd).unwrap().1 > 0.0);
    let bad = Langaus { width: -1.0, ..sd };
    assert_eq!(error_name(langaus_mode_u(p, bad)), "std_dev");
}
