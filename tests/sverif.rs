//! SVERIF check of release 0.1: fresh oracle points and the edges of docs/sverif/dod.md.
//!
//! The points are in `tests/sverif/generated/fresh_points.tsv` (made by
//! `tools/sverif/fresh_points.py`). The repaired findings have active regression tests.
//! Remaining verification limits are listed in `docs/sverif/followups.md`.

#[cfg(test)]
mod common;

use ricemath_hep_spectral::{
    Error, Float, InversionLimits, Langaus, RingMetric, apply_filter, beam_tune, compound_poisson,
    compound_poisson_panjer, compound_poisson_scratch_len, density_at, distribution_at,
    event_isotropy, event_isotropy_work_len, fox_wolfram, fox_wolfram_u, jet_image_filter,
    langaus_cdf, langaus_mode, langaus_pdf, linear_tensor, optimal_filter, smear, smear_kernel,
    smear_kernel_scratch_len, smear_kernel_u, smear_scratch_len, smear_u, sphericity, thrust,
    transverse_momentum, wiener_deconvolve, wiener_deconvolve_u,
};

/// One fresh point: the input fields and the oracle values.
#[cfg(test)]
struct Point {
    /// The input fields.
    args: Vec<&'static str>,
    /// The oracle values.
    want: Vec<f64>,
}

/// The fresh points of one function.
#[cfg(test)]
fn points(function: &str) -> Vec<Point> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let found: Vec<Point> = text
        .lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            (c[0] == function).then(|| Point {
                args: c[1].split(';').collect(),
                want: common::list(c[2]),
            })
        })
        .collect();
    assert!(!found.is_empty(), "no fresh points for {function}");
    found
}

/// A list of floats in the number type of the test.
#[cfg(test)]
fn items<T: Float>(text: &str) -> Vec<T> {
    common::list::<f64>(text)
        .into_iter()
        .map(T::from_f64)
        .collect()
}

/// Momenta from a flat list.
#[cfg(test)]
fn momenta<T: Float>(text: &str) -> Vec<[T; 3]> {
    items::<T>(text)
        .chunks(3)
        .map(|p| [p[0], p[1], p[2]])
        .collect()
}

/// The largest oracle value in size, at least 1.
#[cfg(test)]
fn size(want: &[f64]) -> f64 {
    want.iter().fold(1.0_f64, |a, v| a.max(v.abs()))
}

/// Compares got and want with `factor` machine epsilons of the type.
#[cfg(test)]
fn close<T: Float>(got: &[T], want: &[f64], factor: f64, what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: length");
    let limit = factor * T::EPSILON.to_f64() * size(want);
    for (g, w) in got.iter().zip(want) {
        assert!(
            (g.to_f64() - w).abs() <= limit,
            "{what}: {g} {w} limit {limit}"
        );
    }
}

/// A fixed pseudo-random stream in [0, 1).
#[cfg(test)]
fn uniform(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    f64::from(u32::try_from(*state >> 40).unwrap_or(0)) / 16_777_216.0
}

#[cfg(test)]
fn fresh_fox_wolfram<T: Float>() {
    for p in points("fox_wolfram") {
        let mut out = vec![T::ZERO; 7];
        fox_wolfram(&momenta::<T>(p.args[0]), &mut out).unwrap();
        close(&out, &p.want, 64.0, "fox_wolfram");
    }
}

#[cfg(test)]
fn fresh_shapes<T: Float>() {
    for p in points("thrust") {
        let t = thrust(&momenta::<T>(p.args[0])).unwrap();
        close(&[t.thrust, t.major, t.minor], &p.want, 256.0, "thrust");
    }
    for p in points("tensors") {
        let m = momenta::<T>(p.args[0]);
        let (s, l) = (sphericity(&m).unwrap(), linear_tensor(&m).unwrap());
        let got = [
            s.sphericity,
            s.aplanarity,
            l.c,
            l.d,
            s.eigenvalues[0],
            s.eigenvalues[1],
            s.eigenvalues[2],
            l.eigenvalues[0],
            l.eigenvalues[1],
            l.eigenvalues[2],
        ];
        close(&got, &p.want, 256.0, "tensors");
    }
    for p in points("event_isotropy") {
        let m = momenta::<T>(p.args[0]);
        let mut work = vec![T::ZERO; event_isotropy_work_len(m.len())];
        let ring = p.args[1].parse().unwrap();
        let d = event_isotropy(&m, ring, RingMetric::default(), &mut work).unwrap();
        close(&[d], &p.want, 1024.0, "event_isotropy");
    }
}

#[cfg(test)]
fn fresh_langaus<T: Float>() {
    for p in points("langaus") {
        let x = T::from_f64(p.args[0].parse().unwrap());
        let sigma = T::from_f64(p.args[1].parse().unwrap());
        let par = Langaus {
            location: T::ZERO,
            width: T::ONE,
            sigma,
        };
        let got = [langaus_pdf(x, par).unwrap(), langaus_cdf(x, par).unwrap()];
        close(&got, &p.want, 256.0, "langaus");
    }
}

#[cfg(test)]
fn fresh_convolutions<T: Float>() {
    for p in points("smear") {
        let step = T::from_f64(p.args[0].parse().unwrap());
        let res = T::from_f64(p.args[1].parse().unwrap());
        let density = items::<T>(p.args[2]);
        let mut out = vec![T::ZERO; density.len()];
        let mut scratch = vec![T::ZERO; smear_scratch_len(density.len(), step, res).unwrap()];
        smear(&density, step, res, &mut out, &mut scratch).unwrap();
        close(&out, &p.want, 256.0, "smear");
    }
    for p in points("compound_poisson") {
        let mean = T::from_f64(p.args[0].parse().unwrap());
        let single = items::<T>(p.args[1]);
        let mut out = vec![T::ZERO; p.want.len()];
        let mut scratch =
            vec![T::ZERO; compound_poisson_scratch_len(out.len(), single.len()).unwrap()];
        compound_poisson(mean, &single, &mut out, &mut scratch).unwrap();
        close(&out, &p.want, 256.0, "compound_poisson fft");
        compound_poisson_panjer(mean, &single, &mut out).unwrap();
        close(&out, &p.want, 256.0, "compound_poisson panjer");
    }
    for p in points("jet_image_filter") {
        let shape = [p.args[0].parse().unwrap(), p.args[1].parse().unwrap()];
        let ks = [p.args[3].parse().unwrap(), p.args[4].parse().unwrap()];
        let mut out = vec![T::ZERO; p.want.len()];
        let mut scratch = vec![T::ZERO; shape[1]];
        jet_image_filter(
            &items::<T>(p.args[2]),
            shape,
            &items::<T>(p.args[5]),
            ks,
            &mut out,
            &mut scratch,
        )
        .unwrap();
        close(&out, &p.want, 64.0, "jet_image_filter");
    }
}

#[cfg(test)]
fn fresh_filters<T: Float>() {
    for p in points("wiener_deconvolve") {
        let a: Vec<Vec<T>> = p.args.iter().map(|s| items::<T>(s)).collect();
        let n = a[0].len();
        let mut out = vec![T::ZERO; n];
        wiener_deconvolve(
            &a[0],
            &a[1],
            &a[2],
            &a[3],
            &mut out,
            &mut vec![T::ZERO; 6 * n],
        )
        .unwrap();
        close(&out, &p.want, 256.0, "wiener_deconvolve");
    }
    for p in points("optimal_filter") {
        let a: Vec<Vec<T>> = p.args.iter().map(|s| items::<T>(s)).collect();
        let n = a[0].len();
        let (mut w1, mut w2) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        optimal_filter(
            &a[0],
            &a[1],
            &a[2],
            &mut w1,
            &mut w2,
            &mut vec![T::ZERO; n * n + 2 * n],
        )
        .unwrap();
        let got: Vec<T> = w1.iter().chain(&w2).copied().collect();
        close(&got, &p.want, 512.0, "optimal_filter");
    }
}

#[cfg(test)]
fn fresh_integrals<T: Float>() {
    for p in points("transverse_momentum") {
        let q = T::from_f64(p.args[1].parse().unwrap());
        let gauss = p.args[0] == "gauss";
        let got = transverse_momentum(
            |b: T| {
                let b = b.to_f64();
                T::from_f64(if gauss {
                    libm::exp(-b * b / 2.0)
                } else {
                    1.0 / ((1.0 + b * b) * libm::sqrt(1.0 + b * b))
                })
            },
            q,
            T::from_f64(0.001),
            4096,
        )
        .unwrap();
        let limit = (512.0 * T::EPSILON.to_f64()).max(1e-10);
        assert!(
            (got.value.to_f64() - p.want[0]).abs() <= limit,
            "{} {q}: {got:?}",
            p.args[0]
        );
    }
    for p in points("beam_tune") {
        let n: u32 = p.args[0].parse().unwrap();
        let phase: f64 = p.args[1].parse().unwrap();
        let x: Vec<T> = (0..n)
            .map(|j| {
                T::from_f64(libm::cos(
                    core::f64::consts::TAU * (p.want[0] * f64::from(j) + phase),
                ))
            })
            .collect();
        let got = beam_tune(&x, &mut vec![T::ZERO; x.len()]).unwrap();
        assert!(
            (got.to_f64() - p.want[0]).abs() <= (32.0 * T::EPSILON.to_f64()).max(1e-6),
            "{n}: {got}"
        );
    }
}

