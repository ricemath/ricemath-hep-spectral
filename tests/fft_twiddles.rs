//! The FFT with sin and cos taken out of the butterfly loop. Each public transform gives the same
//! bits as a copy of the code before that change, for f32 and f64. The benchmark is ignored by
//! default: run it by hand with `cargo test --release --test fft_twiddles -- --ignored --nocapture`.

use core::hint::black_box;
use ricemath_hep_spectral::{
    Float, compound_poisson, compound_poisson_scratch_len, smear, smear_kernel,
    smear_kernel_scratch_len, smear_scratch_len,
};
use std::time::Instant;

/// A grid index as `f64`, as in the crate.
#[cfg(test)]
fn index_f64(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(u32::MAX))
}

/// The old FFT: sin and cos for each butterfly. A copy of the code before the change.
#[cfg(test)]
fn old_fft<T: Float>(re: &mut [T], im: &mut [T], inverse: bool) {
    let m = re.len().min(im.len());
    let mut j = 0;
    for i in 1..m {
        let mut bit = m >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2;
    while len <= m {
        let blocks = re.chunks_exact_mut(len).zip(im.chunks_exact_mut(len));
        for (br, bi) in blocks {
            let (ar, cr) = br.split_at_mut(len / 2);
            let (ai, ci) = bi.split_at_mut(len / 2);
            let items = ar.iter_mut().zip(ai).zip(cr.iter_mut().zip(ci));
            for (k, ((xr, xi), (yr, yi))) in items.enumerate() {
                let angle = sign * core::f64::consts::TAU * index_f64(k) / index_f64(len);
                let (s, c) = T::from_f64(angle).sin_cos();
                let tr = *yr * c - *yi * s;
                let ti = *yr * s + *yi * c;
                *yr = *xr - tr;
                *yi = *xi - ti;
                *xr = *xr + tr;
                *xi = *xi + ti;
            }
        }
        len *= 2;
    }
}

/// The old convolution of a density with a kernel spectrum on a padded grid of `kre.len()` points.
#[cfg(test)]
fn old_convolve<T: Float>(density: &[T], kre: &[T], kim: &[T], n_out: usize) -> Vec<T> {
    let m = kre.len();
    let mut dre = vec![T::ZERO; m];
    let mut dim = vec![T::ZERO; m];
    for (d, &v) in dre.iter_mut().zip(density) {
        *d = v;
    }
    old_fft(&mut dre, &mut dim, false);
    let it = dre.iter_mut().zip(dim.iter_mut());
    for ((ar, ai), (&br, &bi)) in it.zip(kre.iter().zip(kim)) {
        let r = *ar * br - *ai * bi;
        *ai = *ar * bi + *ai * br;
        *ar = r;
    }
    old_fft(&mut dre, &mut dim, true);
    let scale = T::ONE / T::from_f64(index_f64(m));
    dre.iter().take(n_out).map(|&v| v * scale).collect()
}

/// The old Gauss smearing on a padded grid of `m` points.
#[cfg(test)]
fn old_gauss<T: Float>(density: &[T], step: T, sigma: T, m: usize) -> Vec<T> {
    let mut kre = vec![T::ZERO; m];
    let kim = vec![T::ZERO; m];
    let w = T::from_f64(core::f64::consts::TAU) / (T::from_f64(index_f64(m)) * step);
    for (q, slot) in kre.iter_mut().enumerate() {
        let signed = if q <= m / 2 { q } else { m - q };
        let k = w * T::from_f64(index_f64(signed)) * sigma;
        *slot = (-(k * k) / T::from_f64(2.0)).exp();
    }
    old_convolve(density, &kre, &kim, density.len())
}

/// The old smearing with a table kernel on a padded grid of `m` points.
#[cfg(test)]
fn old_table<T: Float>(density: &[T], kernel: &[T], m: usize) -> Vec<T> {
    let mut kre = vec![T::ZERO; m];
    let mut kim = vec![T::ZERO; m];
    let c = kernel.len() / 2;
    for (i, &v) in kernel.iter().enumerate() {
        let at = if i >= c { i - c } else { m + i - c };
        if let Some(slot) = kre.get_mut(at) {
            *slot = v;
        }
    }
    old_fft(&mut kre, &mut kim, false);
    old_convolve(density, &kre, &kim, density.len())
}

/// The old compound Poisson law on a padded grid of `m` points.
#[cfg(test)]
fn old_compound<T: Float>(mean: T, single: &[T], n_out: usize, m: usize) -> Vec<T> {
    let rate = 8.0 / index_f64(m);
    let mut re = vec![T::ZERO; m];
    let mut im = vec![T::ZERO; m];
    for (k, (r, p)) in re.iter_mut().zip(single).enumerate() {
        *r = *p * T::from_f64(-rate * index_f64(k)).exp();
    }
    old_fft(&mut re, &mut im, false);
    for (r, i) in re.iter_mut().zip(im.iter_mut()) {
        let magnitude = (mean * (*r - T::ONE)).exp();
        let (s, c) = (mean * *i).sin_cos();
        *r = magnitude * c;
        *i = magnitude * s;
    }
    old_fft(&mut re, &mut im, true);
    let scale = T::ONE / T::from_f64(index_f64(m));
    (0..n_out)
        .zip(re.iter())
        .map(|(k, r)| *r * scale * T::from_f64(rate * index_f64(k)).exp())
        .collect()
}

/// True when both slices have the same bits, element by element.
#[cfg(test)]
fn same_bits<T: Float>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.to_f64().to_bits() == y.to_f64().to_bits())
}

