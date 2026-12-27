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
    (
        [n(0), n(1)],
        image.collect(),
        [n(3), n(4)],
        kernel.collect(),
    )
}

/// The definition, summed in f64 from the source pixels: each pixel adds to the outputs it feeds.
#[cfg(test)]
fn direct(image: &[f64], shape: [usize; 2], kernel: &[f64], ks: [usize; 2]) -> Vec<f64> {
    let [rows, cols] = shape;
    let mut out = vec![0.0; rows * cols];
    for r in 0..rows {
        for c in 0..cols {
            for p in 0..ks[0] {
                let Some(i) = (r + p).checked_sub(ks[0] / 2).filter(|&i| i < rows) else {
                    continue;
                };
                for q in 0..ks[1] {
                    let j = (c + q + cols * ks[1] - ks[1] / 2) % cols;
                    out[i * cols + j] += kernel[p * ks[1] + q] * image[r * cols + c];
                }
            }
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
        let got = jet_image_filter(&image, shape, &kernel, ks, &mut out, &mut scratch);
        if !r.error.is_empty() {
            assert_eq!(common::kind(&got.unwrap_err()), r.error);
            continue;
        }
        got.unwrap();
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
        let got = fox_wolfram(&momenta, &mut a);
        if !r.error.is_empty() {
            assert_eq!(common::kind(&got.unwrap_err()), r.error);
            assert_eq!(
                common::kind(&fox_wolfram_u(&momenta, &[[0.1; 3]], &mut b, &mut sd).unwrap_err()),
                r.error
            );
            continue;
        }
        got.unwrap();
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
    for (rows, cols, a, b) in [
        (1, 1, 1, 1),
        (2, 3, 3, 5),
        (4, 2, 5, 3),
        (3, 7, 1, 7),
        (6, 5, 7, 1),
    ] {
        let image: Vec<f64> = (0..rows * cols).map(|_| next(&mut state)).collect();
        let kernel: Vec<f64> = (0..a * b).map(|_| next(&mut state) - 0.5).collect();
        let mut out = vec![0.0; rows * cols];
        let mut scratch = vec![0.0; cols];
        jet_image_filter(
            &image,
            [rows, cols],
            &kernel,
            [a, b],
            &mut out,
            &mut scratch,
        )
        .unwrap();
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
        for (k, g) in got.iter().enumerate() {
            let from = (k / cols) * cols + (k % cols + cols - shift) % cols;
            assert!((g - base[from]).abs() < 1e-12);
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

/// The name that an error reports.
#[cfg(test)]
fn named(e: Result<(), Error>) -> &'static str {
    match e {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
        other => panic!("{other:?}"),
    }
}

#[test]
fn filter_errors_name_the_argument() {
    let (img, k) = ([1.0_f64; 6], [1.0_f64; 9]);
    let mut out = [7.0; 6];
    let mut s = [0.0; 3];
    let f = |im: &[f64], sh, ke: &[f64], ks, o: &mut [f64], sc: &mut [f64]| {
        named(jet_image_filter(im, sh, ke, ks, o, sc))
    };
    assert_eq!(f(&img, [2, 3], &k, [3, 3], &mut out[..5], &mut s), "out");
    assert_eq!(
        f(&img, [2, 3], &k, [3, 3], &mut out, &mut s[..2]),
        "scratch"
    );
    assert_eq!(
        f(&img, [2, 3], &k, [2, 3], &mut out, &mut s),
        "kernel_shape"
    );
    assert_eq!(
        f(&img, [2, 3], &k, [3, 0], &mut out, &mut s),
        "kernel_shape"
    );
    assert_eq!(f(&img, [0, 3], &k, [3, 3], &mut out, &mut s), "shape");
    assert_eq!(
        f(&img, [usize::MAX, 2], &k, [3, 3], &mut out, &mut s),
        "shape"
    );
    assert_eq!(f(&img[..5], [2, 3], &k, [3, 3], &mut out, &mut s), "image");
    assert_eq!(f(&img, [2, 3], &k[..8], [3, 3], &mut out, &mut s), "kernel");
    let mut nan = img;
    nan[2] = f64::NAN;
    assert_eq!(f(&nan, [2, 3], &k, [3, 3], &mut out, &mut s), "image");
    assert_eq!(f(&[], [2, 3], &k, [3, 3], &mut out, &mut s), "image");
    assert_eq!(out, [7.0; 6]);
}

#[test]
fn u_variances_equal_the_direct_sum_and_values_have_the_same_bits() {
    let mut state = 321_u64;
    let (rows, cols, a, b) = (4, 5, 3, 3);
    let image: Vec<f64> = (0..rows * cols).map(|_| next(&mut state)).collect();
    let kernel: Vec<f64> = (0..a * b).map(|_| next(&mut state) - 0.5).collect();
    let sd: Vec<f64> = (0..rows * cols).map(|_| next(&mut state)).collect();
    let n = rows * cols;
    let (mut o1, mut o2, mut v) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let mut s = vec![0.0; cols];
    let shape = [rows, cols];
    jet_image_filter(&image, shape, &kernel, [a, b], &mut o1, &mut s).unwrap();
    jet_image_filter_u(&image, &sd, shape, &kernel, [a, b], &mut o2, &mut v, &mut s).unwrap();
    assert!(o1.iter().zip(&o2).all(|(x, y)| x.to_bits() == y.to_bits()));
    let squares: Vec<f64> = kernel.iter().map(|k| k * k).collect();
    let sd2: Vec<f64> = sd.iter().map(|x| x * x).collect();
    let want = direct(&sd2, shape, &squares, [a, b]);
    assert!(v.iter().zip(want).all(|(g, w)| (g * g - w).abs() < 1e-12));
    // One value for all pixels, and zeros.
    let mut v1 = vec![0.0; n];
    jet_image_filter_u(
        &image,
        &[0.5],
        shape,
        &kernel,
        [a, b],
        &mut o2,
        &mut v1,
        &mut s,
    )
    .unwrap();
    let all = direct(&vec![0.25; n], shape, &squares, [a, b]);
    assert!(v1.iter().zip(all).all(|(g, w)| (g * g - w).abs() < 1e-12));
    let zeros = vec![0.0; n];
    jet_image_filter_u(
        &image,
        &zeros,
        shape,
        &kernel,
        [a, b],
        &mut o2,
        &mut v1,
        &mut s,
    )
    .unwrap();
    assert!(v1.iter().all(|x| *x == 0.0));
}

#[test]
fn bad_std_dev_is_named() {
    let (img, k) = ([1.0_f64; 6], [1.0_f64; 9]);
    let (mut out, mut sd, mut s) = ([0.0; 6], [9.0; 6], [0.0; 3]);
    let mut f = |std: &[f64]| {
        named(jet_image_filter_u(
            &img,
            std,
            [2, 3],
            &k,
            [3, 3],
            &mut out,
            &mut sd,
            &mut s,
        ))
    };
    assert_eq!(f(&[-1.0]), "std_dev");
    assert_eq!(f(&[f64::NAN]), "std_dev");
    assert_eq!(f(&[f64::INFINITY]), "std_dev");
    assert_eq!(f(&[1.0, 1.0]), "std_dev");
    assert_eq!(f(&[]), "std_dev");
    assert_eq!(sd, [9.0; 6]);
    let mut short = [0.0; 5];
    let e = jet_image_filter_u(
        &img,
        &[1.0],
        [2, 3],
        &k,
        [3, 3],
        &mut out,
        &mut short,
        &mut s,
    );
    assert_eq!(named(e), "out_std_dev");

    let p = [[1.0, 2.0, 3.0], [-3.0, 1.0, 0.5]];
    let (mut h, mut v) = ([0.0; 3], [0.0; 3]);
    let mut g = |std: &[[f64; 3]]| named(fox_wolfram_u(&p, std, &mut h, &mut v));
    assert_eq!(g(&[[0.1, -0.1, 0.1]]), "std_dev");
    assert_eq!(g(&[[0.1, f64::NAN, 0.1]]), "std_dev");
    assert_eq!(g(&[[f64::INFINITY; 3]]), "std_dev");
    assert_eq!(g(&[[0.1; 3]; 3]), "std_dev");
    assert_eq!(g(&[]), "std_dev");
    let e = fox_wolfram_u(&p, &[[0.1; 3]], &mut h, &mut v[..2]);
    assert_eq!(named(e), "out_std_dev");
    let e = fox_wolfram_u(&[], &[[0.1; 3]], &mut h, &mut v);
    assert_eq!(named(e), "momenta");
    assert_eq!(h, [0.0; 3]);
}

#[test]
fn fox_wolfram_u_agrees_with_a_monte_carlo_run() {
    let base: [[f64; 3]; 6] = [
        [-23.3125, 7.3125, 37.25],
        [20.625, 34.3125, -31.625],
        [12.0, -15.5, 8.25],
        [-4.0, -30.0, -12.5],
        [18.5, 3.0, 21.0],
        [-9.0, 14.0, -27.0],
    ];
    let sigma = [[0.1, 0.2, 0.15]];
    let (mut h, mut analytic) = ([0.0; 5], [0.0; 5]);
    fox_wolfram_u(&base, &sigma, &mut h, &mut analytic).unwrap();
    let samples = 20_000;
    let mut state = 20_261_222_u64;
    let (mut sum, mut square) = ([0.0; 5], [0.0; 5]);
    for _ in 0..samples {
        let mut event = base;
        for p in &mut event {
            for (x, s) in p.iter_mut().zip(sigma[0]) {
                let (u, w) = (next(&mut state).max(1e-12), next(&mut state));
                *x += s * (-2.0 * u.ln()).sqrt() * (core::f64::consts::TAU * w).cos();
            }
        }
        let mut moments = [0.0; 5];
        fox_wolfram(&event, &mut moments).unwrap();
        for ((s, q), m) in sum.iter_mut().zip(&mut square).zip(moments) {
            *s += m;
            *q += m * m;
        }
    }
    let count = f64::from(samples);
    for l in 0..5 {
        let mean = sum[l] / count;
        let mc = ((square[l] / count - mean * mean) * count / (count - 1.0)).sqrt();
        // The sampling error of a standard deviation is about 1 / sqrt(2 N) = 0.5 %.
        let limit = 6.0 * mc / (2.0 * count).sqrt() + 1e-9;
        let second_order = 0.01 * mc;
        assert!(
            (mc - analytic[l]).abs() <= limit + second_order,
            "{l}: {mc} {}",
            analytic[l]
        );
    }
    assert!(analytic[2] > 0.0);
}