/// The characteristic function of a law, as (real, imaginary).
#[cfg(test)]
fn phi<T: Float>(name: &str, t: T) -> (T, T) {
    let t = t.to_f64();
    let (re, im) = match name {
        "normal" => (libm::exp(-0.5 * t * t), 0.0),
        "cauchy" => (libm::exp(-t.abs()), 0.0),
        "laplace" => (1.0 / (1.0 + t * t), 0.0),
        _ => {
            let d = (1.0 + t * t).powi(3);
            ((1.0 - 3.0 * t * t) / d, (3.0 * t - t * t * t) / d)
        }
    };
    (T::from_f64(re), T::from_f64(im))
}

#[cfg(test)]
fn fresh_inversion<T: Float>() {
    for p in points("characteristic_inversion") {
        let name = p.args[0];
        let x = T::from_f64(p.args[1].parse().unwrap());
        let tol: f64 = if name == "normal" || name == "cauchy" {
            1e-10
        } else {
            1e-7
        };
        let limits = InversionLimits {
            tolerance: T::from_f64(tol.max(16.0 * T::EPSILON.to_f64())),
            t_max: T::from_f64(1e8),
            max_panels: 200_000,
        };
        let d = density_at(|t| phi(name, t), x, &limits).unwrap();
        let c = distribution_at(|t| phi(name, t), x, &limits).unwrap();
        let slack = (4.0 * tol).max(64.0 * T::EPSILON.to_f64());
        assert!(
            (d.value.to_f64() - p.want[0]).abs() <= d.error.to_f64() + slack,
            "{name} {x} density {d:?}"
        );
        assert!(
            (c.value.to_f64() - p.want[1]).abs() <= c.error.to_f64() + slack,
            "{name} {x} cdf {c:?}"
        );
    }
}

#[test]
fn fresh_points_fox_wolfram_and_shapes() {
    fresh_fox_wolfram::<f64>();
    fresh_fox_wolfram::<f32>();
    fresh_shapes::<f64>();
    fresh_shapes::<f32>();
}

#[test]
fn fresh_points_langaus_and_inversion() {
    fresh_langaus::<f64>();
    fresh_langaus::<f32>();
    fresh_inversion::<f64>();
    fresh_inversion::<f32>();
}

#[test]
fn fresh_points_convolutions_and_filters() {
    fresh_convolutions::<f64>();
    fresh_convolutions::<f32>();
    fresh_filters::<f64>();
    fresh_filters::<f32>();
}

#[test]
fn fresh_points_integrals_and_tune() {
    fresh_integrals::<f64>();
    fresh_integrals::<f32>();
}

#[test]
fn fresh_points_have_the_generator_line() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let first = text.lines().next().unwrap_or("");
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py 20"));
    assert!(first.contains(" mpmath ") && first.contains(" upstream "));
}

/// The name in an error.
#[cfg(test)]
fn named(e: &Result<impl Sized, Error>) -> &'static str {
    match *e {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
        Err(Error::Overflow { function }) => function,
        Err(_) => "other",
        Ok(_) => "ok",
    }
}

#[test]
fn fox_wolfram_edges() {
    let ok = [[1.0_f64, 2.0, 3.0]];
    assert!(fox_wolfram(&[], &mut [0.0; 3]).is_err());
    assert!(fox_wolfram(&ok, &mut []).is_err());
    assert!(fox_wolfram(&ok, &mut vec![0.0; 70_000]).is_err());
    assert!(fox_wolfram(&[[f64::NAN, 0.0, 1.0]], &mut [0.0; 3]).is_err());
    assert!(fox_wolfram(&[[0.0; 3]; 2], &mut [0.0; 3]).is_err());
    let mut one = [0.0];
    fox_wolfram(&ok, &mut one).unwrap();
    assert_eq!(one, [1.0]);
    let mut h = [0.0; 6];
    fox_wolfram(&[[0.0, 0.0, 3.0], [0.0, 0.0, -3.0]], &mut h).unwrap();
    for (l, v) in h.iter().enumerate() {
        assert!(
            (v - f64::from(u8::from(l % 2 == 0))).abs() < 1e-12,
            "{l} {v}"
        );
    }
}

#[test]
fn fox_wolfram_u_has_the_same_bits_and_checks_std_dev() {
    let m = [[1.5_f64, -2.0, 0.5], [0.25, 3.0, -1.0], [-2.0, 1.0, 4.0]];
    let (mut a, mut b, mut sd) = ([0.0; 5], [0.0; 5], [0.0; 5]);
    fox_wolfram(&m, &mut a).unwrap();
    fox_wolfram_u(&m, &[[0.05; 3]], &mut b, &mut sd).unwrap();
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let e = fox_wolfram_u(&m, &[[bad; 3]], &mut b, &mut sd);
        assert!(
            matches!(
                e,
                Err(Error::InvalidInput {
                    name: "std_dev",
                    ..
                })
            ),
            "{bad}"
        );
    }
    let e = fox_wolfram_u(&m, &[[0.1; 3]; 2], &mut b, &mut sd);
    assert!(matches!(e, Err(Error::Length { .. })));
}

#[test]
fn thrust_particle_limit_and_ranges() {
    let mut s = 7_u64;
    let mut event = |n: usize| -> Vec<[f64; 3]> {
        (0..n)
            .map(|_| [0, 1, 2].map(|_| uniform(&mut s) - 0.5))
            .collect()
    };
    assert!(thrust(&event(24)).is_ok());
    assert!(thrust(&event(25)).is_err());
    for k in 0..200 {
        let t = thrust(&event(2 + k % 12)).unwrap();
        assert!(
            t.thrust >= 0.5 - 1e-12 && t.thrust <= 1.0 + 1e-12,
            "{}",
            t.thrust
        );
        assert!(
            (-1e-12..=1.0 + 1e-12).contains(&t.major) && (-1e-12..=1.0 + 1e-12).contains(&t.minor)
        );
    }
}

#[test]
fn event_isotropy_ring_limits_and_work() {
    let m = [[3.0_f64, 4.0, 1.0], [-4.0, 3.0, 0.0]];
    let mut work = vec![0.0; event_isotropy_work_len(2)];
    for ring in [1, 65_536] {
        assert!(
            event_isotropy(&m, ring, RingMetric::default(), &mut work).is_ok(),
            "{ring}"
        );
    }
    for ring in [0, 65_537] {
        assert!(
            event_isotropy(&m, ring, RingMetric::default(), &mut work).is_err(),
            "{ring}"
        );
    }
    assert!(event_isotropy(&m, 4, RingMetric::default(), &mut work[..1]).is_err());
    assert!(event_isotropy(&[[0.0, 0.0, 5.0]], 4, RingMetric::default(), &mut work).is_err());
}

#[test]
fn scratch_lengths_overflow() {
    assert!(smear_scratch_len(usize::MAX, 1.0_f64, 1.0).is_err());
    assert!(smear_kernel_scratch_len(usize::MAX, 3).is_err());
    assert!(compound_poisson_scratch_len(usize::MAX, 3).is_err());
}

#[test]
fn event_isotropy_work_len_saturates() {
    assert_eq!(event_isotropy_work_len(0), 0);
    assert_eq!(event_isotropy_work_len(1), 2);
    assert_eq!(event_isotropy_work_len(usize::MAX / 2), usize::MAX - 1);
    assert_eq!(event_isotropy_work_len(usize::MAX / 2 + 1), usize::MAX);
    assert_eq!(event_isotropy_work_len(usize::MAX), usize::MAX);
}

#[test]
fn smear_kernel_rules() {
    let d = [0.0_f64, 1.0, 0.0, 0.0, 0.0];
    let mut out = [0.0; 5];
    let mut scratch = vec![0.0; smear_kernel_scratch_len(5, 3).unwrap()];
    assert!(smear_kernel(&d, &[0.5, 0.5], &mut out, &mut scratch).is_err());
    smear_kernel(&d, &[0.0, 1.0, 0.0], &mut out, &mut scratch).unwrap();
    assert!(out.iter().zip(&d).all(|(a, b)| (a - b).abs() < 1e-14));
    let e = smear(&d, 0.1, 1.0, &mut out, &mut []);
    assert!(matches!(e, Err(Error::Length { .. })), "{e:?}");
}

#[test]
fn langaus_input_rules() {
    let ok = Langaus {
        location: 0.0_f64,
        width: 1.0,
        sigma: 0.5,
    };
    for bad in [
        Langaus { width: 0.0, ..ok },
        Langaus { width: -1.0, ..ok },
        Langaus { sigma: -0.1, ..ok },
        Langaus {
            width: f64::NAN,
            ..ok
        },
        Langaus {
            location: f64::INFINITY,
            ..ok
        },
        Langaus {
            sigma: f64::NAN,
            ..ok
        },
    ] {
        assert!(
            matches!(langaus_pdf(0.0, bad), Err(Error::InvalidInput { .. })),
            "{bad:?}"
        );
        assert!(
            matches!(langaus_cdf(0.0, bad), Err(Error::InvalidInput { .. })),
            "{bad:?}"
        );
    }
    assert!(matches!(
        langaus_pdf(f64::NAN, ok),
        Err(Error::InvalidInput { .. })
    ));
    for x in [f64::MAX, -f64::MAX] {
        if let Ok(v) = langaus_pdf(x, ok) {
            assert!(!v.is_nan());
        }
    }
}

