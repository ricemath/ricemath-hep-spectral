//! The seed functions against the fixtures.

#[cfg(test)]
mod common;

use ricemath_hep_spectral::{Float, fox_wolfram};

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("fox_wolfram") {
        let parts: Vec<f64> = common::list(r.args[0]);
        let vector = |p: &[f64]| [0, 1, 2].map(|i| T::from_f64(p[i]));
        let momenta: Vec<[T; 3]> = parts.chunks(3).map(vector).collect();
        let mut out = [T::ZERO; 7];
        let got = fox_wolfram(&momenta, &mut out);
        if !r.error.is_empty() {
            assert_eq!(common::kind(&got.unwrap_err()), r.error);
            continue;
        }
        got.unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let limit = 64.0 * T::EPSILON.to_f64();
        for (g, e) in out.iter().zip(expected) {
            assert!((g.to_f64() - e).abs() <= limit, "{g} {e}");
        }
    }
}

#[test]
fn fox_wolfram_replays_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn input_rules() {
    let mut out = [7.0; 2];
    assert!(fox_wolfram(&[], &mut out).is_err());
    assert!(fox_wolfram(&[[0.0; 3]], &mut out).is_err());
    assert!(fox_wolfram(&[[f64::NAN, 0.0, 0.0]], &mut out).is_err());
    assert_eq!(out, [7.0; 2]);
    assert!(fox_wolfram(&[[1.0; 3]], &mut []).is_err());
}
