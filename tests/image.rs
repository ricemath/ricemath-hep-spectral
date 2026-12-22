//! The jet image filter and the uncertainty of the Fox-Wolfram moments.

#[cfg(test)]
mod common;

use ricemath_hep_spectral::{
    Error, Float, fox_wolfram, fox_wolfram_u, jet_image_filter, jet_image_filter_u,
};

/// The input of a fixture row: the sizes, the image and the kernel.
#[cfg(test)]
type Case<T> = ([usize; 2], Vec<T>, [usize; 2], Vec<T>);

/// A pseudo-random number in [0, 1) from a fixed seed (xorshift).
#[cfg(test)]
fn next(state: &mut u64) -> f64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    f64::from(u32::try_from(*state >> 40).unwrap()) / 16_777_216.0
}

#[cfg(test)]
fn filter_case<T: Float>(r: &common::Row) -> Case<T> {
    let n = |k: usize| r.args[k].parse::<usize>().unwrap();
    let image = common::list::<f64>(r.args[2]).into_iter().map(T::from_f64);
    let kernel = common::list::<f64>(r.args[5]).into_iter().map(T::from_f64);
    ([n(0), n(1)], image.collect(), [n(3), n(4)], kernel.collect())
}

/// The definition, summed in f64.
#[cfg(test)]
fn direct(image: &[f64], shape: [usize; 2], kernel: &[f64], ks: [usize; 2]) -> Vec<f64> {
    let (rows, cols) = (shape[0] as i64, shape[1] as i64);
    let mut out = Vec::new();
    for i in 0..rows {
        for j in 0..cols {
            let mut sum = 0.0;
            for p in 0..ks[0] {
                for q in 0..ks[1] {
                    let r = i - (p as i64 - (ks[0] / 2) as i64);
                    let c = (j - (q as i64 - (ks[1] / 2) as i64)).rem_euclid(cols);
                    if (0..rows).contains(&r) {
                        sum += kernel[p * ks[1] + q] * image[(r * cols + c) as usize];
                    }
                }
            }
            out.push(sum);
        }
    }
    out
}

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("jet_image_filter") {
        let (shape, image, ks, kernel) = filter_case::<T>(&r);
        let mut out = vec![T::ZERO; shape[0] * shape[1]];
        let mut scratch = vec![T::ZERO; shape[1]];
        jet_image_filter(&image, shape, &kernel, ks, &mut out, &mut scratch).unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let scale: f64 = r.scale.parse().unwrap();
        let limit = 64.0 * T::EPSILON.to_f64() * scale;
        assert_eq!(out.len(), expected.len());
        for (g, e) in out.iter().zip(expected) {
            assert!((g.to_f64() - e).abs() <= limit, "{g} {e}");
        }
    }
}

#[test]
fn jet_image_filter_replays_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn fox_wolfram_fixtures_still_agree_with_the_u_values() {
    for r in common::rows("fox_wolfram") {
        let parts: Vec<f64> = common::list(r.args[0]);
        let momenta: Vec<[f64; 3]> = parts.chunks(3).map(|p| [p[0], p[1], p[2]]).collect();
        let (mut a, mut b, mut sd) = ([0.0; 7], [0.0; 7], [0.0; 7]);
        fox_wolfram(&momenta, &mut a).unwrap();
        fox_wolfram_u(&momenta, &[[0.1; 3]], &mut b, &mut sd).unwrap();
        assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
        let zero = vec![[0.0; 3]; momenta.len()];
        fox_wolfram_u(&momenta, &zero, &mut b, &mut sd).unwrap();
        assert!(sd.iter().all(|v| *v == 0.0));
    }
}

#[test]
fn filter_matches_the_definition_for_other_sizes() {
    let mut state = 99_u64;
    for (rows, cols, a, b) in [(1, 1, 1, 1), (2, 3, 3, 5), (4, 2, 5, 3), (3, 7, 1, 7), (6, 5, 7, 1)] {
        let image: Vec<f64> = (0..rows * cols).map(|_| next(&mut state)).collect();
        let kernel: Vec<f64> = (0..a * b).map(|_| next(&mut state) - 0.5).collect();
        let mut out = vec![0.0; rows * cols];
        let mut scratch = vec![0.0; cols];
        jet_image_filter(&image, [rows, cols], &kernel, [a, b], &mut out, &mut scratch).unwrap();
        let want = direct(&image, [rows, cols], &kernel, [a, b]);
        assert!(out.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-12));
    }
}

#[test]
fn a_shift_along_phi_shifts_the_result() {
    let (rows, cols) = (5, 6);
    let mut state = 5_u64;
    let image: Vec<f64> = (0..rows * cols).map(|_| next(&mut state)).collect();
    let kernel: Vec<f64> = (0..15).map(|_| next(&mut state)).collect();
    let run = |im: &[f64]| {
        let mut out = vec![0.0; rows * cols];
        let mut s = vec![0.0; cols];
        jet_image_filter(im, [rows, cols], &kernel, [3, 5], &mut out, &mut s).unwrap();
        out
    };
    let base = run(&image);
    for shift in 1..cols {
        let moved: Vec<f64> = (0..rows * cols)
            .map(|k| image[(k / cols) * cols + (k % cols + cols - shift) % cols])
            .collect();
        let got = run(&moved);
        for k in 0..rows * cols {
            let from = (k / cols) * cols + (k % cols + cols - shift) % cols;
            assert!((got[k] - base[from]).abs() < 1e-12);
        }
    }
    // Eta is not periodic: a single pixel in the last row does not reach the first row.
    let mut edge = vec![0.0; rows * cols];
    edge[(rows - 1) * cols] = 1.0;
    assert!(run(&edge)[..cols].iter().all(|v| *v == 0.0));
}

#[test]
fn the_moments_do_not_change_when_the_event_turns() {
    let mut state = 17_u64;
    let momenta: Vec<[f64; 3]> = (0..9)
        .map(|_| [0, 1, 2].map(|_| 40.0 * next(&mut state) - 20.0))
        .collect();
    let (s, c) = 0.7_f64.sin_cos();
    let turned: Vec<[f64; 3]> = momenta
        .iter()
        .map(|p| [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]])
        .collect();
    let (mut a, mut b) = ([0.0; 8], [0.0; 8]);
    fox_wolfram(&momenta, &mut a).unwrap();
    fox_wolfram(&turned, &mut b).unwrap();
    assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-12));
    let (mut sa, mut sb) = ([0.0; 8], [0.0; 8]);
    let sd = [[0.3, 0.2, 0.1]];
    // A turn changes the components, so the uncertainty with equal items is invariant.
    let sd_all = [[0.25; 3]];
    fox_wolfram_u(&momenta, &sd_all, &mut a, &mut sa).unwrap();
    fox_wolfram_u(&turned, &sd_all, &mut b, &mut sb).unwrap();
    assert!(sa.iter().zip(sb).all(|(x, y)| (x - y).abs() < 1e-10));
    assert!(fox_wolfram_u(&momenta, &sd, &mut a, &mut sa).is_ok());
}