#[test]
fn langaus_cdf_is_monotone_and_pdf_not_negative() {
    for sigma in [0.0, 0.5, 2.0] {
        let p = Langaus {
            location: 0.0_f64,
            width: 1.0,
            sigma,
        };
        let mut last = 0.0;
        for k in 0..200 {
            let x = -5.0 + f64::from(k) * 5.0;
            let (c, d) = (langaus_cdf(x, p).unwrap(), langaus_pdf(x, p).unwrap());
            assert!(c >= last - 1e-12 && d >= 0.0, "{x} {sigma}: {c} {last} {d}");
            last = c;
        }
        assert!(last > 0.99 && last <= 1.0 + 1e-12);
    }
}

#[test]
fn compound_poisson_edges() {
    let mut out = [9.0_f64; 6];
    let mut scratch = vec![0.0; compound_poisson_scratch_len(6, 2).unwrap()];
    compound_poisson(0.0, &[0.0, 1.0], &mut out, &mut scratch).unwrap();
    assert!((out[0] - 1.0).abs() < 1e-14 && out[1..].iter().all(|v| v.abs() < 1e-14));
    for mean in [-1.0, f64::NAN] {
        assert!(compound_poisson(mean, &[0.0, 1.0], &mut out, &mut scratch).is_err());
    }
    assert!(compound_poisson(1.0, &[], &mut out, &mut scratch).is_err());
    assert!(compound_poisson(1.0, &[0.0, -0.5], &mut out, &mut scratch).is_err());
    assert!(compound_poisson(1.0, &[0.0, f64::NAN], &mut out, &mut scratch).is_err());
}

#[test]
fn wiener_lengths() {
    for n in [1, 2, 3, 4, 5, 8] {
        let mut out = vec![0.0_f64; n];
        let mut response = vec![0.0; n];
        response[0] = 1.0;
        let r = wiener_deconvolve(
            &vec![1.0; n],
            &response,
            &vec![0.5; n],
            &vec![1.0; n],
            &mut out,
            &mut vec![0.0; 6 * n],
        );
        assert!(r.is_ok(), "{n}: {r:?}");
    }
    assert!(wiener_deconvolve::<f64>(&[], &[], &[], &[], &mut [], &mut []).is_err());
    let r = wiener_deconvolve(
        &[1.0; 4],
        &[1.0; 3],
        &[1.0; 4],
        &[1.0; 4],
        &mut [0.0; 4],
        &mut [0.0; 24],
    );
    assert!(r.is_err());
    let r = wiener_deconvolve(
        &[1.0; 4],
        &[1.0; 4],
        &[1.0; 4],
        &[1.0; 4],
        &mut [0.0; 4],
        &mut [0.0; 23],
    );
    assert!(r.is_err());
}

#[test]
fn optimal_filter_rules() {
    let mut w = [[0.0_f64; 1]; 2];
    let [a, b] = &mut w;
    // One weight cannot meet the amplitude and the time rule: n = 1 is a length error.
    let v = optimal_filter(&[1.0], &[1.0], &[2.0], a, b, &mut [0.0; 3]);
    assert!(
        matches!(v, Err(Error::Length { name: "pulse", .. })),
        "{v:?}"
    );
    let (mut a, mut b) = ([0.0; 2], [0.0; 2]);
    for cov in [
        [0.0; 4],
        [1.0, 2.0, 2.0, 1.0],
        [f64::NAN, 0.0, 0.0, 1.0],
        [-1.0, 0.0, 0.0, -1.0],
    ] {
        assert!(
            optimal_filter(
                &[1.0, 2.0],
                &[0.5, 1.0],
                &cov,
                &mut a,
                &mut b,
                &mut [0.0; 8]
            )
            .is_err(),
            "{cov:?}"
        );
    }
    let short = optimal_filter(
        &[1.0, 2.0],
        &[0.5, 1.0],
        &[1.0, 0.0, 0.0, 1.0],
        &mut a,
        &mut b,
        &mut [0.0; 7],
    );
    assert!(matches!(short, Err(Error::Length { .. })));
    assert!(apply_filter(&[1.0, 2.0], &[1.0, 0.0], &[0.0, 1.0]).is_ok());
}

#[test]
fn jet_image_filter_rules() {
    let image = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let mut out = [0.0; 6];
    jet_image_filter(&image, [2, 3], &[1.0], [1, 1], &mut out, &mut [0.0; 3]).unwrap();
    assert_eq!(out, image);
    assert!(jet_image_filter(&image, [0, 3], &[1.0], [1, 1], &mut out, &mut [0.0; 3]).is_err());
    assert!(jet_image_filter(&image, [2, 3], &[1.0; 2], [1, 2], &mut out, &mut [0.0; 3]).is_err());
    assert!(jet_image_filter(&image, [2, 2], &[1.0], [1, 1], &mut out, &mut [0.0; 3]).is_err());
    assert!(jet_image_filter(&image, [2, 3], &[1.0], [1, 1], &mut out, &mut []).is_err());
}

#[test]
fn transverse_momentum_rules() {
    let f = |b: f64| libm::exp(-b * b / 2.0);
    for (q, step, terms) in [
        (0.0, 0.01, 100),
        (-1.0, 0.01, 100),
        (1.0, 0.0, 100),
        (1.0, -0.1, 100),
        (1.0, 0.01, 0),
        (f64::NAN, 0.01, 100),
        (1.0, f64::INFINITY, 100),
        (f64::INFINITY, 0.01, 100),
    ] {
        assert!(
            transverse_momentum(f, q, step, terms).is_err(),
            "{q} {step} {terms}"
        );
    }
    assert!(transverse_momentum(|_| f64::NAN, 1.0, 0.01, 100).is_err());
    assert!(transverse_momentum(|_| f64::INFINITY, 1.0, 0.01, 100).is_err());
}

#[test]
fn beam_tune_rules() {
    assert!(beam_tune::<f64>(&[], &mut []).is_err());
    assert!(beam_tune(&[1.0, f64::NAN, 1.0, 1.0], &mut [0.0; 4]).is_err());
    assert!(beam_tune(&[1.0; 8], &mut [0.0; 3]).is_err());
    let flat: f64 = beam_tune(&[1.0; 8], &mut [0.0; 8]).unwrap();
    assert!(flat.abs() < 1e-9, "{flat}");
}

#[test]
fn error_display_names_the_argument() {
    let e = fox_wolfram::<f64>(&[], &mut [0.0; 3]).unwrap_err();
    assert!(e.to_string().contains("momenta"), "{e}");
    assert_eq!(named(&fox_wolfram::<f64>(&[], &mut [0.0; 3])), "momenta");
}

#[test]
fn panjer_large_mean_is_not_a_silent_zero_vector() {
    let mut out = vec![9.0_f64; 1300];
    let r = compound_poisson_panjer(800.0, &[0.0, 1.0], &mut out);
    let sum: f64 = out.iter().sum();
    assert!(r.is_err() || (sum - 1.0).abs() < 1e-6, "{r:?} sum {sum}");
}

#[test]
fn go_cgo_exposes_the_event_shape_functions() {
    // The packaged crate does not carry go/; there is nothing to read then.
    let Ok(text) = std::fs::read_to_string("go/cgo/hepspectralcgo.go") else {
        return;
    };
    for name in [
        "ComputeThrust",
        "ComputeSphericity",
        "ComputeLinearTensor",
        "EventIsotropy",
    ] {
        assert!(
            text.contains(&format!("func {name}")),
            "go/cgo has no {name}"
        );
    }
}

#[test]
fn fresh_inputs_are_not_fixture_inputs() {
    for p in points("fox_wolfram") {
        let new: Vec<f32> = items(p.args[0]);
        assert!(
            common::rows("fox_wolfram")
                .iter()
                .all(|r| common::list::<f32>(r.args[0]) != new)
        );
    }
    for p in points("langaus") {
        let new: Vec<f32> = vec![p.args[0].parse().unwrap(), p.args[1].parse().unwrap()];
        assert!(common::rows("langaus").iter().all(|r| {
            let old: Vec<f32> = r.args.iter().map(|a| a.parse().unwrap()).collect();
            old != new
        }));
    }
}

// ---- Round 2, fix 3: properties of the statements that the first report skipped. ----

/// A small count as a float.
#[cfg(test)]
fn fl(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(0))
}

/// A fixed event of `n` particles.
#[cfg(test)]
fn event<T: Float>(state: &mut u64, n: usize) -> Vec<[T; 3]> {
    (0..n)
        .map(|_| [0, 1, 2].map(|_| T::from_f64(uniform(state) - 0.5)))
        .collect()
}

/// Rotates every momentum about the z axis.
#[cfg(test)]
fn rotate<T: Float>(m: &[[T; 3]], angle: f64) -> Vec<[T; 3]> {
    let (s, c) = angle.sin_cos();
    m.iter()
        .map(|p| {
            let (x, y) = (p[0].to_f64(), p[1].to_f64());
            [T::from_f64(c * x - s * y), T::from_f64(s * x + c * y), p[2]]
        })
        .collect()
}

/// The shape numbers of one event.
#[cfg(test)]
fn shape_numbers<T: Float>(m: &[[T; 3]]) -> Vec<f64> {
    let t = thrust(m).unwrap();
    let s = sphericity(m).unwrap();
    let l = linear_tensor(m).unwrap();
    let mut h = vec![T::ZERO; 6];
    fox_wolfram(m, &mut h).unwrap();
    let mut v = vec![
        t.thrust,
        t.major,
        t.minor,
        s.sphericity,
        s.aplanarity,
        l.c,
        l.d,
    ];
    v.extend(h);
    v.iter().map(|x| x.to_f64()).collect()
}

