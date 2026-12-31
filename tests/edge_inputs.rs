//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_hep_spectral::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

#[cfg(target_pointer_width = "64")]
const TOO_LARGE_FOR_U32: usize = 1 << 32;
#[cfg(target_pointer_width = "32")]
const TOO_LARGE_FOR_U32: usize = u32::MAX as usize;

/// The edge values of a count: 0, one, the largest values of the types, and a value that does not fit in `u32`.
const COUNTS: [usize; 8] = [
    0,
    1,
    2,
    usize::MAX,
    usize::MAX - 1,
    usize::MAX / 2 + 1,
    u32::MAX as usize,
    TOO_LARGE_FOR_U32,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

/// Puts each edge count in the count argument, with good numbers in the others.
fn count_sweep<R: Debug, E: Debug>(name: &str, call: impl Fn(usize) -> Result<R, E>) {
    for n in COUNTS {
        let result = catch_unwind(AssertUnwindSafe(|| call(n)));
        let result = result.unwrap_or_else(|_| panic!("panic in {name}({n})"));
        if let Ok(value) = result {
            let text = format!("{value:?}");
            assert!(!text.contains("NaN"), "{name}({n}) gave {text}");
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A call that fills `out`: the buffer is a part of the result.
fn filled<const M: usize, R>(
    call: impl FnOnce(&mut [f64; M]) -> Result<R, Error>,
) -> Result<[f64; M], Error> {
    let mut out = [0.0; M];
    call(&mut out).map(|_| out)
}

fn langaus(location: f64, width: f64, sigma: f64) -> Langaus<f64> {
    Langaus {
        location,
        width,
        sigma,
    }
}

fn limits(tolerance: f64, t_max: f64, max_panels: usize) -> InversionLimits<f64> {
    InversionLimits {
        tolerance,
        t_max,
        max_panels,
    }
}

fn phi(t: f64) -> (f64, f64) {
    (libm::exp(-0.37 * t * t), 0.0)
}

#[test]
fn energy_loss() {
    sweeps! {
        langaus_pdf(x = 0.9, l = 1.37, w = 0.213, s = 0.07) => langaus_pdf(x, langaus(l, w, s));
        langaus_cdf(x = 0.9, l = 1.37, w = 0.213, s = 0.07) => langaus_cdf(x, langaus(l, w, s));
        langaus_mode(l = 1.37, w = 0.213, s = 0.07) => langaus_mode(langaus(l, w, s));
    }
}

#[test]
fn inversion_and_transverse() {
    sweeps! {
        density_at(x = 0.37, tol = 1.0e-9, t = 40.0) => density_at(phi, x, &limits(tol, t, 200));
        distribution_at(x = 0.37, tol = 1.0e-9, t = 40.0) => distribution_at(phi, x, &limits(tol, t, 200));
        transverse_momentum(q = 1.3, step = 0.01) => transverse_momentum(|b: f64| libm::exp(-0.7 * b * b), q, step, 256);
    }
    count_sweep("density_at.max_panels", |n| {
        density_at(phi, 0.37, &limits(1.0e-9, 40.0, n.min(300)))
    });
    count_sweep("transverse_momentum.terms", |n| {
        transverse_momentum(|b: f64| libm::exp(-b * b), 1.3, 0.01, n.min(4096))
    });
}

#[test]
fn event_shapes() {
    sweeps! {
        fox_wolfram(a = 31.7, b = -4.3, c = 12.9) => filled::<6, _>(|out| fox_wolfram(&[[a, b, c], [1.0, 2.0, 3.0], [-2.0, 0.5, 1.0]], out));
        thrust(a = 31.7, b = -4.3, c = 12.9) => thrust(&[[a, b, c], [1.0, 2.0, 3.0], [-2.0, 0.5, 1.0]]);
        sphericity(a = 31.7, b = -4.3, c = 12.9) => sphericity(&[[a, b, c], [1.0, 2.0, 3.0], [-2.0, 0.5, 1.0]]);
        linear_tensor(a = 31.7, b = -4.3, c = 12.9) => linear_tensor(&[[a, b, c], [1.0, 2.0, 3.0], [-2.0, 0.5, 1.0]]);
        event_isotropy(a = 31.7, b = -4.3, c = 12.9) => {
            let mut work = [0.0; 8];
            event_isotropy(&[[a, b, c], [1.0, 2.0, 3.0], [-2.0, 0.5, 1.0]], 16, RingMetric::Arc, &mut work)
        };
    }
    count_sweep("event_isotropy.ring_points", |n| {
        let mut work = [0.0; 8];
        event_isotropy(
            &[[3.0, 1.0, 0.0], [-1.0, 2.0, 0.5], [0.5, -2.0, 1.0]],
            n,
            RingMetric::Arc,
            &mut work,
        )
    });
    count_sweep("event_isotropy_work_len", |n| {
        Ok::<_, Error>(event_isotropy_work_len(n))
    });
}

#[test]
fn images_and_pileup() {
    sweeps! {
        jet_image_filter(a = 0.13, b = 0.71, c = 0.29, d = 0.5) => filled::<6, _>(|out| jet_image_filter(&[a, 0.5, b, 0.3, c, 0.7], [2, 3], &[0.2, d, 0.2], [1, 3], out, &mut [0.0; 3]));
        compound_poisson(m = 1.37, p = 0.713, q = 0.287) => filled::<8, _>(|out| compound_poisson(m, &[0.0, p, q], out, &mut [0.0; 64]));
        compound_poisson_panjer(m = 1.37, p = 0.713, q = 0.287) => filled::<8, _>(|out| compound_poisson_panjer(m, &[0.0, p, q], out));
    }
    count_sweep("compound_poisson_scratch_len.n", |n| {
        compound_poisson_scratch_len(n, 3)
    });
    count_sweep("compound_poisson_scratch_len.single_len", |n| {
        compound_poisson_scratch_len(8, n)
    });
}

#[test]
fn smearing_and_waveforms() {
    sweeps! {
        smear(a = 0.3, b = 1.7, step = 0.1, res = 0.07) => filled::<8, _>(|out| smear(&[0.0, a, b, 0.9, 0.4, 0.07, 0.0, 0.0], step, res, out, &mut [0.0; 512]));
        smear_kernel(a = 0.3, b = 0.6, c = 0.2) => filled::<8, _>(|out| smear_kernel(&[0.0, a, 1.7, 0.9, 0.4, 0.07, 0.0, 0.0], &[b, c, 0.2], out, &mut [0.0; 512]));
        smear_scratch_len(step = 0.1, res = 0.07) => smear_scratch_len(16, step, res);
        wiener_deconvolve(a = 0.1, b = 0.6, c = 0.01, d = 1.0) => filled::<4, _>(|out| wiener_deconvolve(&[a, 0.9, 0.31, 0.07], &[b, 0.3, 0.1, 0.0], &[c, 0.02, 0.013, 0.017], &[d, 0.7, 0.4, 0.3], out, &mut [0.0; 64]));
    }
    count_sweep("smear_scratch_len.n", |n| smear_scratch_len(n, 0.1, 0.07));
    count_sweep("smear_kernel_scratch_len.n", |n| {
        smear_kernel_scratch_len(n, 3)
    });
    count_sweep("smear_kernel_scratch_len.kernel_len", |n| {
        smear_kernel_scratch_len(16, n)
    });
}

#[test]
fn pulses_and_tune() {
    sweeps! {
        optimal_filter(a = 0.1, b = -0.23, c = 0.13, d = 0.93) => {
            let (mut w, mut t) = ([0.0; 2], [0.0; 2]);
            optimal_filter(&[a, 0.9], &[b, 0.31], &[1.1, c, c, d], &mut w, &mut t, &mut [0.0; 16]).map(|r| (r, w, t))
        };
        apply_filter(a = 0.12, b = 0.83, c = 0.31, d = 0.07) => apply_filter(&[a, b], &[c, 0.5], &[d, 0.2]);
        beam_tune(a = 0.0, b = 0.31, c = 0.59) => {
            let mut work = [0.0; 8];
            beam_tune(&[a, b, c, 0.81, 0.95, 0.99, 0.91, 0.77], &mut work)
        };
    }
}

/// Empty lists and lists of a wrong length: an error, never a panic.
#[test]
fn empty_lists_and_wrong_lengths() {
    let mut big = [0.0; 64];
    let mut out = [0.0; 4];
    let kernel = [0.2, 0.6, 0.2];
    let data = [0.1, 0.9, 0.3, 0.7];
    let results = [
        ("fox_wolfram", fox_wolfram(&[], &mut out).is_err()),
        (
            "fox_wolfram out",
            fox_wolfram(&[[1.0, 2.0, 3.0]], &mut []).is_err(),
        ),
        ("thrust", thrust::<f64>(&[]).is_err()),
        ("sphericity", sphericity::<f64>(&[]).is_err()),
        ("linear_tensor", linear_tensor::<f64>(&[]).is_err()),
        (
            "event_isotropy",
            event_isotropy(&[], 8, RingMetric::Arc, &mut big).is_err(),
        ),
        (
            "event_isotropy work",
            event_isotropy(&[[1.0, 2.0, 3.0]], 8, RingMetric::Arc, &mut []).is_err(),
        ),
        (
            "jet_image_filter",
            jet_image_filter(&[], [0, 0], &kernel, [1, 3], &mut [], &mut []).is_err(),
        ),
        (
            "jet_image_filter shape",
            jet_image_filter(&data, [3, 3], &kernel, [1, 3], &mut big, &mut [0.0; 3]).is_err(),
        ),
        (
            "compound_poisson",
            compound_poisson(1.0, &[], &mut out, &mut big).is_err(),
        ),
        (
            "compound_poisson out",
            compound_poisson(1.0, &kernel, &mut [], &mut big).is_err(),
        ),
        (
            "compound_poisson scratch",
            compound_poisson(1.0, &kernel, &mut out, &mut []).is_err(),
        ),
        (
            "compound_poisson_panjer",
            compound_poisson_panjer(1.0, &[], &mut out).is_err(),
        ),
        (
            "compound_poisson_panjer out",
            compound_poisson_panjer(1.0, &kernel, &mut []).is_err(),
        ),
    ];
    for (name, is_error) in results {
        assert!(is_error, "{name}: a wrong length gave no error");
    }
}

/// Empty lists and lists of a wrong length, second part: an error, never a panic.
#[test]
fn empty_lists_and_wrong_lengths_filters() {
    let mut big = [0.0; 64];
    let mut out = [0.0; 4];
    let kernel = [0.2, 0.6, 0.2];
    let data = [0.1, 0.9, 0.3, 0.7];
    let results = [
        ("smear", smear(&[], 0.1, 0.1, &mut [], &mut big).is_err()),
        (
            "smear out",
            smear(&data, 0.1, 0.1, &mut [], &mut big).is_err(),
        ),
        (
            "smear scratch",
            smear(&data, 0.1, 0.1, &mut out, &mut []).is_err(),
        ),
        (
            "smear_kernel",
            smear_kernel(&data, &[], &mut out, &mut big).is_err(),
        ),
        (
            "smear_kernel out",
            smear_kernel(&data, &kernel, &mut [], &mut big).is_err(),
        ),
        (
            "wiener_deconvolve",
            wiener_deconvolve(&[], &[], &[], &[], &mut [], &mut big).is_err(),
        ),
        (
            "wiener_deconvolve response",
            wiener_deconvolve(&data, &kernel, &data, &data, &mut out, &mut big).is_err(),
        ),
        (
            "optimal_filter",
            optimal_filter::<f64>(&[], &[], &[], &mut [], &mut [], &mut []).is_err(),
        ),
        (
            "optimal_filter covariance",
            optimal_filter(&data, &data, &kernel, &mut out, &mut [0.0; 4], &mut big).is_err(),
        ),
        ("apply_filter", apply_filter::<f64>(&[], &[], &[]).is_err()),
        (
            "apply_filter weights",
            apply_filter(&data, &kernel, &data).is_err(),
        ),
        ("beam_tune", beam_tune::<f64>(&[], &mut []).is_err()),
        ("beam_tune work", beam_tune(&data, &mut []).is_err()),
    ];
    for (name, is_error) in results {
        assert!(is_error, "{name}: a wrong length gave no error");
    }
}
