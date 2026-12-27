//! `compound_poisson` and its relatives against the fixtures, the recursion and Monte Carlo.

#[cfg(test)]
mod common;

use ricemath_hep_spectral::{
    Error, Float, compound_poisson, compound_poisson_panjer, compound_poisson_scratch_len,
    compound_poisson_u,
};

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("compound_poisson") {
        let mean = T::from_f64(r.args[0].parse().unwrap());
        let single: Vec<T> = common::list::<f64>(r.args[1])
            .into_iter()
            .map(T::from_f64)
            .collect();
        if !r.error.is_empty() {
            let mut out = [T::ZERO; 4];
            let scratch_len = compound_poisson_scratch_len(out.len(), single.len()).unwrap();
            let mut scratch = vec![T::ZERO; scratch_len];
            let fft = compound_poisson(mean, &single, &mut out, &mut scratch);
            assert_eq!(common::kind(&fft.unwrap_err()), r.error);
            let panjer = compound_poisson_panjer(mean, &single, &mut out);
            assert_eq!(common::kind(&panjer.unwrap_err()), r.error);
            continue;
        }
        let expected: Vec<f64> = common::list(r.value);
        let scale: f64 = r.scale.parse().unwrap();
        let limit = 256.0 * T::EPSILON.to_f64() * scale;
        let mut out = vec![T::ZERO; expected.len()];
        let mut scratch =
            vec![T::ZERO; compound_poisson_scratch_len(out.len(), single.len()).unwrap()];
        compound_poisson(mean, &single, &mut out, &mut scratch).unwrap();
        for (g, e) in out.iter().zip(&expected) {
            assert!((g.to_f64() - e).abs() <= limit, "fft {g} {e}");
        }
        compound_poisson_panjer(mean, &single, &mut out).unwrap();
        for (g, e) in out.iter().zip(&expected) {
            assert!((g.to_f64() - e).abs() <= limit, "panjer {g} {e}");
        }
    }
}

#[test]
fn compound_poisson_replays_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[cfg(test)]
fn pseudo(n: usize, seed: u64) -> Vec<f64> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (f64::from(u32::try_from(s >> 40).unwrap()) + 0.5) / 16_777_216.0
        })
        .collect()
}

#[cfg(test)]
fn law(len: usize, seed: u64) -> Vec<f64> {
    let v = pseudo(len, seed);
    let sum: f64 = v.iter().sum();
    v.iter().map(|x| x / sum).collect()
}

#[test]
fn the_two_methods_agree_and_the_mean_is_right() {
    for (i, (n, s, mean)) in [
        (7_usize, 3_usize, 0.4),
        (64, 5, 3.0),
        (200, 9, 6.0),
        (333, 2, 20.0),
    ]
    .into_iter()
    .enumerate()
    {
        let single = law(s, 11 + i as u64);
        let mut a = vec![0.0; n];
        let mut b = vec![0.0; n];
        let mut sc = vec![0.0; compound_poisson_scratch_len(n, s).unwrap()];
        compound_poisson(mean, &single, &mut a, &mut sc).unwrap();
        compound_poisson_panjer(mean, &single, &mut b).unwrap();
        for (x, y) in a.iter().zip(&b) {
            assert!((x - y).abs() <= 1e-13, "{x} {y}");
        }
        // The grid holds nearly all the mass when the mean sum is far below the end.
        let deposit: f64 = single.iter().enumerate().map(|(j, p)| idx(j) * p).sum();
        let total: f64 = a.iter().sum();
        let got: f64 = a.iter().enumerate().map(|(k, p)| idx(k) * p).sum();
        if mean * deposit * 4.0 < idx(n) && n >= 64 {
            assert!((total - 1.0).abs() < 1e-9, "{total}");
            assert!((got - mean * deposit).abs() < 1e-8 * (1.0 + got), "{got}");
        }
    }
}

#[test]
fn bad_inputs_name_the_argument() {
    let mut out = [0.0_f64; 4];
    let mut sc = vec![0.0; 64];
    let name = |e: Error| match e {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        _ => "other",
    };
    let cases: [(f64, &[f64]); 5] = [
        (-1.0, &[1.0]),
        (f64::NAN, &[1.0]),
        (1.0, &[]),
        (1.0, &[f64::INFINITY]),
        (1.0, &[-0.5, 1.0]),
    ];
    let names = ["mean", "mean", "single", "single", "single"];
    for ((mean, single), want) in cases.into_iter().zip(names) {
        let e = compound_poisson(mean, single, &mut out, &mut sc).unwrap_err();
        assert_eq!(name(e), want);
        let e = compound_poisson_panjer(mean, single, &mut out).unwrap_err();
        assert_eq!(name(e), want);
    }
    let e = compound_poisson(1.0, &[1.0], &mut [], &mut sc).unwrap_err();
    assert_eq!(name(e), "out");
    let e = compound_poisson(1.0, &[1.0], &mut out, &mut sc[..3]).unwrap_err();
    assert_eq!(name(e), "scratch");
}