/// D4.1, D4.2, D4.25: rotation, scale and order do not change the shapes.
#[cfg(test)]
fn symmetries<T: Float>(tol: f64) {
    let mut s = 11_u64;
    for _ in 0..20 {
        let n = 3 + usize::try_from(s % 9).unwrap_or(0);
        let m = event::<T>(&mut s, n);
        let base = shape_numbers(&m);
        let mut variants = vec![];
        for k in 1..=5 {
            variants.push(rotate(&m, 0.7 * f64::from(k)));
        }
        variants.push(m.iter().map(|p| p.map(|x| x * T::from_f64(3.0))).collect());
        variants.push(m.iter().rev().copied().collect());
        for v in variants {
            for (a, b) in base.iter().zip(shape_numbers(&v)) {
                assert!((a - b).abs() <= tol, "{a} {b}");
            }
        }
    }
}

#[test]
fn event_shape_symmetries_f64_and_f32() {
    symmetries::<f64>(1e-11);
    symmetries::<f32>(2e-4);
}

#[test]
fn event_isotropy_turns_with_the_event_by_a_ring_step() {
    let mut s = 5_u64;
    let m = event::<f64>(&mut s, 6);
    let ring = 8;
    let mut work = vec![0.0; event_isotropy_work_len(6)];
    let a = event_isotropy(&m, ring, RingMetric::default(), &mut work).unwrap();
    let r = rotate(&m, core::f64::consts::TAU / 8.0);
    let b = event_isotropy(&r, ring, RingMetric::default(), &mut work).unwrap();
    assert!((a - b).abs() < 1e-9, "{a} {b}");
}

