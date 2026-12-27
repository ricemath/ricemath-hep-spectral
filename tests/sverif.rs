//! SVERIF check of release 0.1: fresh oracle points and the edges of docs/sverif/dod.md.
//!
//! The points are in `tests/sverif/generated/fresh_points.tsv` (made by
//! `tools/sverif/fresh_points.py`). A test with `#[ignore]` names a finding of
//! `docs/sverif/report.md` that fails with the code of today.

#[cfg(test)]
mod common;

use ricemath_hep_spectral::{
    Error, Float, InversionLimits, Langaus, RingMetric, apply_filter, beam_tune, compound_poisson,
    compound_poisson_panjer, compound_poisson_scratch_len, density_at, distribution_at,
    event_isotropy, event_isotropy_work_len, fox_wolfram, fox_wolfram_u, jet_image_filter,
    langaus_cdf, langaus_pdf, linear_tensor, optimal_filter, smear, smear_kernel,
    smear_kernel_scratch_len, smear_scratch_len, sphericity, thrust, transverse_momentum,
    wiener_deconvolve,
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
