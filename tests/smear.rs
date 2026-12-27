//! `smear` and its relatives against the fixtures and against direct sums.

#[cfg(test)]
mod common;

use ricemath_hep_spectral::{
    Error, Float, smear, smear_kernel, smear_kernel_scratch_len, smear_kernel_u, smear_scratch_len,
    smear_u,
};

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("smear") {
        let step = T::from_f64(r.args[0].parse().unwrap());
        let res = T::from_f64(r.args[1].parse().unwrap());
        let density: Vec<T> = common::list::<f64>(r.args[2])
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![T::ZERO; density.len()];
        if !r.error.is_empty() {
            let len = smear_scratch_len(density.len(), step, res).unwrap_or(4 * density.len());
            let mut scratch = vec![T::ZERO; len];
            let got = smear(&density, step, res, &mut out, &mut scratch);
            assert_eq!(common::kind(&got.unwrap_err()), r.error);
            continue;
        }
        let expected: Vec<f64> = common::list(r.value);
        let scale: f64 = r.scale.parse().unwrap();
        let mut scratch = vec![T::ZERO; smear_scratch_len(density.len(), step, res).unwrap()];
        smear(&density, step, res, &mut out, &mut scratch).unwrap();
        let limit = 256.0 * T::EPSILON.to_f64() * scale;
        for (g, e) in out.iter().zip(expected) {
            assert!((g.to_f64() - e).abs() <= limit, "{g} {e}");
        }
    }
}

#[test]
fn smear_replays_the_fixtures() {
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
            f64::from(u32::try_from(s >> 40).unwrap()) / 16_777_216.0
        })
        .collect()
}

#[test]
fn sum_is_kept_far_from_the_ends() {
    for n in [1_usize, 2, 3, 17, 100, 333] {
        let mut density = vec![0.0; n];
        density[n / 2] = 2.0;
        let mut out = vec![0.0; n];
        let (step, res) = (0.25, 1.0);
        let mut sc = vec![0.0; smear_scratch_len(n, step, res).unwrap()];
        smear(&density, step, res, &mut out, &mut sc).unwrap();
        if n >= 100 {
            let sum: f64 = out.iter().sum();
            assert!((sum - 2.0).abs() < 1e-12, "{n} {sum}");
        }
    }
}

#[test]
fn kernel_matches_direct_convolution() {
    for (n, k) in [(1_usize, 1_usize), (5, 3), (31, 7), (64, 15), (100, 1)] {
        let d = pseudo(n, 1);
        let ker = pseudo(k, 2);
        let mut out = vec![0.0; n];
        let mut sc = vec![0.0; smear_kernel_scratch_len(n, k).unwrap()];
        smear_kernel(&d, &ker, &mut out, &mut sc).unwrap();
        let c = k / 2;
        for (i, o) in out.iter().enumerate() {
            let mut sum = 0.0;
            for (j, x) in d.iter().enumerate() {
                if let Some(t) = (c + i).checked_sub(j).filter(|&t| t < k) {
                    sum += ker[t] * x;
                }
            }
            assert!((o - sum).abs() < 1e-12, "{n} {k} {i}");
        }
    }
}

#[test]
fn variances_match_the_direct_sum() {
    for n in [1_usize, 7, 40, 100] {
        let (step, res) = (0.3, 0.5);
        let d = pseudo(n, 3);
        let s = pseudo(n, 4);
        let mut sc = vec![0.0; smear_scratch_len(n, step, res).unwrap()];
        let (mut out, mut sd, mut plain) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        smear_u(&d, &s, step, res, &mut out, &mut sd, &mut sc).unwrap();
        smear(&d, step, res, &mut plain, &mut sc).unwrap();
        assert!(
            out.iter()
                .zip(&plain)
                .all(|(a, b)| a.to_bits() == b.to_bits())
        );
        // The columns of the matrix, by linearity: the smear of a unit sample.
        let mut var = vec![0.0; n];
        for j in 0..n {
            let mut e = vec![0.0; n];
            e[j] = 1.0;
            let mut col = vec![0.0; n];
            smear(&e, step, res, &mut col, &mut sc).unwrap();
            for (v, a) in var.iter_mut().zip(col) {
                *v += (a * s[j]) * (a * s[j]);
            }
        }
        for (g, v) in sd.iter().zip(var) {
            assert!((g - v.sqrt()).abs() < 1e-12, "{n} {g} {v}");
        }
        smear_u(&d, &[0.0], step, res, &mut out, &mut sd, &mut sc).unwrap();
        assert!(sd.iter().all(|v| *v == 0.0));
    }
}