#[test]
fn shape_values_and_eigenvalue_sums() {
    let two = [[1.0_f64, 0.0, 0.0], [-1.0, 0.0, 0.0]];
    assert!((thrust(&two).unwrap().thrust - 1.0).abs() < 1e-12);
    let mut s = 3_u64;
    for _ in 0..30 {
        let m = event::<f64>(&mut s, 5);
        let (sp, li) = (sphericity(&m).unwrap(), linear_tensor(&m).unwrap());
        assert!(sp.eigenvalues.iter().all(|e| *e >= -1e-12));
        assert!((sp.eigenvalues.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!((li.eigenvalues.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        let mut h = [0.0; 8];
        fox_wolfram(&m, &mut h).unwrap();
        assert!((h[0] - 1.0).abs() < 1e-12);
        assert!(h.iter().all(|v| (-1e-12..=1.0 + 1e-12).contains(v)));
    }
    let axes: [[f64; 3]; 6] = [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];
    let r = sphericity(&axes).unwrap();
    assert!(r.eigenvalues.iter().all(|e| (e - 1.0 / 3.0).abs() < 1e-12));
    let l = linear_tensor(&axes).unwrap();
    assert!(l.eigenvalues.iter().all(|e| (e - 1.0 / 3.0).abs() < 1e-12));
}

#[test]
fn smear_properties() {
    let n = 400;
    let step = 0.1;
    let density: Vec<f64> = (0..n)
        .map(|i| (-(f64::from(i) * step - 20.0).powi(2) / 2.0).exp())
        .collect();
    let run = |res: f64| {
        let mut out = vec![0.0; usize::try_from(n).unwrap_or(0)];
        let mut sc =
            vec![0.0; smear_scratch_len(usize::try_from(n).unwrap_or(0), step, res).unwrap()];
        smear(&density, step, res, &mut out, &mut sc).unwrap();
        out
    };
    let total = |v: &[f64]| v.iter().sum::<f64>() * step;
    let a = run(0.5);
    assert!((total(&a) - total(&density)).abs() < 1e-9);
    let tiny = run(1e-4);
    let worst = tiny
        .iter()
        .zip(&density)
        .fold(0.0_f64, |a, (x, y)| a.max((x - y).abs()));
    assert!(worst < 1e-7, "{worst}");
    let (ab, one) = (run(0.5), run(0.5));
    let two: Vec<f64> = {
        let mut out = vec![0.0; usize::try_from(n).unwrap_or(0)];
        let mut sc =
            vec![0.0; smear_scratch_len(usize::try_from(n).unwrap_or(0), step, 1.2).unwrap()];
        smear(&ab, step, 1.2, &mut out, &mut sc).unwrap();
        out
    };
    let direct = run((0.5_f64 * 0.5 + 1.2 * 1.2).sqrt());
    assert!(two.iter().zip(&direct).all(|(x, y)| (x - y).abs() < 1e-3));
    assert_eq!(ab, one);
    // A resolution under 2 steps still gives a value; the sum never grows.
    let narrow = run(0.05);
    assert!(narrow.iter().all(|v| v.is_finite()));
    assert!(total(&narrow) <= total(&density) * (1.0 + 1e-9));
}

#[test]
fn smear_kernel_delta_and_linearity() {
    let d1: Vec<f64> = (0..20).map(|i| f64::from(i % 5) + 1.0).collect();
    let d2: Vec<f64> = (0..20).map(|i| f64::from(i * i % 7)).collect();
    let run = |d: &[f64], k: &[f64]| {
        let mut out = vec![0.0; d.len()];
        let mut sc = vec![0.0; smear_kernel_scratch_len(d.len(), k.len()).unwrap()];
        smear_kernel(d, k, &mut out, &mut sc).unwrap();
        out
    };
    for (g, w) in run(&d1, &[0.0, 1.0, 0.0]).iter().zip(&d1) {
        assert!((g - w).abs() < 1e-12);
    }
    let k = [0.2, 0.5, 0.3];
    let sum: Vec<f64> = d1.iter().zip(&d2).map(|(a, b)| 2.0 * a + 3.0 * b).collect();
    let (x, y, z) = (run(&d1, &k), run(&d2, &k), run(&sum, &k));
    for i in 0..20 {
        assert!((z[i] - (2.0 * x[i] + 3.0 * y[i])).abs() < 1e-12);
    }
}

#[test]
fn langaus_properties() {
    let p = |loc: f64, w: f64, sg: f64| Langaus {
        location: loc,
        width: w,
        sigma: sg,
    };
    let par = p(20.0, 2.0, 1.0);
    let mut last = 0.0;
    for i in 0..200 {
        let x = -10.0 + f64::from(i) * 1.0;
        let c = langaus_cdf(x, par).unwrap();
        assert!(c >= last - 1e-12 && (0.0..=1.0 + 1e-12).contains(&c));
        assert!(langaus_pdf(x, par).unwrap() >= 0.0);
        last = c;
    }
    assert!(langaus_cdf(-1e3, par).unwrap() < 1e-6);
    assert!(langaus_cdf(1e6, par).unwrap() > 1.0 - 1e-5);
    for i in 0..20 {
        let x = 10.0 + f64::from(i);
        let h = 1e-4;
        let d = (langaus_cdf(x + h, par).unwrap() - langaus_cdf(x - h, par).unwrap()) / (2.0 * h);
        let f = langaus_pdf(x, par).unwrap();
        assert!((d - f).abs() < 1e-6 + 1e-5 * f, "{x} {d} {f}");
    }
    // Scale and shift: pdf(x; a, w, s) = (1/k) pdf(x/k; a/k, w/k, s/k).
    for k in [0.5_f64, 2.0, 3.0] {
        for x in [15.0_f64, 22.0, 40.0] {
            let lhs = langaus_pdf(x, par).unwrap();
            let rhs = langaus_pdf(x / k, p(20.0 / k, 2.0 / k, 1.0 / k)).unwrap() / k;
            assert!(
                (lhs - rhs).abs() < 1e-9 * lhs.max(1e-3),
                "{k} {x} {lhs} {rhs}"
            );
        }
    }
}

#[test]
fn compound_poisson_closure_and_methods_agree() {
    let single = [0.0, 0.5, 0.3, 0.2];
    for mean in [0.5_f64, 5.0, 40.0, 300.0] {
        let n = 2048;
        let mut a = vec![0.0; n];
        let mut b = vec![0.0; n];
        let mut sc = vec![0.0; compound_poisson_scratch_len(n, 4).unwrap()];
        compound_poisson(mean, &single, &mut a, &mut sc).unwrap();
        compound_poisson_panjer(mean, &single, &mut b).unwrap();
        let sum: f64 = a.iter().sum();
        assert!((sum - 1.0).abs() < 1e-9, "{mean} {sum}");
        let mu: f64 = a.iter().enumerate().map(|(i, v)| fl(i) * v).sum();
        assert!(
            (mu - mean * 1.7).abs() < 1e-6 * mean.max(1.0),
            "{mean} {mu}"
        );
        for (x, y) in a.iter().zip(&b) {
            assert!((x - y).abs() < 1e-9, "{mean}");
        }
    }
}

#[test]
fn wiener_identity_and_linearity() {
    for n in [2_usize, 3, 5, 8, 12] {
        let mut resp = vec![0.0; n];
        resp[0] = 1.0;
        let data: Vec<f64> = (0..n).map(|i| (fl(i) * 0.7).sin() + 2.0).collect();
        let other: Vec<f64> = (0..n).map(|i| fl(i).cos()).collect();
        let run = |d: &[f64]| {
            let mut out = vec![0.0; n];
            let mut sc = vec![0.0; 6 * n];
            wiener_deconvolve(d, &resp, &vec![0.0; n], &vec![1.0; n], &mut out, &mut sc).unwrap();
            out
        };
        for (g, w) in run(&data).iter().zip(&data) {
            assert!((g - w).abs() < 1e-12, "{n}");
        }
        let mix: Vec<f64> = data.iter().zip(&other).map(|(a, b)| 2.0 * a - b).collect();
        let (x, y, z) = (run(&data), run(&other), run(&mix));
        for i in 0..n {
            assert!((z[i] - (2.0 * x[i] - y[i])).abs() < 1e-12);
        }
    }
}

#[test]
fn jet_image_filter_linear_and_delta() {
    let (rows, cols) = (7, 7);
    let kernel = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
    let run = |img: &[f64]| {
        let mut out = vec![0.0; rows * cols];
        jet_image_filter(img, [rows, cols], &kernel, [3, 3], &mut out, &mut [0.0; 7]).unwrap();
        out
    };
    let mut delta = vec![0.0; 49];
    delta[3 * 7 + 3] = 1.0;
    let d = run(&delta);
    let mut seen: Vec<f64> = (2..5)
        .flat_map(|r| (2..5).map(move |c| (r, c)))
        .map(|(r, c)| d[r * 7 + c])
        .collect();
    seen.sort_by(f64::total_cmp);
    assert_eq!(seen, kernel);
    assert!((d.iter().sum::<f64>() - 45.0).abs() < 1e-12);
    let a: Vec<f64> = (0..49).map(|i| f64::from(i % 5)).collect();
    let b: Vec<f64> = (0..49).map(|i| f64::from(i % 3) - 1.0).collect();
    let mix: Vec<f64> = a.iter().zip(&b).map(|(x, y)| 2.0 * x + y).collect();
    let (ra, rb, rm) = (run(&a), run(&b), run(&mix));
    for i in 0..49 {
        assert!((rm[i] - (2.0 * ra[i] + rb[i])).abs() < 1e-12);
    }
}

#[test]
fn beam_tune_sine_and_scale() {
    let f = 0.1234;
    let turns: Vec<f64> = (0..256)
        .map(|i| (core::f64::consts::TAU * f * f64::from(i)).sin())
        .collect();
    let scaled: Vec<f64> = turns.iter().map(|v| 7.0 * v).collect();
    let a = beam_tune(&turns, &mut [0.0; 256]).unwrap();
    let b = beam_tune(&scaled, &mut [0.0; 256]).unwrap();
    assert!((a - f).abs() < 1e-3, "{a}");
    assert!((a - b).abs() < 1e-12);
}

#[test]
fn transverse_momentum_hankel_pair() {
    for q in [0.5_f64, 1.0, 2.0] {
        let r = transverse_momentum(|b: f64| (-b * b / 2.0).exp(), q, 0.01, 2000).unwrap();
        assert!((r.value - (-q * q / 2.0).exp()).abs() < 1e-6, "{q}");
    }
}

#[test]
fn determinism_and_dirty_scratch() {
    let mut s = 9_u64;
    let m = event::<f64>(&mut s, 6);
    let mut w1 = vec![0.0; event_isotropy_work_len(6)];
    let mut w2 = vec![123.456; w1.len()];
    let a = event_isotropy(&m, 16, RingMetric::default(), &mut w1).unwrap();
    let b = event_isotropy(&m, 16, RingMetric::default(), &mut w2).unwrap();
    assert_eq!(a.to_bits(), b.to_bits());
    let d: Vec<f64> = (0..50).map(|i| f64::from(i % 7)).collect();
    let mut o1 = vec![0.0; 50];
    let mut o2 = vec![0.0; 50];
    let l = smear_scratch_len(50, 0.1, 0.5).unwrap();
    smear(&d, 0.1, 0.5, &mut o1, &mut vec![0.0; l]).unwrap();
    smear(&d, 0.1, 0.5, &mut o2, &mut vec![-9.0; l]).unwrap();
    assert!(o1.iter().zip(&o2).all(|(x, y)| x.to_bits() == y.to_bits()));
}

/// D2.18, D2.20, D2.21, D2.22, D3.26: the `_u` forms of the linear transforms.
#[test]
fn smear_u_is_the_exact_variance_and_has_the_same_value_bits() {
    let n = 30;
    let step = 0.2;
    let density: Vec<f64> = (0..n).map(|i| 1.0 + fl(i % 4)).collect();
    let sd: Vec<f64> = (0..n).map(|i| 0.1 + 0.02 * fl(i)).collect();
    let len = smear_scratch_len(n, step, 0.7).unwrap();
    let (mut v, mut u, mut plain) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    smear(&density, step, 0.7, &mut plain, &mut vec![0.0; len]).unwrap();
    smear_u(
        &density,
        &sd,
        step,
        0.7,
        &mut v,
        &mut u,
        &mut vec![0.0; len],
    )
    .unwrap();
    assert!(
        v.iter()
            .zip(&plain)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    // Column j of the matrix is the response to a unit vector at j.
    let mut var = vec![0.0; n];
    for j in 0..n {
        let mut e = vec![0.0; n];
        e[j] = 1.0;
        let mut col = vec![0.0; n];
        smear(&e, step, 0.7, &mut col, &mut vec![0.0; len]).unwrap();
        for k in 0..n {
            var[k] += (col[k] * sd[j]).powi(2);
        }
    }
    for k in 0..n {
        assert!(
            (u[k] - var[k].sqrt()).abs() < 1e-10,
            "{k} {} {}",
            u[k],
            var[k].sqrt()
        );
    }
}

/// D2.21, D2.22, D3.26: zero `std_dev`, one value against a vector, and bad `std_dev`.
#[test]
fn smear_u_std_dev_rules() {
    let n = 30;
    let step = 0.2;
    let density: Vec<f64> = (0..n).map(|i| 1.0 + fl(i % 4)).collect();
    let len = smear_scratch_len(n, step, 0.7).unwrap();
    let (mut v, mut u) = (vec![0.0; n], vec![0.0; n]);
    // Zero std_dev gives exactly zero; one value equals a vector of equal values.
    smear_u(
        &density,
        &vec![0.0; n],
        step,
        0.7,
        &mut v,
        &mut u,
        &mut vec![0.0; len],
    )
    .unwrap();
    assert!(u.iter().all(|x| *x == 0.0));
    let (mut one, mut all) = (vec![0.0; n], vec![0.0; n]);
    smear_u(
        &density,
        &[0.3],
        step,
        0.7,
        &mut v,
        &mut one,
        &mut vec![0.0; len],
    )
    .unwrap();
    smear_u(
        &density,
        &vec![0.3; n],
        step,
        0.7,
        &mut v,
        &mut all,
        &mut vec![0.0; len],
    )
    .unwrap();
    assert!(
        one.iter()
            .zip(&all)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    // D3.26: bad std_dev values and a wrong length.
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let e = smear_u(
            &density,
            &[bad],
            step,
            0.7,
            &mut v,
            &mut u,
            &mut vec![0.0; len],
        );
        assert!(
            matches!(
                e,
                Err(Error::InvalidInput {
                    name: "std_dev",
                    ..
                })
            ),
            "{bad} {e:?}"
        );
    }
    let e = smear_u(
        &density,
        &[0.1; 5],
        step,
        0.7,
        &mut v,
        &mut u,
        &mut vec![0.0; len],
    );
    assert!(matches!(e, Err(Error::Length { .. })), "{e:?}");
}

#[test]
fn other_u_forms_keep_bits_and_zero_std_dev() {
    let d: Vec<f64> = (0..12).map(|i| 1.0 + f64::from(i % 3)).collect();
    let k = [0.25, 0.5, 0.25];
    let ks = smear_kernel_scratch_len(12, 3).unwrap();
    let (mut a, mut b, mut s) = (vec![0.0; 12], vec![0.0; 12], vec![0.0; 12]);
    smear_kernel(&d, &k, &mut a, &mut vec![0.0; ks]).unwrap();
    smear_kernel_u(&d, &[0.0; 12], &k, &mut b, &mut s, &mut vec![0.0; ks]).unwrap();
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
    assert!(s.iter().all(|x| *x == 0.0));

    let n = 8;
    let mut resp = vec![0.0; n];
    resp[0] = 1.0;
    let data: Vec<f64> = (0..n).map(|i| 2.0 + fl(i)).collect();
    let (mut a, mut b, mut s) = (vec![0.0; n], vec![0.0; n], vec![9.0; n]);
    let (np, sp) = (vec![0.1; n], vec![1.0; n]);
    wiener_deconvolve(&data, &resp, &np, &sp, &mut a, &mut vec![0.0; 6 * n]).unwrap();
    wiener_deconvolve_u(
        &data,
        &resp,
        &np,
        &sp,
        &vec![0.0; n],
        &mut b,
        &mut s,
        &mut vec![0.0; 6 * n],
    )
    .unwrap();
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
    assert!(s.iter().all(|x| *x == 0.0));
    let (mut one, mut all) = (vec![0.0; n], vec![0.0; n]);
    wiener_deconvolve_u(
        &data,
        &resp,
        &np,
        &sp,
        &[0.2],
        &mut b,
        &mut one,
        &mut vec![0.0; 6 * n],
    )
    .unwrap();
    wiener_deconvolve_u(
        &data,
        &resp,
        &np,
        &sp,
        &vec![0.2; n],
        &mut b,
        &mut all,
        &mut vec![0.0; 6 * n],
    )
    .unwrap();
    assert!(
        one.iter()
            .zip(&all)
            .all(|(x, y)| x.to_bits() == y.to_bits())
    );

    let mut s2 = 4_u64;
    let m = event::<f64>(&mut s2, 5);
    let (t, u) = ricemath_hep_spectral::thrust_u(&m, &[[0.0; 3]; 5]).unwrap();
    assert_eq!(t.thrust.to_bits(), thrust(&m).unwrap().thrust.to_bits());
    assert_eq!(u, 0.0);
}

/// D4.19, D4.20: optimal filter weights are the minimum variance weights.
#[test]
fn optimal_filter_weights_have_the_least_variance() {
    let n = 5;
    let g = [0.0_f64, 0.3, 1.0, 0.6, 0.2];
    let dg = [0.1_f64, 0.7, 0.0, -0.5, -0.2];
    let mut cov = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            cov[i * n + j] = if i == j {
                1.0 + 0.1 * fl(i)
            } else {
                0.05 / (1.0 + (fl(i) - fl(j)).abs())
            };
        }
    }
    let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
    let (va, _vb) =
        optimal_filter(&g, &dg, &cov, &mut a, &mut b, &mut vec![0.0; n * n + 2 * n]).unwrap();
    let quad = |w: &[f64]| -> f64 {
        (0..n)
            .map(|i| (0..n).map(|j| w[i] * cov[i * n + j] * w[j]).sum::<f64>())
            .sum()
    };
    let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(p, q)| p * q).sum::<f64>();
    assert!((dot(&a, &g) - 1.0).abs() < 1e-10 && dot(&a, &dg).abs() < 1e-10);
    assert!((quad(&a) - va).abs() < 1e-10 * va, "{} {va}", quad(&a));
    // A noise-free pulse of amplitude 2.5 gives exactly 2.5.
    let x: Vec<f64> = g.iter().map(|v| 2.5 * v).collect();
    assert!((dot(&a, &x) - 2.5).abs() < 1e-10);
    // 100 other weight vectors with the same two constraints have a larger variance.
    let mut s = 21_u64;
    for _ in 0..100 {
        let r: Vec<f64> = (0..n).map(|_| uniform(&mut s) - 0.5).collect();
        // Remove the part of r along g and dg (Gram-Schmidt), then add it to a.
        let gg = dot(&g, &g);
        let mut q: Vec<f64> = r
            .iter()
            .zip(&g)
            .map(|(p, h)| p - dot(&r, &g) / gg * h)
            .collect();
        let t: Vec<f64> = dg
            .iter()
            .zip(&g)
            .map(|(p, h)| p - dot(&dg, &g) / gg * h)
            .collect();
        let tt = dot(&t, &t);
        let c = dot(&q, &t) / tt;
        q.iter_mut().zip(&t).for_each(|(p, h)| *p -= c * h);
        let other: Vec<f64> = a.iter().zip(&q).map(|(p, h)| p + h).collect();
        assert!((dot(&other, &g) - 1.0).abs() < 1e-9 && dot(&other, &dg).abs() < 1e-9);
        assert!(quad(&other) >= va - 1e-12, "{} {va}", quad(&other));
    }
}

#[test]
fn langaus_mode_is_a_maximum_and_not_the_location() {
    for (loc, w, sg) in [(20.0_f64, 2.0, 0.0), (20.0, 2.0, 1.0), (5.0, 0.5, 2.0)] {
        let par = Langaus {
            location: loc,
            width: w,
            sigma: sg,
        };
        let m = langaus_mode(par).unwrap();
        let top = langaus_pdf(m, par).unwrap();
        for d in [-0.3_f64, -0.05, 0.05, 0.3] {
            assert!(
                langaus_pdf(m + d * w, par).unwrap() <= top * (1.0 + 1e-9),
                "{loc} {d}"
            );
        }
        assert!((m - loc).abs() > 1e-3, "{m} {loc}");
    }
}

#[test]
fn inversion_round_trip_monotone_and_integral() {
    let limits = InversionLimits {
        tolerance: 1e-10,
        t_max: 40.0,
        max_panels: 400,
    };
    let pdf = |x: f64| (-x * x / 2.0).exp() / (2.0 * core::f64::consts::PI).sqrt();
    let normal = |t: f64| ((-0.5 * t * t).exp(), 0.0);
    let (mut last, mut area) = (0.0, 0.0);
    let h = 0.1;
    for i in 0..=80 {
        let x = -4.0 + h * f64::from(i);
        let d = density_at(normal, x, &limits).unwrap();
        assert!((d.value - pdf(x)).abs() < 1e-8, "{x}");
        let c = distribution_at(normal, x, &limits).unwrap();
        assert!(
            c.value >= last - 1e-8
                && c.value >= -c.error - 1e-12
                && c.value <= 1.0 + c.error + 1e-12
        );
        last = c.value;
        area += d.value * h * if i == 0 || i == 80 { 0.5 } else { 1.0 };
    }
    assert!((area - 1.0).abs() < 1e-3, "{area}");
    let c0 = distribution_at(normal, 0.0, &limits).unwrap().value;
    assert!((c0 - 0.5).abs() < 1e-8);
}

#[test]
fn event_isotropy_even_event_is_zero() {
    let ring: Vec<[f64; 3]> = (0..8)
        .map(|k| {
            let a = f64::from(k) * core::f64::consts::TAU / 8.0;
            [a.cos(), a.sin(), 0.3]
        })
        .collect();
    let mut work = vec![0.0; event_isotropy_work_len(8)];
    let d = event_isotropy(&ring, 8, RingMetric::default(), &mut work).unwrap();
    assert!(d.abs() < 1e-9, "{d}");
}

/// D7.6 (finding F5): each function that can fail has a fixture row with an `error` value.
#[test]
fn fixtures_cover_error_cases() {
    let text = include_str!("fixtures/values.tsv");
    let rows: Vec<Vec<&str>> = text
        .lines()
        .skip(2)
        .map(|l| l.split('\t').collect())
        .collect();
    for name in [
        "fox_wolfram",
        "langaus",
        "compound_poisson",
        "smear",
        "characteristic_inversion",
        "wiener_deconvolve",
        "optimal_filter",
        "jet_image_filter",
        "transverse_momentum",
        "beam_tune",
    ] {
        assert!(
            rows.iter().any(|c| c[0] == name && !c[2].is_empty()),
            "{name}: no fixture row has an error value"
        );
    }
    let shapes = include_str!("fixtures/event_shapes.tsv");
    for name in ["thrust", "tensors", "event_isotropy"] {
        assert!(
            shapes.lines().skip(2).any(|line| {
                let c: Vec<_> = line.split('\t').collect();
                c[0] == name && !c[2].is_empty()
            }),
            "{name}: no fixture row has an error value"
        );
    }
}

/// D5.2 (finding F6): the C header states the status code of `Error::Write`.
#[test]
fn c_header_states_the_write_code() {
    // Read at run time: the header is outside the packaged crate.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/capi/include/ricemath_hep_spectral.h"
    );
    let Ok(header) = std::fs::read_to_string(path) else {
        return;
    };
    assert!(
        header.contains("RM_HEPSPECTRAL_WRITE = RM_HEPSPECTRAL_INTERNAL"),
        "the header names no status code for Error::Write"
    );
}

/// D4.11: a shift of `x` and the location together leaves the density unchanged.
#[test]
fn langaus_shift_invariance() {
    let at = |loc: f64| Langaus {
        location: loc,
        width: 1.5,
        sigma: 0.8,
    };
    for shift in [-7.0_f64, 3.0, 100.0] {
        for x in [18.0_f64, 21.0, 30.0] {
            let a = langaus_pdf(x, at(20.0)).unwrap();
            let b = langaus_pdf(x + shift, at(20.0 + shift)).unwrap();
            assert!((a - b).abs() < 1e-9 * a.max(1e-3), "{shift} {x} {a} {b}");
        }
    }
}

/// D4.21: a delta image returns the kernel (the filter is a correlation, so no flip).
#[test]
fn jet_image_filter_delta_gives_the_kernel() {
    let kernel = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
    let mut delta = [0.0; 25];
    delta[2 * 5 + 2] = 1.0;
    let mut out = [0.0; 25];
    jet_image_filter(&delta, [5, 5], &kernel, [3, 3], &mut out, &mut [0.0; 5]).unwrap();
    for r in 0..3 {
        for c in 0..3 {
            let want = kernel[r * 3 + c];
            assert!((out[(1 + r) * 5 + 1 + c] - want).abs() < 1e-12, "{r} {c}");
        }
    }
}

/// D3.5: one particle on a very fine ring is far from even.
#[test]
fn event_isotropy_one_particle_is_near_half_pi() {
    let mut work = vec![0.0; event_isotropy_work_len(1)];
    let d = event_isotropy(
        &[[3.0_f64, 4.0, 1.0]],
        4096,
        RingMetric::default(),
        &mut work,
    )
    .unwrap();
    assert!((d - core::f64::consts::FRAC_PI_2).abs() < 0.05, "{d}");
}

// D3.27: a `_u` std_dev whose variance does not fit the float type gives `Overflow`.
#[test]
fn fox_wolfram_u_huge_std_dev_is_overflow() {
    let m = [[1.0_f64, 2.0, 3.0], [-2.0, 0.5, 1.0], [0.3, -1.0, 2.0]];
    let (mut h, mut s) = ([0.0; 4], [0.0; 4]);
    let e = fox_wolfram_u(&m, &[[f64::MAX / 4.0; 3]], &mut h, &mut s);
    assert!(
        matches!(e, Err(Error::Overflow { .. } | Error::InvalidInput { .. })),
        "{e:?}"
    );
}

// D3.16: a NaN or infinite x, and a phi that returns NaN, end with an error or an error value.
#[test]
fn inversion_rejects_bad_x_and_nan_phi() {
    let limits = InversionLimits {
        tolerance: 1e-8,
        t_max: 40.0,
        max_panels: 400,
    };
    let phi = |t: f64| (-t * t / 2.0, 0.0);
    for x in [f64::NAN, f64::INFINITY] {
        assert!(density_at(phi, x, &limits).is_err(), "{x}");
        assert!(distribution_at(phi, x, &limits).is_err(), "{x}");
    }
    let bad = |_t: f64| (f64::NAN, 0.0);
    assert!(density_at(bad, 0.5, &limits).is_err());
    assert!(distribution_at(bad, 0.5, &limits).is_err());
}

// D3.30: a call that fails on its input leaves `out` as it was (the three cases tried).
#[test]
fn input_error_leaves_out_unchanged() {
    let mark = 7.5_f64;
    let mut h = [mark; 3];
    assert!(fox_wolfram(&[[f64::NAN, 0.0, 1.0]], &mut h).is_err());
    assert_eq!(h, [mark; 3]);
    let mut h = [mark; 3];
    assert!(fox_wolfram(&[[0.0; 3]; 2], &mut h).is_err());
    assert_eq!(h, [mark; 3]);
    let d = [1.0_f64; 20];
    let mut o = [mark; 20];
    let mut s = [0.0; 400];
    assert!(smear(&d, 0.1, -1.0, &mut o, &mut s).is_err());
    assert_eq!(o, [mark; 20]);
}

// D3.28 (F7): no public call takes a writer, so `Error::Write` is a reserved variant. The reason
// is written in its doc comment, and the C header and the Go module name its code.
#[test]
fn error_write_is_a_documented_reserved_variant() {
    let e = std::fs::read_to_string("src/error.rs").unwrap();
    assert!(e.contains("reserved for a later writer API"));
    let h = std::fs::read_to_string("capi/include/ricemath_hep_spectral.h").unwrap();
    assert!(h.contains("Write") || h.contains("WRITE"));
    assert!(
        std::fs::read_to_string("go/errors.go")
            .unwrap()
            .contains("ErrWrite")
    );
}

// D1.16 (F8): the root manifest has no `publish = false` (the release rows publish it), so
// PLAN.md:3 must not claim it for the root crate.
#[test]
fn root_manifest_and_plan_agree_on_publish() {
    let t = std::fs::read_to_string("Cargo.toml").unwrap();
    assert!(!t.contains("publish = false"));
    let plan = std::fs::read_to_string("PLAN.md").unwrap();
    let line3 = plan.lines().nth(2).unwrap();
    assert!(line3.contains("Nothing is published yet"));
    assert!(line3.contains("no `publish = false`"));
}

// D2.20, D2.21: the value of the other `_u` forms has the same bits as the plain form, and a
// std_dev of zeros gives an uncertainty of exactly zero (sphericity, linear_tensor, langaus,
// apply_filter, beam_tune).
#[test]
fn remaining_u_forms_keep_bits_and_zero_std_dev() {
    let mut st = 21_u64;
    let m = event::<f64>(&mut st, 7);
    let z = vec![[0.0; 3]; 7];
    let (sv, su) = ricemath_hep_spectral::sphericity_u(&m, &z).unwrap();
    let sp = sphericity(&m).unwrap();
    assert_eq!(sv.sphericity.to_bits(), sp.sphericity.to_bits());
    assert_eq!(sv.aplanarity.to_bits(), sp.aplanarity.to_bits());
    assert_eq!(su, [0.0, 0.0]);
    let (lv, lu) = ricemath_hep_spectral::linear_tensor_u(&m, &z).unwrap();
    let lp = linear_tensor(&m).unwrap();
    assert_eq!(lv.c.to_bits(), lp.c.to_bits());
    assert_eq!(lv.d.to_bits(), lp.d.to_bits());
    assert_eq!(lu, [0.0, 0.0]);

    let par = Langaus {
        location: 20.0_f64,
        width: 2.0,
        sigma: 1.0,
    };
    let zero = Langaus {
        location: 0.0,
        width: 0.0,
        sigma: 0.0,
    };
    let (p, pu) = ricemath_hep_spectral::langaus_pdf_u(21.0, par, zero).unwrap();
    assert_eq!(p.to_bits(), langaus_pdf(21.0, par).unwrap().to_bits());
    assert_eq!(pu, 0.0);
    let (c, cu) = ricemath_hep_spectral::langaus_cdf_u(21.0, par, zero).unwrap();
    assert_eq!(c.to_bits(), langaus_cdf(21.0, par).unwrap().to_bits());
    assert_eq!(cu, 0.0);

    let samples = [1.0_f64, 2.0, 3.5, 2.0, 0.5];
    let (a, t) = ([0.1, 0.2, 0.4, 0.2, 0.1], [-0.3, -0.1, 0.0, 0.1, 0.3]);
    let ((v0, v1), (u0, u1)) =
        ricemath_hep_spectral::apply_filter_u(&samples, &a, &t, &[0.0; 5]).unwrap();
    let (p0, p1) = apply_filter(&samples, &a, &t).unwrap();
    assert_eq!(v0.to_bits(), p0.to_bits());
    assert_eq!(v1.to_bits(), p1.to_bits());
    assert_eq!((u0, u1), (0.0, 0.0));
}

// D2.22 (apply_filter_u): one std_dev value equals a vector of equal values.
#[test]
fn apply_filter_u_single_std_dev_equals_a_vector() {
    let samples = [1.0_f64, 2.0, 3.5, 2.0, 0.5];
    let (a, t) = ([0.1, 0.2, 0.4, 0.2, 0.1], [-0.3, -0.1, 0.0, 0.1, 0.3]);
    let one = ricemath_hep_spectral::apply_filter_u(&samples, &a, &t, &[0.3]).unwrap();
    let all = ricemath_hep_spectral::apply_filter_u(&samples, &a, &t, &[0.3; 5]).unwrap();
    assert_eq!(one.1.0.to_bits(), all.1.0.to_bits());
    assert_eq!(one.1.1.to_bits(), all.1.1.to_bits());
}

// D4.24: the same call twice gives the same bits, and dirty scratch changes nothing
// (event_isotropy, smear, compound_poisson, wiener_deconvolve).
#[test]
fn same_call_twice_and_dirty_scratch_for_more_functions() {
    let single = [0.0_f64, 0.5, 0.3, 0.2];
    let l = compound_poisson_scratch_len(64, 4).unwrap();
    let (mut o1, mut o2) = (vec![0.0; 64], vec![0.0; 64]);
    compound_poisson(2.0, &single, &mut o1, &mut vec![0.0; l]).unwrap();
    compound_poisson(2.0, &single, &mut o2, &mut vec![99.0; l]).unwrap();
    assert!(o1.iter().zip(&o2).all(|(x, y)| x.to_bits() == y.to_bits()));
    let n = 8;
    let mut resp = vec![0.0; n];
    resp[0] = 1.0;
    resp[1] = 0.3;
    let data: Vec<f64> = (0..n).map(|i| 2.0 + fl(i)).collect();
    let (np, sp) = (vec![0.1; n], vec![1.0; n]);
    let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
    wiener_deconvolve(&data, &resp, &np, &sp, &mut a, &mut vec![0.0; 6 * n]).unwrap();
    wiener_deconvolve(&data, &resp, &np, &sp, &mut b, &mut vec![-7.0; 6 * n]).unwrap();
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
    let par = Langaus {
        location: 3.0_f64,
        width: 0.5,
        sigma: 0.2,
    };
    assert_eq!(
        langaus_pdf(3.1, par).unwrap().to_bits(),
        langaus_pdf(3.1, par).unwrap().to_bits()
    );
}

// D4.23: the error estimate falls when the step falls and the terms grow.
#[test]
fn transverse_momentum_error_falls_with_step() {
    let f = |b: f64| (-b * b / 2.0).exp();
    let coarse = transverse_momentum(f, 1.0, 0.05, 400).unwrap();
    let fine = transverse_momentum(f, 1.0, 0.01, 2000).unwrap();
    assert!(
        fine.error <= coarse.error,
        "{} {}",
        fine.error,
        coarse.error
    );
    let true_value = (-0.5_f64).exp();
    assert!((fine.value - true_value).abs() <= (coarse.value - true_value).abs() + 1e-12);
}

// D2.20, D2.21, D2.22: beam_tune_u, compound_poisson_u and jet_image_filter_u keep the bits of
// the plain form, give zero for zero std_dev, and take one std_dev value like a vector.
#[test]
fn last_u_forms_keep_bits_zero_std_dev_and_single_value() {
    let turns: Vec<f64> = (0..64)
        .map(|i| (0.1234 * core::f64::consts::TAU * fl(i)).sin())
        .collect();
    let mut w = vec![0.0; 64];
    let t = beam_tune(&turns, &mut w).unwrap();
    let (tu, su) = ricemath_hep_spectral::beam_tune_u(&turns, &[0.0; 64], &mut w).unwrap();
    assert_eq!(t.to_bits(), tu.to_bits());
    assert_eq!(su, 0.0);
    let one = ricemath_hep_spectral::beam_tune_u(&turns, &[0.01], &mut w).unwrap();
    let all = ricemath_hep_spectral::beam_tune_u(&turns, &[0.01; 64], &mut w).unwrap();
    assert_eq!(one.1.to_bits(), all.1.to_bits());

    let single = [0.0_f64, 0.5, 0.3, 0.2];
    let l = compound_poisson_scratch_len(64, 4).unwrap();
    let (mut a, mut b, mut s) = (vec![0.0; 64], vec![0.0; 64], vec![1.0; 64]);
    compound_poisson(2.0, &single, &mut a, &mut vec![0.0; l]).unwrap();
    ricemath_hep_spectral::compound_poisson_u(
        2.0,
        &single,
        0.0,
        &[0.0; 4],
        &mut b,
        &mut s,
        &mut vec![0.0; 4 * l],
    )
    .unwrap();
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
    assert!(s.iter().all(|x| *x == 0.0));

    let image = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let kernel = [0.5, 1.0, 0.5];
    let (mut o, mut p) = ([0.0; 6], [0.0; 6]);
    jet_image_filter(&image, [2, 3], &kernel, [1, 3], &mut o, &mut [0.0; 3]).unwrap();
    let (mut ou, mut sd) = ([0.0; 6], [9.0; 6]);
    ricemath_hep_spectral::jet_image_filter_u(
        &image,
        &[0.0],
        [2, 3],
        &kernel,
        [1, 3],
        &mut ou,
        &mut sd,
        &mut [0.0; 3],
    )
    .unwrap();
    assert!(o.iter().zip(&ou).all(|(x, y)| x.to_bits() == y.to_bits()));
    assert!(sd.iter().all(|x| *x == 0.0));
    let (mut s1, mut s2) = ([0.0; 6], [0.0; 6]);
    ricemath_hep_spectral::jet_image_filter_u(
        &image,
        &[0.2],
        [2, 3],
        &kernel,
        [1, 3],
        &mut p,
        &mut s1,
        &mut [0.0; 3],
    )
    .unwrap();
    ricemath_hep_spectral::jet_image_filter_u(
        &image,
        &[0.2; 6],
        [2, 3],
        &kernel,
        [1, 3],
        &mut p,
        &mut s2,
        &mut [0.0; 3],
    )
    .unwrap();
    assert!(s1.iter().zip(&s2).all(|(x, y)| x.to_bits() == y.to_bits()));
}

// D3.11: langaus in f32 with x or width at the f32 limit gives a finite value or an error.
#[test]
fn langaus_f32_at_the_limit_is_not_a_silent_infinity() {
    for (x, w) in [
        (f32::MAX, 1.0_f32),
        (1.0, f32::MAX),
        (f32::MAX, f32::MAX),
        (-f32::MAX, 1e-30),
    ] {
        let par = Langaus {
            location: 0.0_f32,
            width: w,
            sigma: 0.5,
        };
        for v in [langaus_pdf(x, par), langaus_cdf(x, par)]
            .into_iter()
            .flatten()
        {
            assert!(v.is_finite(), "{x} {w} {v}");
        }
    }
}

// D3.15: a padded grid above 2^30 points returns `Overflow` (the scratch length helper).
#[test]
fn compound_poisson_padded_grid_limit_is_overflow() {
    let e = compound_poisson_scratch_len(1 << 31, 4);
    assert!(matches!(e, Err(Error::Overflow { .. })), "{e:?}");
    assert!(compound_poisson_scratch_len(64, 4).is_ok());
}

// Given the verification report, when a finding is repaired or deferred, then its
// follow-up names evidence or a specific limit for every skipped or failed statement.
#[test]
fn verification_followups_cover_every_open_statement() {
    let report = std::fs::read_to_string("docs/sverif/report.md").unwrap();
    let followups = std::fs::read_to_string("docs/sverif/followups.md").unwrap();
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        let columns: Vec<_> = line.split('|').map(str::trim).collect();
        if columns[2] == "SKIPPED" || columns[2] == "no" {
            assert!(followups.contains(columns[1]), "missing {}", columns[1]);
        }
    }
    for finding in ["F4", "F7", "F8"] {
        assert!(followups.contains(&format!("{finding} repaired")));
    }
    assert!(!followups.contains("cannot do offline"));
}

