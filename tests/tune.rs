//! Tune fixtures, invariance, input rules and uncertainty.
#[cfg(test)]
mod common;
use ricemath_hep_spectral::{Error, Float, beam_tune, beam_tune_u};

#[cfg(test)]
fn signal<T: Float>(n: u32, tune: f64, phase: f64) -> Vec<T> {
    (0..n)
        .map(|j| {
            T::from_f64(libm::cos(
                core::f64::consts::TAU * (tune * f64::from(j) + phase),
            ))
        })
        .collect()
}

#[cfg(test)]
fn replay<T: Float>() {
    for row in common::rows("beam_tune") {
        let n: u32 = row.args[0].parse().unwrap();
        let phase: f64 = row.args[1].parse().unwrap();
        if !row.error.is_empty() {
            let x = signal::<T>(n, 0.0, phase);
            let got = beam_tune(&x, &mut vec![T::ZERO; x.len()]);
            assert_eq!(common::kind(&got.unwrap_err()), row.error);
            continue;
        }
        let want: f64 = row.value.parse().unwrap();
        let scale: f64 = row.scale.parse().unwrap();
        let x = signal::<T>(n, want, phase);
        let mut work = vec![T::ZERO; x.len()];
        let got = beam_tune(&x, &mut work).unwrap();
        let error = (got.to_f64() - want).abs();
        assert!(
            error <= (32.0 * T::EPSILON.to_f64()).max(1e-6) * scale,
            "n={n}: {got} {want} error={error}"
        );
        println!("turns={n}, tune={want}, absolute error={error:.3e}");
    }
}

#[test]
fn fixtures_in_both_precisions() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn scaled_signals_have_the_same_tune() {
    for n in [33, 79, 137] {
        let x = signal::<f64>(n, 0.2317, 0.37);
        let mut w = vec![0.0; x.len()];
        let base = beam_tune(&x, &mut w).unwrap();
        for scale in [-7.0, 0.001, 1e150, 1e-150] {
            let scaled: Vec<f64> = x.iter().map(|v| v * scale).collect();
            let got = beam_tune(&scaled, &mut w).unwrap();
            assert!((base - got).abs() < 1e-12, "{n} {scale}: {base} {got}");
        }
    }
}

#[cfg(test)]
fn named<R: core::fmt::Debug>(result: Result<R, Error>) -> &'static str {
    match result {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
        other => panic!("{other:?}"),
    }
}

#[test]
fn invalid_samples_and_short_work_name_the_argument() {
    let mut w = [0.0; 16];
    for x in [
        &[][..],
        &[1.0, 2.0, 3.0][..],
        &[f64::NAN; 16][..],
        &[f64::INFINITY; 16][..],
        &[0.0; 16][..],
    ] {
        assert_eq!(named(beam_tune(x, &mut w)), "turns");
    }
    assert_eq!(named(beam_tune(&[1.0; 16], &mut w[..15])), "work");
    for amplitude in [f64::MAX, f64::MIN_POSITIVE] {
        let x: Vec<f64> = signal::<f64>(16, 0.2, 0.1)
            .iter()
            .map(|x| x * amplitude)
            .collect();
        assert!(beam_tune(&x, &mut w).unwrap().is_finite());
    }
}

#[test]
fn invalid_standard_deviations_name_std_dev() {
    let x = signal::<f64>(16, 0.2, 0.1);
    for sd in [
        vec![],
        vec![0.1; 2],
        vec![-1.0],
        vec![f64::NAN],
        vec![f64::INFINITY],
    ] {
        assert_eq!(named(beam_tune_u(&x, &sd, &mut [0.0; 16])), "std_dev");
    }
}

#[cfg(test)]
fn uniform(state: &mut u64) -> f64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (f64::from(u32::try_from(*state >> 32).unwrap()) + 0.5) / 4_294_967_296.0
}