#[test]
fn kernel_variances_match_the_direct_sum() {
    let (n, k) = (20, 5);
    let (d, s, ker) = (pseudo(n, 5), pseudo(n, 6), pseudo(k, 7));
    let mut sc = vec![0.0; smear_kernel_scratch_len(n, k).unwrap()];
    let (mut out, mut sd, mut plain) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    smear_kernel_u(&d, &s, &ker, &mut out, &mut sd, &mut sc).unwrap();
    smear_kernel(&d, &ker, &mut plain, &mut sc).unwrap();
    assert!(
        out.iter()
            .zip(&plain)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    for (i, g) in sd.iter().enumerate() {
        let mut v = 0.0;
        for (j, sj) in s.iter().enumerate() {
            if let Some(t) = (k / 2 + i).checked_sub(j).filter(|&t| t < k) {
                v += (ker[t] * sj) * (ker[t] * sj);
            }
        }
        assert!((g - v.sqrt()).abs() < 1e-12);
    }
}

#[test]
fn input_rules() {
    let d = [1.0, 2.0, 3.0, 4.0];
    let mut out = [7.0; 4];
    let mut sd = [7.0; 4];
    let mut sc = vec![0.0; 4096];
    let name = |e: Result<(), Error>| match e.unwrap_err() {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(name(smear(&[], 1.0, 1.0, &mut out, &mut sc)), "density");
    let nan = [f64::NAN];
    assert_eq!(name(smear(&nan, 1.0, 1.0, &mut out, &mut sc)), "density");
    assert_eq!(name(smear(&d, 0.0, 1.0, &mut out, &mut sc)), "step");
    assert_eq!(name(smear(&d, 1.0, -1.0, &mut out, &mut sc)), "resolution");
    assert_eq!(
        name(smear(&d, 1.0, f64::NAN, &mut out, &mut sc)),
        "resolution"
    );
    assert_eq!(name(smear(&d, 1.0, 1.0, &mut out[..2], &mut sc)), "out");
    assert_eq!(name(smear(&d, 1.0, 1.0, &mut out, &mut sc[..3])), "scratch");
    assert!(matches!(
        smear(&d, 1.0, 1e300, &mut out, &mut sc),
        Err(Error::Overflow { .. })
    ));
    let even = [1.0, 1.0];
    assert_eq!(name(smear_kernel(&d, &even, &mut out, &mut sc)), "kernel");
    assert_eq!(name(smear_kernel(&d, &[], &mut out, &mut sc)), "kernel");
    let bads = [
        vec![-1.0; 4],
        vec![f64::NAN; 4],
        vec![f64::INFINITY],
        vec![1.0; 3],
        vec![],
    ];
    for bad in bads {
        let e = smear_u(&d, &bad, 1.0, 1.0, &mut out, &mut sd, &mut sc);
        assert_eq!(name(e), "std_dev");
        let e = smear_kernel_u(&d, &bad, &[1.0], &mut out, &mut sd, &mut sc);
        assert_eq!(name(e), "std_dev");
    }
    let e = smear_u(&d, &[1.0], 1.0, 1.0, &mut out, &mut sd[..1], &mut sc);
    assert_eq!(name(e), "out_std_dev");
    assert_eq!(out, [7.0; 4]);
    assert_eq!(sd, [7.0; 4]);
}