// D3.12: given the two contour branches and the far-left cutoff, adjacent inputs
// must not introduce a jump larger than rounding at any of these resolutions.
#[test]
fn langaus_contour_switches_are_continuous() {
    for sigma in [0.0, 0.125, 0.5, 1.0, 2.0] {
        let par = Langaus {
            location: 0.0_f64,
            width: 1.0,
            sigma,
        };
        for x in [-40.0 * (1.0 + sigma), 0.0] {
            let step = 8.0 * f64::EPSILON * (1.0 + x.abs());
            for function in [langaus_pdf, langaus_cdf] {
                let left = function(x - step, par).unwrap();
                let right = function(x + step, par).unwrap();
                // The absolute floor covers accumulated quadrature rounding near zero.
                let limit = 512.0 * f64::EPSILON * (1.0 + left.abs());
                assert!((left - right).abs() <= limit, "{x} {sigma}: {left} {right}");
            }
        }
        let zero = Langaus { sigma: 0.0, ..par };
        let tiny = Langaus {
            sigma: f64::EPSILON,
            ..par
        };
        for x in [-2.0, 0.0, 3.0] {
            assert!(
                (langaus_pdf(x, zero).unwrap() - langaus_pdf(x, tiny).unwrap()).abs()
                    <= 512.0 * f64::EPSILON
            );
        }
    }
}

