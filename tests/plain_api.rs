//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_hep_spectral::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

/// Four particles, `[px, py, pz]`.
const JET: [[f64; 3]; 4] = [
    [31.7, -4.3, 12.9],
    [-12.31, 20.07, -3.3],
    [-8.9, -17.4, 5.15],
    [1.77, 3.9, -14.6],
];

fn pdf(t: f64) -> (f64, f64) {
    (libm::exp(-0.37 * t * t), 0.0)
}

const LIMITS: InversionLimits<f64> = InversionLimits {
    tolerance: 1.0e-9,
    t_max: 40.0,
    max_panels: 200,
};

const LANDAU: Langaus<f64> = Langaus {
    location: 1.37,
    width: 0.213,
    sigma: 0.0731,
};

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        langaus_pdf(0.917, LANDAU);
        langaus_pdf(2.31, LANDAU);
        langaus_pdf(-0.43, LANDAU);
        langaus_cdf(0.917, LANDAU);
        langaus_cdf(2.31, LANDAU);
        langaus_cdf(1.1, Langaus { location: 1.37, width: 0.213, sigma: 0.0 });
        langaus_mode(LANDAU);
        langaus_mode(Langaus { location: 0.61, width: 0.0417, sigma: 0.0 });
        with(&[0.0; 6], |out| fox_wolfram(&JET, out));
        with(&[0.0; 6], |out| fox_wolfram(&JET[..2], out));
        with(&[0.0; 12], |out| jet_image_filter(&[0.13, 0.71, 0.29, 0.97, 0.53, 0.07, 0.83, 0.41, 0.67, 0.19, 0.59, 0.37],
            [3, 4], &[0.11, 0.62, 0.27, 0.93, 0.31, 0.07, 0.19, 0.43, 0.71], [3, 3], out, &mut [0.0; 4]));
        with(&[0.0; 12], |out| jet_image_filter(&[1.13, 0.71, 0.29, 0.97, 0.53, 0.07, 0.83, 0.41, 0.67, 0.19, 0.59, 0.37],
            [3, 4], &[0.17, 0.66, 0.17], [1, 3], out, &mut [0.0; 4]));
        density_at(pdf, 0.37, &LIMITS);
        density_at(pdf, -1.91, &LIMITS);
        distribution_at(pdf, 0.37, &LIMITS);
        distribution_at(pdf, -1.91, &LIMITS);
        compound_poisson_scratch_len(8, 3);
        compound_poisson_scratch_len(100, 7);
        with(&[0.0; 8], |out| compound_poisson(1.37, &[0.0, 0.713, 0.287], out, &mut [0.0; 64]));
        with(&[0.0; 8], |out| compound_poisson(0.093, &[0.0, 0.512, 0.311, 0.177], out, &mut [0.0; 64]));
        with(&[0.0; 8], |out| compound_poisson_panjer(1.37, &[0.0, 0.713, 0.287], out));
        with(&[0.0; 8], |out| compound_poisson_panjer(0.093, &[0.0, 0.512, 0.311, 0.177], out));
        smear_scratch_len(16, 0.1, 0.07);
        smear_scratch_len(64, 0.031, 0.2);
        smear_kernel_scratch_len(16, 3);
        smear_kernel_scratch_len(100, 11);
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.0; 2], |w| optimal_filter(&[0.1, 0.9], &[0.31, -0.23], &[1.1, 0.13, 0.13, 0.93], &mut [0.0; 2], w, &mut [0.0; 16]));
        with(&[0.0; 2], |w| optimal_filter(&[0.1, 0.9], &[0.31, -0.23], &[1.1, 0.13, 0.13, 0.93], w, &mut [0.0; 2], &mut [0.0; 16]));
        apply_filter(&[0.12, 0.83, 0.41], &[0.31, -0.23, 0.67], &[0.07, 0.19, -0.37]);
        apply_filter(&[1.7, -0.83, 0.141], &[0.0713, 0.23, 0.167], &[0.5, 0.019, -0.37]);
        with(&[0.0; 8], |out| smear(&[0.0, 0.3, 1.7, 0.9, 0.41, 0.07, 0.0, 0.0], 0.1, 0.07, out, &mut [0.0; 512]));
        with(&[0.0; 8], |out| smear(&[0.0, 0.3, 1.7, 0.9, 0.41, 0.07, 0.0, 0.0], 0.13, 0.31, out, &mut [0.0; 512]));
        with(&[0.0; 8], |out| smear_kernel(&[0.0, 0.3, 1.7, 0.9, 0.41, 0.07, 0.0, 0.0], &[0.21, 0.59, 0.2], out, &mut [0.0; 64]));
        with(&[0.0; 8], |out| smear_kernel(&[0.0, 0.3, 1.7, 0.9, 0.41, 0.07, 0.0, 0.0], &[0.0713, 0.4, 0.3, 0.2287, 0.0], out, &mut [0.0; 64]));
        transverse_momentum(|b: f64| libm::exp(-0.7 * b * b), 1.3, 0.001, 4096);
        transverse_momentum(|b: f64| libm::exp(-0.31 * b), 0.37, 0.002, 2048);
        with(&[0.0; 8], |work| beam_tune(&[0.0, 0.31, 0.59, 0.81, 0.95, 0.99, 0.91, 0.77], work));
        with(&[0.0; 8], |work| beam_tune(&[0.1, 0.47, 0.91, -0.13, -0.77, -0.31, 0.62, 0.84], work));
        with(&[0.0; 4], |out| wiener_deconvolve(&[0.1, 0.9, 0.31, 0.07], &[0.6, 0.3, 0.1, 0.0], &[0.01, 0.02, 0.013, 0.017], &[1.0, 0.7, 0.4, 0.3], out, &mut [0.0; 64]));
        with(&[0.0; 4], |out| wiener_deconvolve(&[0.71, 0.19, 0.53, 0.07], &[0.4, 0.4, 0.2, 0.0], &[0.03, 0.01, 0.011, 0.019], &[1.3, 0.77, 0.43, 0.31], out, &mut [0.0; 64]));
        thrust(&JET);
        thrust(&JET[..3]);
        sphericity(&JET);
        sphericity(&JET[1..]);
        linear_tensor(&JET);
        linear_tensor(&JET[..3]);
        event_isotropy_work_len(4);
        event_isotropy_work_len(1000);
        with(&[0.0; 8], |work| event_isotropy(&JET, 64, RingMetric::Arc, work));
        with(&[0.0; 8], |work| event_isotropy(&JET[..3], 17, RingMetric::Arc, work));
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
