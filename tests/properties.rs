//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_hep_spectral::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    law_cases(seed, CASES, limits, check);
}

/// Runs a law with a chosen number of cases, for the laws that cost more.
fn law_cases<const N: usize>(
    seed: u64,
    cases: u32,
    limits: [(f64, f64); N],
    check: impl Fn([f64; N]),
) {
    let mut random = Random(seed);
    for _ in 0..cases {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0e-300),
        "{what}: {got:e}, not {want:e}"
    );
}

fn near(what: &str, got: f64, want: f64, limit: f64) {
    assert!((got - want).abs() <= limit, "{what}: {got:e}, not {want:e}");
}

/// Three particles from nine numbers.
fn event(a: [f64; 9]) -> [[f64; 3]; 3] {
    [[a[0], a[1], a[2]], [a[3], a[4], a[5]], [a[6], a[7], a[8]]]
}

const EVENT: [(f64, f64); 9] = [(-50.0, 50.0); 9];

#[test]
fn landau_scale_law_and_order() {
    // The location-scale law: cdf(a + b x; a + b l, b w, b s) = cdf(x; l, w, s). Rounding of the
    // arguments limits it, so the tolerance is 1e-9 (the pdf is exact to 7e-14 in the docs).
    law(
        3,
        [
            (-2.0, 4.0),
            (-1.0, 3.0),
            (0.05, 1.5),
            (0.0, 0.5),
            (-5.0, 5.0),
            (0.5, 4.0),
        ],
        |[x, l, w, s, a, b]| {
            let base = langaus_cdf(
                x,
                Langaus {
                    location: l,
                    width: w,
                    sigma: s,
                },
            )
            .unwrap();
            let moved = langaus_cdf(
                a + b * x,
                Langaus {
                    location: a + b * l,
                    width: b * w,
                    sigma: b * s,
                },
            )
            .unwrap();
            near("scaled cdf", moved, base, 1.0e-9);
            assert!((0.0..=1.0 + 1e-12).contains(&base), "cdf {base}");
            let pdf = langaus_pdf(
                x,
                Langaus {
                    location: l,
                    width: w,
                    sigma: s,
                },
            )
            .unwrap();
            assert!(pdf >= 0.0, "pdf {pdf}");
        },
    );
    law(
        4,
        [(-2.0, 4.0), (0.0, 3.0), (0.05, 1.5), (0.0, 0.5)],
        |[x, d, w, s]| {
            let p = Langaus {
                location: 1.0,
                width: w,
                sigma: s,
            };
            let (low, high) = (langaus_cdf(x, p).unwrap(), langaus_cdf(x + d, p).unwrap());
            assert!(low <= high + 1.0e-12, "cdf falls: {low} then {high}");
        },
    );
}

#[test]
fn event_shapes_do_not_depend_on_the_unit() {
    law_cases(
        5,
        300,
        [
            (0.01, 100.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
        ],
        |[k, a, b, c, d, e, f, g, h, i]| {
            let p = event([a, b, c, d, e, f, g, h, i]);
            let q = event([a, b, c, d, e, f, g, h, i].map(|v| v * k));
            let (t, u) = (thrust(&p).unwrap(), thrust(&q).unwrap());
            assert!(
                (0.5 - 1e-12..=1.0 + 1e-12).contains(&t.thrust),
                "thrust {}",
                t.thrust
            );
            close("thrust", u.thrust, t.thrust, 1.0e-12);
            let (s, r) = (sphericity(&p).unwrap(), sphericity(&q).unwrap());
            close("sphericity", r.sphericity, s.sphericity, 1.0e-10);
            let work = &mut [0.0; 6];
            let w = &mut [0.0; 6];
            if let (Ok(x), Ok(y)) = (
                event_isotropy(&p, 32, RingMetric::Arc, work),
                event_isotropy(&q, 32, RingMetric::Arc, w),
            ) {
                close("isotropy", y, x, 1.0e-10);
            }
        },
    );
}

#[test]
fn fox_wolfram_starts_with_one_and_stays_in_range() {
    law_cases(6, 500, EVENT, |a| {
        let p = event(a);
        let mut out = [0.0; 6];
        if fox_wolfram(&p, &mut out).is_ok() {
            near("H0", out[0], 1.0, 1.0e-12);
            assert!(
                out.iter().all(|h| (-1.0e-12..=1.0 + 1.0e-12).contains(h)),
                "{out:?}"
            );
        }
    });
}

#[test]
fn a_delta_kernel_leaves_an_image_and_a_curve_unchanged() {
    law(
        7,
        [
            (0.0, 5.0),
            (0.0, 5.0),
            (0.0, 5.0),
            (0.0, 5.0),
            (0.0, 5.0),
            (0.0, 5.0),
        ],
        |a| {
            let mut out = [0.0; 6];
            jet_image_filter(&a, [2, 3], &[1.0], [1, 1], &mut out, &mut [0.0; 3]).unwrap();
            assert_eq!(out, a);
            let density = [0.0, 0.0, 0.0, a[0], a[1], a[2], a[3], 0.0, 0.0, 0.0];
            let mut got = [0.0; 10];
            smear_kernel(&density, &[0.0, 1.0, 0.0], &mut got, &mut [0.0; 512]).unwrap();
            for (g, d) in got.iter().zip(density) {
                near("smear_kernel", *g, d, 1.0e-13);
            }
            // The Gauss kernel has a width of 2 samples, so its spectrum is resolved; the tail beyond 18
            // samples is below 1e-12 of the area.
            let mut wide_density = [0.0; 40];
            wide_density[18..22].copy_from_slice(&a[..4]);
            let mut wide = [0.0; 40];
            smear(&wide_density, 0.1, 0.2, &mut wide, &mut [0.0; 1024]).unwrap();
            near(
                "area kept",
                wide.iter().sum::<f64>(),
                a[..4].iter().sum::<f64>(),
                1.0e-10,
            );
        },
    );
}

#[test]
fn the_tune_of_a_sine_is_found() {
    law_cases(12, 200, [(0.05, 0.45), (0.0, 6.0)], |[tune, phase]| {
        let turns: [f64; 128] =
            core::array::from_fn(|n| libm::cos(core::f64::consts::TAU * tune * n as f64 + phase));
        let found = beam_tune(&turns, &mut [0.0; 128]).unwrap();
        near("tune", found, tune, 1.0e-5);
    });
}

#[test]
fn deconvolution_with_a_delta_response_and_no_noise_gives_the_data() {
    law(
        13,
        [(-3.0, 3.0), (-3.0, 3.0), (-3.0, 3.0), (-3.0, 3.0)],
        |data| {
            let mut out = [0.0; 4];
            wiener_deconvolve(
                &data,
                &[1.0, 0.0, 0.0, 0.0],
                &[0.0; 4],
                &[1.0; 4],
                &mut out,
                &mut [0.0; 64],
            )
            .unwrap();
            for (o, d) in out.iter().zip(data) {
                near("data", *o, d, 1.0e-12);
            }
        },
    );
}