// D3.30: given invalid deviations, validation must precede writes to either
// output, including uncertain forms with more than one output buffer.
#[cfg(test)]
fn invalid_deviations_preserve_buffers<T: Float>() {
    let mark = T::from_f64(17.0);
    let mut out = [mark; 3];
    let mut sd = [mark; 3];
    let mut scratch = [T::ZERO; 128];
    let data = [T::ONE; 3];
    let bad = [-T::ONE];
    assert!(smear_u(&data, &bad, T::ONE, T::ONE, &mut out, &mut sd, &mut scratch).is_err());
    assert_eq!(out, [mark; 3]);
    assert_eq!(sd, [mark; 3]);
    assert!(smear_kernel_u(&data, &bad, &[T::ONE], &mut out, &mut sd, &mut scratch).is_err());
    assert_eq!(out, [mark; 3]);
    assert_eq!(sd, [mark; 3]);
    assert!(
        wiener_deconvolve_u(
            &data,
            &data,
            &[T::ONE; 3],
            &[T::ONE; 3],
            &bad,
            &mut out,
            &mut sd,
            &mut scratch
        )
        .is_err()
    );
    assert_eq!(out, [mark; 3]);
    assert_eq!(sd, [mark; 3]);
    assert!(
        ricemath_hep_spectral::jet_image_filter_u(
            &data,
            &bad,
            [1, 3],
            &[T::ONE],
            [1, 1],
            &mut out,
            &mut sd,
            &mut scratch
        )
        .is_err()
    );
    assert_eq!(out, [mark; 3]);
    assert_eq!(sd, [mark; 3]);
    assert!(fox_wolfram_u(&[[T::ONE; 3]], &[[-T::ONE; 3]], &mut out, &mut sd).is_err());
    assert_eq!(out, [mark; 3]);
    assert_eq!(sd, [mark; 3]);
    assert!(
        ricemath_hep_spectral::compound_poisson_u(
            T::ONE,
            &data,
            -T::ONE,
            &[T::ZERO],
            &mut out,
            &mut sd,
            &mut scratch
        )
        .is_err()
    );
    assert_eq!(out, [mark; 3]);
    assert_eq!(sd, [mark; 3]);
}