#[test]
fn uncertainty_matches_monte_carlo_and_value_bits() {
    let x = signal::<f64>(64, 0.2137, 0.13);
    let mut w = [0.0; 64];
    let base = beam_tune(&x, &mut w).unwrap();
    let sd: Vec<f64> = (0..64)
        .map(|j| 0.001 * (1.0 + f64::from(j) / 64.0))
        .collect();
    let (value, predicted) = beam_tune_u(&x, &sd, &mut w).unwrap();
    assert_eq!(base.to_bits(), value.to_bits());
    assert_eq!(beam_tune_u(&x, &[0.0], &mut w).unwrap().1, 0.0);
    assert_eq!(beam_tune_u(&x, &[0.0; 64], &mut w).unwrap().1, 0.0);
    let mut state = 9817_u64;
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..400 {
        let noisy: Vec<f64> = x
            .iter()
            .zip(&sd)
            .map(|(v, s)| {
                let z = libm::sqrt(-2.0 * libm::log(uniform(&mut state)))
                    * libm::cos(core::f64::consts::TAU * uniform(&mut state));
                v + s * z
            })
            .collect();
        let delta = beam_tune(&noisy, &mut w).unwrap() - base;
        sum += delta;
        sum2 += delta * delta;
    }
    let measured = libm::sqrt((sum2 - sum * sum / 400.0) / 399.0);
    assert!(
        (measured / predicted - 1.0).abs() < 0.15,
        "{measured} {predicted}"
    );
    let x32: Vec<f32> = x.iter().map(|v| f32::from_f64(*v)).collect();
    let plain32 = beam_tune(&x32, &mut [0.0; 64]).unwrap();
    let (value32, std32) = beam_tune_u(&x32, &[0.001], &mut [0.0; 64]).unwrap();
    assert_eq!(plain32.to_bits(), value32.to_bits());
    assert!(std32 > 0.0);
}

#[test]
fn sample_derivatives_match_finite_differences() {
    let x = signal::<f64>(47, 0.1932, 0.23);
    let mut work = vec![0.0; x.len() + 3];
    let mut sd = vec![0.0; x.len()];
    for j in [0, 1, 13, 25, 46] {
        sd.fill(0.0);
        sd[j] = 1.0;
        let predicted = beam_tune_u(&x, &sd, &mut work).unwrap().1;
        let mut plus = x.clone();
        let mut minus = x.clone();
        plus[j] += 1e-4;
        minus[j] -= 1e-4;
        let derivative =
            (beam_tune(&plus, &mut work).unwrap() - beam_tune(&minus, &mut work).unwrap()) / 2e-4;
        assert!(
            (predicted - derivative.abs()).abs() < 1e-9,
            "{j}: {predicted} {derivative}"
        );
    }
    let broadcast = beam_tune_u(&x, &[0.03], &mut work).unwrap();
    let per_sample = beam_tune_u(&x, &vec![0.03; x.len()], &mut work).unwrap();
    assert_eq!(broadcast, per_sample);
    assert_eq!(&work[x.len()..], &[0.0; 3]);
}

#[test]
fn boundary_lines_and_competing_lines() {
    for n in [4, 17, 62] {
        let mut work = vec![0.0; n];
        let dc = vec![1.0; n];
        let nyquist: Vec<f64> = (0..n)
            .map(|j| if j % 2 == 0 { 1.0 } else { -1.0 })
            .collect();
        assert!(beam_tune(&dc, &mut work).unwrap() < 1e-8);
        assert!((beam_tune(&nyquist, &mut work).unwrap() - 0.5).abs() < 1e-8);
    }
    let n = 127;
    let a = signal::<f64>(n, 0.17, 0.2);
    let b = signal::<f64>(n, 0.39, 0.3);
    let mix: Vec<f64> = a.iter().zip(b).map(|(a, b)| a + 0.3 * b).collect();
    assert!((beam_tune(&mix, &mut vec![0.0; mix.len()]).unwrap() - 0.17).abs() < 1e-6);
    assert_eq!(
        named(beam_tune_u(&[1.0; 16], &[0.1], &mut [0.0; 16])),
        "turns"
    );
    let mut endpoints = [0.0; 16];
    endpoints[0] = 1.0;
    endpoints[15] = 1.0;
    assert_eq!(named(beam_tune(&endpoints, &mut [0.0; 16])), "turns");
}