#[test]
fn std_dev_errors_name_std_dev() {
    let single = [0.2, 0.5, 0.3];
    let (mut out, mut sd, mut sc) = ([0.0; 6], [0.0; 6], vec![0.0; 64]);
    let mut run = |m: f64, s: &[f64]| {
        compound_poisson_u(1.0, &single, m, s, &mut out, &mut sd, &mut sc).unwrap_err()
    };
    for e in [
        run(-1.0, &[0.1]),
        run(f64::NAN, &[0.1]),
        run(0.1, &[-0.1]),
        run(0.1, &[f64::INFINITY]),
        run(0.1, &[0.1, 0.1]),
    ] {
        assert!(matches!(
            e,
            Error::InvalidInput {
                name: "std_dev",
                ..
            } | Error::Length {
                name: "std_dev",
                ..
            }
        ));
    }
}

#[test]
fn uncertainties_match_monte_carlo_and_values_keep_their_bits() {
    let (mean, single): (f64, [f64; 4]) = (2.0, [0.1, 0.5, 0.3, 0.1]);
    let (sm, ss) = (0.01, [0.002, 0.004, 0.003, 0.002]);
    let n = 12;
    let mut sc = vec![0.0; compound_poisson_scratch_len(n, 4).unwrap()];
    let (mut plain, mut out, mut sd) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    compound_poisson(mean, &single, &mut plain, &mut sc).unwrap();
    compound_poisson_u(mean, &single, sm, &ss, &mut out, &mut sd, &mut sc).unwrap();
    assert!(
        plain
            .iter()
            .zip(&out)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    compound_poisson_u(mean, &single, 0.0, &[0.0], &mut out, &mut sd, &mut sc).unwrap();
    assert!(sd.iter().all(|s| *s == 0.0));
    compound_poisson_u(mean, &single, sm, &ss, &mut out, &mut sd, &mut sc).unwrap();

    // Monte Carlo: Gauss deviates from sums of 12 uniforms.
    let runs = 600_usize;
    let noise = pseudo(runs * 5 * 12, 99);
    let gauss = |i: usize| noise[i * 12..(i + 1) * 12].iter().sum::<f64>() - 6.0;
    let mut sum = vec![0.0; n];
    let mut sum2 = vec![0.0; n];
    let mut g = vec![0.0; n];
    for r in 0..runs {
        let m = mean + sm * gauss(r * 5);
        let s: Vec<f64> = (0..4)
            .map(|j| single[j] + ss[j] * gauss(r * 5 + 1 + j))
            .collect();
        compound_poisson_panjer(m, &s, &mut g).unwrap();
        for k in 0..n {
            sum[k] += g[k];
            sum2[k] += g[k] * g[k];
        }
    }
    let nr = idx(runs);
    for k in 0..n {
        let var = (sum2[k] - sum[k] * sum[k] / nr) / (nr - 1.0);
        let scatter = var.sqrt();
        // The sampling error of a standard deviation is about 1 / sqrt(2 N) = 3 %; allow 5 sigma.
        assert!(
            (scatter - sd[k]).abs() <= 0.18 * sd[k] + 1e-12,
            "k {k}: mc {scatter} u {}",
            sd[k]
        );
    }
}

#[cfg(test)]
fn idx(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

#[cfg(test)]
fn panjer_underflow<T: Float>() {
    let marker = T::from_f64(9.0);
    let mut out = [marker; 16];
    for mean in [800.0, f64::MAX] {
        // Keep the mean finite in both float types.
        let mean = T::from_f64(mean.min(f64::from(f32::MAX)));
        assert_eq!(
            compound_poisson_panjer(mean, &[T::ZERO, T::ONE], &mut out),
            Err(Error::Overflow {
                function: "compound_poisson_panjer",
            })
        );
        assert!(out.iter().all(|value| *value == marker));
    }
    // A large mean is valid when every deposit has zero energy.
    compound_poisson_panjer(T::from_f64(800.0), &[T::ONE], &mut out).unwrap();
    assert_eq!(out[0], T::ONE);
    assert!(out[1..].iter().all(|value| *value == T::ZERO));
}

#[test]
fn panjer_underflow_returns_overflow_without_changing_output() {
    panjer_underflow::<f64>();
    panjer_underflow::<f32>();
}

#[test]
fn panjer_supported_means_keep_the_probability_mass() {
    for mean in [0.25_f64, 7.5, 80.0, 700.0] {
        let mut out = [0.0; 1300];
        compound_poisson_panjer(mean, &[0.0, 1.0], &mut out).unwrap();
        assert!((out.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    }
    let mut out = [0.0_f32; 300];
    compound_poisson_panjer(80.0, &[0.0, 1.0], &mut out).unwrap();
    assert!((out.iter().sum::<f32>() - 1.0).abs() < 1e-5);
}

#[test]
fn panjer_accepts_nonzero_subnormal_starting_probabilities() {
    let mut out = [0.0_f64];
    compound_poisson_panjer(740.0, &[0.0, 1.0], &mut out).unwrap();
    assert!(out[0] > 0.0 && out[0] < f64::MIN_POSITIVE);
    let mut out = [0.0_f32];
    compound_poisson_panjer(100.0, &[0.0, 1.0], &mut out).unwrap();
    assert!(out[0] > 0.0 && out[0] < f32::MIN_POSITIVE);
}