/// Samples with zeros, signed zeros, a subnormal value for f32 and ordinary values.
#[cfg(test)]
fn samples<T: Float>(n: usize) -> Vec<T> {
    (0..n)
        .map(|i| {
            let x = match i % 9 {
                0 => 0.0,
                4 => -0.0,
                6 => 1.0e-40,
                _ => index_f64(i) * 0.37 - 3.0,
            };
            T::from_f64(x)
        })
        .collect()
}

/// Non-negative probabilities with zeros.
#[cfg(test)]
fn probabilities<T: Float>(n: usize) -> Vec<T> {
    (0..n)
        .map(|i| T::from_f64(index_f64(i % 5) * 0.2))
        .collect()
}

#[cfg(test)]
fn check_gauss<T: Float>() {
    for (n, step, sigma) in [
        (1000, 1.0, 1.0),
        (37, 1.0, 2.0),
        (100, 0.25, 1.0),
        (3, 1.0, 0.0),
    ] {
        let density: Vec<T> = samples(n);
        let (st, sg) = (T::from_f64(step), T::from_f64(sigma));
        let len = smear_scratch_len(n, st, sg).unwrap();
        let mut out = vec![T::ZERO; n];
        let mut scratch = vec![T::ZERO; len];
        smear(&density, st, sg, &mut out, &mut scratch).unwrap();
        assert!(same_bits(&out, &old_gauss(&density, st, sg, len / 4)));
    }
}

#[cfg(test)]
fn check_table<T: Float>() {
    for (n, k) in [(1000, 9), (20, 3), (5, 1)] {
        let density: Vec<T> = samples(n);
        let kernel: Vec<T> = samples(k);
        let len = smear_kernel_scratch_len(n, k).unwrap();
        let mut out = vec![T::ZERO; n];
        let mut scratch = vec![T::ZERO; len];
        smear_kernel(&density, &kernel, &mut out, &mut scratch).unwrap();
        assert!(same_bits(&out, &old_table(&density, &kernel, len / 4)));
    }
}

#[cfg(test)]
fn check_compound<T: Float>() {
    for (n, s, mean) in [(40, 4, 1.5), (300, 20, 0.7), (5, 1, 3.0)] {
        let single: Vec<T> = probabilities(s);
        let m = compound_poisson_scratch_len(n, s).unwrap() / 2;
        let mut out = vec![T::ZERO; n];
        let mut scratch = vec![T::ZERO; 2 * m];
        let mu = T::from_f64(mean);
        compound_poisson(mu, &single, &mut out, &mut scratch).unwrap();
        assert!(same_bits(&out, &old_compound(mu, &single, n, m)));
    }
}

#[test]
fn smear_gauss_gives_the_old_bits_for_f32_and_f64() {
    check_gauss::<f32>();
    check_gauss::<f64>();
}

#[test]
fn smear_kernel_gives_the_old_bits_for_f32_and_f64() {
    check_table::<f32>();
    check_table::<f64>();
}

#[test]
fn compound_poisson_gives_the_old_bits_for_f32_and_f64() {
    check_compound::<f32>();
    check_compound::<f64>();
}

#[test]
fn infinite_and_nan_inputs_are_still_rejected() {
    for bad in [f64::INFINITY, f64::NAN] {
        let density = [1.0_f64, bad, 0.5, 0.0];
        let mut out = [0.0_f64; 4];
        let mut scratch = vec![0.0_f64; smear_scratch_len(4, 1.0, 1.0).unwrap()];
        assert!(smear(&density, 1.0, 1.0, &mut out, &mut scratch).is_err());
        let single = [0.5_f64, bad];
        let mut law = [0.0_f64; 4];
        let mut work = vec![0.0_f64; compound_poisson_scratch_len(4, 2).unwrap()];
        assert!(compound_poisson(1.0, &single, &mut law, &mut work).is_err());
    }
}

/// Runs `f` `reps` times, five times over, and returns the best total time in milliseconds.
#[cfg(test)]
fn best_ms(reps: usize, mut f: impl FnMut()) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            f();
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e3);
    }
    best
}

#[test]
#[ignore = "benchmark: run by hand with --release --ignored --nocapture; prints only"]
fn benchmark_smear_1024_points() {
    let n = 1000;
    let density: Vec<f64> = samples(n);
    let len = smear_scratch_len(n, 1.0, 1.0).unwrap();
    let m = len / 4;
    let mut out = vec![0.0_f64; n];
    let mut scratch = vec![0.0_f64; len];
    smear(&density, 1.0, 1.0, &mut out, &mut scratch).unwrap();
    assert!(same_bits(&out, &old_gauss(&density, 1.0, 1.0, m)));
    let reps = 2000;
    let old = best_ms(reps, || {
        black_box(old_gauss(black_box(&density), 1.0, 1.0, m));
    });
    let new = best_ms(reps, || {
        smear(black_box(&density), 1.0, 1.0, &mut out, &mut scratch).unwrap();
        black_box(&out);
    });
    println!(
        "padded {m} points, {reps} runs: old {old:.3} ms, new {new:.3} ms, ratio {:.2}",
        old / new
    );
}
