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
