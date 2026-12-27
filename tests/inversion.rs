//! `density_at` and `distribution_at` against the fixtures and the closed forms.

#[cfg(test)]
mod common;

use ricemath_hep_spectral::{Error, Float, InversionLimits, density_at, distribution_at};

/// The characteristic function of a law, as a pair (real, imaginary).
#[cfg(test)]
fn phi<T: Float>(name: &str, t: T) -> (T, T) {
    let t = t.to_f64();
    let (re, im) = match name {
        "normal" => (libm::exp(-0.5 * t * t), 0.0),
        "cauchy" => (libm::exp(-t), 0.0),
        "laplace" => (1.0 / (1.0 + t * t), 0.0),
        // (1 - i t)^-3 = (1 + i t)^3 / (1 + t^2)^3
        _ => {
            let d = (1.0 + t * t).powi(3);
            ((1.0 - 3.0 * t * t) / d, (3.0 * t - t * t * t) / d)
        }
    };
    (T::from_f64(re), T::from_f64(im))
}

/// The limit of the tail for a law (f64).
#[cfg(test)]
fn tolerance(name: &str) -> f64 {
    if name == "normal" || name == "cauchy" {
        1e-10
    } else {
        1e-7
    }
}

#[cfg(test)]
fn limits<T: Float>(name: &str) -> InversionLimits<T> {
    let floor = 16.0 * T::EPSILON.to_f64();
    InversionLimits {
        tolerance: T::from_f64(tolerance(name).max(floor)),
        t_max: T::from_f64(1e8),
        max_panels: 200_000,
    }
}

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("characteristic_inversion") {
        let name = r.args[0];
        let x = T::from_f64(r.args[1].parse().unwrap());
        if !r.error.is_empty() {
            let lim = limits::<T>(name);
            assert_eq!(
                common::kind(&density_at(|t| phi(name, t), x, &lim).unwrap_err()),
                r.error
            );
            assert_eq!(
                common::kind(&distribution_at(|t| phi(name, t), x, &lim).unwrap_err()),
                r.error
            );
            continue;
        }
        let expected: Vec<f64> = common::list(r.value);
        let scale: f64 = r.scale.parse().unwrap();
        let limit = tolerance(name).max(256.0 * T::EPSILON.to_f64()) * scale;
        let lim = limits::<T>(name);
        let d = density_at(|t| phi(name, t), x, &lim).unwrap();
        let c = distribution_at(|t| phi(name, t), x, &lim).unwrap();
        for (got, want) in [(d, expected[0]), (c, expected[1])] {
            let diff = (got.value.to_f64() - want).abs();
            assert!(diff <= limit, "{name} {x}: {} {want}", got.value);
            assert!(got.error.to_f64() >= 0.0 && got.error.is_finite());
        }
    }
}

#[test]
fn inversion_replays_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

/// Density and distribution from the closed form.
#[cfg(test)]
fn truth(name: &str, x: f64) -> (f64, f64) {
    let pi = core::f64::consts::PI;
    match name {
        "normal" => (
            libm::exp(-0.5 * x * x) / libm::sqrt(2.0 * pi),
            0.5 * libm::erfc(-x / libm::sqrt(2.0)),
        ),
        "cauchy" => (1.0 / (pi * (1.0 + x * x)), libm::atan(x) / pi + 0.5),
        "laplace" => {
            let side = 0.5 * libm::exp(-x.abs());
            (side, if x < 0.0 { side } else { 1.0 - side })
        }
        _ => {
            let u = x.max(0.0);
            (
                0.5 * u * u * libm::exp(-u),
                1.0 - libm::exp(-u) * (1.0 + u + 0.5 * u * u),
            )
        }
    }
}

#[test]
fn the_error_value_is_not_below_the_true_error() {
    let xs = [-7.5, -3.0, -1.0, -0.25, 0.0, 0.01, 0.3, 1.0, 2.5, 6.0, 12.0];
    for name in ["normal", "cauchy", "gamma3", "laplace"] {
        let lim = limits::<f64>(name);
        for x in xs {
            let (td, tc) = truth(name, x);
            let d = density_at(|t| phi(name, t), x, &lim).unwrap();
            let c = distribution_at(|t| phi(name, t), x, &lim).unwrap();
            assert!((d.value - td).abs() <= d.error, "{name} density {x}");
            assert!((c.value - tc).abs() <= c.error, "{name} cdf {x}");
            assert!(d.error <= 1e-5 && c.error <= 1e-5, "{name} {x} {d:?} {c:?}");
        }
    }
}

#[test]
fn a_hard_limit_still_gives_an_error_value() {
    let lim = InversionLimits {
        tolerance: 1e-10,
        t_max: 1e8,
        max_panels: 3,
    };
    let r = density_at(|t| phi("laplace", t), 0.5, &lim).unwrap();
    assert!((r.value - truth("laplace", 0.5).0).abs() <= r.error);
    assert!(r.error > 1e-6);
}

#[test]
fn bad_inputs_name_the_argument() {
    let good = limits::<f64>("normal");
    let f = |t: f64| phi("normal", t);
    let name = |e: Error| match e {
        Error::InvalidInput { name, .. } => name,
        _ => "other",
    };
    let bad = |g: InversionLimits<f64>| g;
    let cases = [
        (f64::NAN, good, "x"),
        (f64::INFINITY, good, "x"),
        (
            0.0,
            bad(InversionLimits {
                tolerance: 0.0,
                ..good
            }),
            "limits",
        ),
        (
            0.0,
            bad(InversionLimits {
                tolerance: f64::NAN,
                ..good
            }),
            "limits",
        ),
        (
            0.0,
            bad(InversionLimits {
                t_max: -1.0,
                ..good
            }),
            "limits",
        ),
        (
            0.0,
            bad(InversionLimits {
                t_max: f64::INFINITY,
                ..good
            }),
            "limits",
        ),
        (
            0.0,
            bad(InversionLimits {
                max_panels: 0,
                ..good
            }),
            "limits",
        ),
    ];
    for (x, lim, want) in cases {
        assert_eq!(name(density_at(f, x, &lim).unwrap_err()), want);
        assert_eq!(name(distribution_at(f, x, &lim).unwrap_err()), want);
    }
    let nan = |_: f64| (f64::NAN, 0.0);
    assert_eq!(name(density_at(nan, 0.0, &good).unwrap_err()), "phi");
    assert_eq!(name(distribution_at(nan, 0.0, &good).unwrap_err()), "phi");
}

#[test]
fn extreme_arguments_do_not_panic() {
    let lim = InversionLimits {
        tolerance: 1e-6,
        t_max: 50.0,
        max_panels: 500,
    };
    for x in [1e300, -1e300, 1e-300, 1e15] {
        let _ = density_at(|t: f64| phi("normal", t), x, &lim);
        let _ = distribution_at(|t: f64| phi("cauchy", t), x, &lim);
    }
    let _ = density_at(
        |t: f32| phi("normal", t),
        1e30_f32,
        &InversionLimits {
            tolerance: 1e-4_f32,
            t_max: 10.0,
            max_panels: 100,
        },
    );
}