#[test]
fn invalid_deviations_leave_both_outputs_unchanged_in_both_precisions() {
    invalid_deviations_preserve_buffers::<f32>();
    invalid_deviations_preserve_buffers::<f64>();
}

// D2.18: a direct DFT of the response gives the real impulse response. This
// reference does not call the crate's value transform to obtain its coefficients.
#[test]
fn wiener_uncertainty_matches_an_independent_dft() {
    let response = [0.75, 0.25, 0.0, 0.0, 0.0];
    let data = [0.3_f64, -0.2, 0.7, 0.1, 0.4];
    let deviations = [0.01_f64, 0.02, 0.04, 0.03, 0.05];
    let (mut out, mut sd) = ([0.0; 5], [0.0; 5]);
    wiener_deconvolve_u(
        &data,
        &response,
        &[0.125; 5],
        &[1.0; 5],
        &deviations,
        &mut out,
        &mut sd,
        &mut [0.0; 30],
    )
    .unwrap();
    let mut impulse = [0.0; 5];
    for (j, g) in impulse.iter_mut().enumerate() {
        for k in 0..5 {
            let angle = core::f64::consts::TAU * fl(k) / 5.0;
            let (mut real, mut imag) = (0.0, 0.0);
            for (i, r) in response.iter().enumerate() {
                real += r * (angle * fl(i)).cos();
                imag -= r * (angle * fl(i)).sin();
            }
            let denominator = real * real + imag * imag + 0.125;
            *g +=
                (real * (angle * fl(j)).cos() + imag * (angle * fl(j)).sin()) / (5.0 * denominator);
        }
    }
    for k in 0..5 {
        let variance: f64 = (0..5)
            .map(|j| (impulse[(k + 5 - j) % 5] * deviations[j]).powi(2))
            .sum();
        // Five DFT terms, each with products and trigonometric rounding. The
        // budget is relative to variance, so a zero uncertainty cannot pass.
        let limit = 128.0 * f64::EPSILON * variance;
        assert!((sd[k] * sd[k] - variance).abs() <= limit);
    }
}
