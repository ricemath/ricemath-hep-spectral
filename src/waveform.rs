//! Circular Wiener deconvolution of real detector samples.
use crate::pulse::filter_support::{at, bad, computed, deviations, finite, length, put};
use crate::{Error, Float};

/// A grid index as an exact floating point number. Lengths are at most `u32::MAX`.
fn index(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(u32::MAX))
}

/// A radix-two transform, or a direct transform for other lengths. Inverses are scaled.
fn transform<T: Float>(re: &mut [T], im: &mut [T], tr: &mut [T], ti: &mut [T], inverse: bool) {
    let n = re.len();
    let sign = if inverse { 1.0 } else { -1.0 };
    if n.is_power_of_two() {
        let mut j = 0;
        for i in 1..n {
            let mut bit = n / 2;
            while j & bit != 0 {
                j ^= bit;
                bit >>= 1;
            }
            j ^= bit;
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut width = 2;
        while width <= n {
            for (r, i) in re.chunks_exact_mut(width).zip(im.chunks_exact_mut(width)) {
                let (ar, br) = r.split_at_mut(width / 2);
                let (ai, bi) = i.split_at_mut(width / 2);
                for (k, ((ar, ai), (br, bi))) in
                    ar.iter_mut().zip(ai).zip(br.iter_mut().zip(bi)).enumerate()
                {
                    let (s, c) =
                        T::from_f64(sign * core::f64::consts::TAU * index(k) / index(width))
                            .sin_cos();
                    let r = *br * c - *bi * s;
                    let i = *br * s + *bi * c;
                    *br = *ar - r;
                    *bi = *ai - i;
                    *ar = *ar + r;
                    *ai = *ai + i;
                }
            }
            // Stop before doubling the final width, also on 32-bit targets.
            if width == n {
                break;
            }
            width *= 2;
        }
    } else {
        for (k, (r, i)) in tr.iter_mut().zip(ti.iter_mut()).enumerate() {
            *r = T::ZERO;
            *i = T::ZERO;
            for (j, (&a, &b)) in re.iter().zip(im.iter()).enumerate() {
                let turns = (index(k) * index(j)) % index(n);
                let (s, c) =
                    T::from_f64(sign * core::f64::consts::TAU * turns / index(n)).sin_cos();
                *r = *r + a * c - b * s;
                *i = *i + a * s + b * c;
            }
        }
        re.copy_from_slice(tr);
        im.copy_from_slice(ti);
    }
    if inverse {
        let scale = T::from_f64(index(n));
        for (r, i) in re.iter_mut().zip(im) {
            *r = *r / scale;
            *i = *i / scale;
        }
    }
}

/// Multiplies two complex spectra in place.
fn multiply<T: Float>(re: &mut [T], im: &mut [T], kr: &[T], ki: &[T]) {
    for ((r, i), (&a, &b)) in re.iter_mut().zip(im).zip(kr.iter().zip(ki)) {
        let v = *r * a - *i * b;
        *i = *r * b + *i * a;
        *r = v;
    }
}

/// Checks the measured samples and fixed spectral model.
fn check<T: Float>(data: &[T], response: &[T], noise: &[T], signal: &[T]) -> Result<usize, Error> {
    let n = data.len();
    length("data", n, 1, false)?;
    if u32::try_from(n).is_err() {
        return Err(Error::Overflow {
            function: "wiener_deconvolve",
        });
    }
    finite("data", data)?;
    for (name, values) in [
        ("response", response),
        ("noise_power", noise),
        ("signal_power", signal),
    ] {
        length(name, values.len(), n, true)?;
        finite(name, values)?;
    }
    if noise.iter().any(|v| *v < T::ZERO) {
        return Err(bad("noise_power", "must not be negative"));
    }
    if signal.iter().any(|v| *v <= T::ZERO) {
        return Err(bad("signal_power", "must be positive"));
    }
    n.checked_mul(6).ok_or(Error::Overflow {
        function: "wiener_deconvolve",
    })
}

/// Removes a known detector response from a measured waveform and tries not to amplify the noise. Use
/// it to recover the signal before the detector smeared it.
///
/// Deconvolves a real waveform with a circular Wiener filter.
///
/// With the unscaled forward DFT `H` of `response`, the gain is
/// `conj(H) / (|H|^2 + noise_power / signal_power)`. The result is the real
/// part of the inverse DFT of the filtered data. All four inputs have length
/// `n > 0`. Powers use DFT order. Even powers give a real circular filter.
/// `out` needs `n` entries and `scratch` needs `6*n`. Extra entries are unchanged.
/// The response and both power spectra are treated as exact.
/// Radix-two lengths use an FFT; other lengths use the direct DFT.
///
/// # How it fits
///
/// Use [`wiener_deconvolve_u`] for uncertainties. This is the reverse of [`smear`](crate::smear) and needs the
/// noise and signal power. The method is [Wiener
/// deconvolution](https://en.wikipedia.org/wiki/Wiener_deconvolution). For a pulse amplitude and time
/// use [`optimal_filter`](crate::optimal_filter) and [`apply_filter`](crate::apply_filter).
///
/// # Errors
/// Input errors name non-finite samples, negative `noise_power`, nonpositive
/// `signal_power`, or `response` when a gain denominator is zero.
/// Length errors name an empty `data`, unequal input lengths or short buffers.
/// Arithmetic overflow returns [`Error::Overflow`]. `out` is unchanged on error.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::wiener_deconvolve;
/// let mut out = [0.0_f64; 2];
/// wiener_deconvolve(&[2.0, 4.0], &[1.0, 0.0], &[1.0; 2], &[1.0; 2],
///     &mut out, &mut [0.0; 12])?;
/// assert_eq!(out, [1.0, 2.0]);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Method: `docs/methods/waveform.md#wiener_deconvolve`
/// - No outside source is cited.
/// - Gap: no source named in the spec; derivation not written.
pub fn wiener_deconvolve<T: Float>(
    data: &[T],
    response: &[T],
    noise_power: &[T],
    signal_power: &[T],
    out: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    let need = check(data, response, noise_power, signal_power)?;
    let n = data.len();
    length("out", out.len(), n, false)?;
    length("scratch", scratch.len(), need, false)?;
    let (re, rest) = scratch.split_at_mut(n);
    let (im, rest) = rest.split_at_mut(n);
    let (kr, rest) = rest.split_at_mut(n);
    let (ki, rest) = rest.split_at_mut(n);
    let (tr, rest) = rest.split_at_mut(n);
    let (ti, _) = rest.split_at_mut(n);
    kr.copy_from_slice(response);
    ki.fill(T::ZERO);
    transform(kr, ki, tr, ti, false);
    for ((r, i), (&noise, &signal)) in kr
        .iter_mut()
        .zip(ki.iter_mut())
        .zip(noise_power.iter().zip(signal_power))
    {
        let d = computed(*r * *r + *i * *i + noise / signal, "wiener_deconvolve")?;
        if d <= T::ZERO {
            return Err(bad("response", "filter denominator must be positive"));
        }
        *r = *r / d;
        *i = -*i / d;
    }
    re.copy_from_slice(data);
    im.fill(T::ZERO);
    transform(re, im, tr, ti, false);
    multiply(re, im, kr, ki);
    transform(re, im, tr, ti, true);
    for &v in re.iter() {
        computed(v, "wiener_deconvolve")?;
    }
    for (o, &v) in out.iter_mut().zip(re.iter()) {
        *o = v;
    }
    Ok(())
}

/// Removes a known detector response from a waveform like [`wiener_deconvolve`] and gives the
/// uncertainty of each output sample.
///
/// Deconvolves a waveform and gives exact independent sample uncertainties.
///
/// Arguments and the filter are as in [`wiener_deconvolve`]. `std_dev` has one
/// finite nonnegative value, or one per sample. Errors of distinct samples are
/// independent. The response and spectra are exact. For the real impulse response
/// `g`, the output variance is the circular convolution of `g*g` and `std_dev^2`.
/// This is evaluated with Fourier transforms, using the same length policy as
/// the value transform. `out_std_dev` gets its square root and needs `data.len()`
/// entries. The values have the same bits as [`wiener_deconvolve`].
///
/// # How it fits
///
/// The values are the same as from [`wiener_deconvolve`]. The uncertainty is exact for independent
/// sample errors.
///
/// # Errors
/// Errors from [`wiener_deconvolve`], invalid `std_dev`, or a short `out_std_dev`.
/// Input errors leave both outputs unchanged. Arithmetic overflow can occur after
/// `out` is written; `out_std_dev` stays unchanged in that case.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral::wiener_deconvolve_u;
/// let (mut out, mut sd) = ([0.0_f64; 2], [0.0; 2]);
/// wiener_deconvolve_u(&[2.0, 4.0], &[1.0, 0.0], &[1.0; 2], &[1.0; 2],
///     &[0.2], &mut out, &mut sd, &mut [0.0; 12])?;
/// assert!((sd[0] - 0.1).abs() < 1e-14);
/// # Ok::<(), ricemath_hep_spectral::Error>(())
/// ```
///
/// # f32 rule
///
/// General algorithm: it computes in the number type of the caller (`f32` or `f64`).
///
/// # References
///
/// - Same method as `wiener_deconvolve`.
pub fn wiener_deconvolve_u<T: Float>(
    data: &[T],
    response: &[T],
    noise_power: &[T],
    signal_power: &[T],
    std_dev: &[T],
    out: &mut [T],
    out_std_dev: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    let n = data.len();
    check(data, response, noise_power, signal_power)?;
    deviations(std_dev, n)?;
    length("out_std_dev", out_std_dev.len(), n, false)?;
    wiener_deconvolve(data, response, noise_power, signal_power, out, scratch)?;
    if std_dev.iter().all(|v| *v == T::ZERO) {
        for v in out_std_dev.iter_mut().take(n) {
            *v = T::ZERO;
        }
        return Ok(());
    }
    let (re, rest) = scratch.split_at_mut(n);
    let (im, rest) = rest.split_at_mut(n);
    let (kr, rest) = rest.split_at_mut(n);
    let (ki, rest) = rest.split_at_mut(n);
    let (tr, rest) = rest.split_at_mut(n);
    let (ti, _) = rest.split_at_mut(n);
    transform(kr, ki, tr, ti, true);
    for (r, i) in kr.iter_mut().zip(ki.iter_mut()) {
        *r = computed(*r * *r, "wiener_deconvolve_u")?;
        *i = T::ZERO;
    }
    transform(kr, ki, tr, ti, false);
    for j in 0..n {
        let s = at(std_dev, if std_dev.len() == 1 { 0 } else { j });
        put(re, j, computed(s * s, "wiener_deconvolve_u")?);
    }
    im.fill(T::ZERO);
    transform(re, im, tr, ti, false);
    multiply(re, im, kr, ki);
    transform(re, im, tr, ti, true);
    for &v in re.iter() {
        computed(v, "wiener_deconvolve_u")?;
    }
    for (o, &v) in out_std_dev.iter_mut().zip(re.iter()) {
        *o = if v > T::ZERO { v.sqrt() } else { T::ZERO };
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/waveform.rs"]
mod forms;
pub use forms::*;
