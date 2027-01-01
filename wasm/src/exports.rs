//! One export for each public function of the Rust crate (f64). Names are the Rust names.
//! A pointer argument is followed by its length in elements. An output is a buffer from `alloc`.
use crate::abi::{Fault, input, output, run, triples, with_scratch};
use ricemath_hep_spectral as rs;

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    /// Characteristic function of the host: writes real and imaginary part to `out[0..2]`.
    fn host_phi(t: f64, out: *mut f64);
    /// Function of the host for the transverse momentum integral.
    fn host_f(t: f64) -> f64;
}

#[cfg(target_arch = "wasm32")]
fn phi(t: f64) -> (f64, f64) {
    let mut out = [0.0_f64; 2];
    // SAFETY: The import writes two f64 values to the live array.
    unsafe { host_phi(t, out.as_mut_ptr()) };
    (
        out.first().copied().unwrap_or(f64::NAN),
        out.get(1).copied().unwrap_or(f64::NAN),
    )
}
#[cfg(target_arch = "wasm32")]
fn host(t: f64) -> f64 {
    // SAFETY: The import takes and returns plain numbers.
    unsafe { host_f(t) }
}
#[cfg(not(target_arch = "wasm32"))]
fn phi(_t: f64) -> (f64, f64) {
    (f64::NAN, f64::NAN)
}
#[cfg(not(target_arch = "wasm32"))]
fn host(_t: f64) -> f64 {
    f64::NAN
}

fn triple(p: &[f64]) -> rs::Langaus<f64> {
    let at = |i: usize| p.get(i).copied().unwrap_or(f64::NAN);
    langaus(at(0), at(1), at(2))
}

fn langaus(location: f64, width: f64, sigma: f64) -> rs::Langaus<f64> {
    rs::Langaus {
        location,
        width,
        sigma,
    }
}

fn put(out: *mut f64, values: &[f64]) -> Result<(), Fault> {
    output(out, values.len(), "result")?.copy_from_slice(values);
    Ok(())
}

/// Langaus density.
#[unsafe(no_mangle)]
pub extern "C" fn langaus_pdf(x: f64, location: f64, width: f64, sigma: f64, out: *mut f64) -> i32 {
    run(|| put(out, &[rs::langaus_pdf(x, langaus(location, width, sigma))?]))
}
/// Langaus distribution.
#[unsafe(no_mangle)]
pub extern "C" fn langaus_cdf(x: f64, location: f64, width: f64, sigma: f64, out: *mut f64) -> i32 {
    run(|| put(out, &[rs::langaus_cdf(x, langaus(location, width, sigma))?]))
}
/// Langaus density with the uncertainty; `out` has two values.
#[unsafe(no_mangle)]
pub extern "C" fn langaus_pdf_u(x: f64, p: *const f64, s: *const f64, out: *mut f64) -> i32 {
    run(|| {
        let (p, s) = (input(p, 3, "parameters")?, input(s, 3, "std_dev")?);
        let r = rs::langaus_pdf_u(x, triple(p), triple(s))?;
        put(out, &[r.0, r.1])
    })
}
/// Langaus distribution with the uncertainty; `out` has two values.
#[unsafe(no_mangle)]
pub extern "C" fn langaus_cdf_u(x: f64, p: *const f64, s: *const f64, out: *mut f64) -> i32 {
    run(|| {
        let (p, s) = (input(p, 3, "parameters")?, input(s, 3, "std_dev")?);
        let r = rs::langaus_cdf_u(x, triple(p), triple(s))?;
        put(out, &[r.0, r.1])
    })
}
/// Langaus mode with the uncertainty; `out` has two values.
#[unsafe(no_mangle)]
pub extern "C" fn langaus_mode_u(p: *const f64, s: *const f64, out: *mut f64) -> i32 {
    run(|| {
        let (p, s) = (input(p, 3, "parameters")?, input(s, 3, "std_dev")?);
        let r = rs::langaus_mode_u(triple(p), triple(s))?;
        put(out, &[r.0, r.1])
    })
}
/// Langaus mode.
#[unsafe(no_mangle)]
pub extern "C" fn langaus_mode(location: f64, width: f64, sigma: f64, out: *mut f64) -> i32 {
    run(|| put(out, &[rs::langaus_mode(langaus(location, width, sigma))?]))
}

/// Fox-Wolfram moments; `momenta` has 3 values for each particle.
#[unsafe(no_mangle)]
pub extern "C" fn fox_wolfram(m: *const f64, n: usize, out: *mut f64, out_len: usize) -> i32 {
    run(|| {
        let p = triples(input(m, n.saturating_mul(3), "momenta")?);
        Ok(rs::fox_wolfram(&p, output(out, out_len, "out")?)?)
    })
}
/// Fox-Wolfram moments with uncertainties; `std_dev` has 3 values for each of `ns` particles.
#[unsafe(no_mangle)]
pub extern "C" fn fox_wolfram_u(
    m: *const f64,
    n: usize,
    s: *const f64,
    ns: usize,
    out: *mut f64,
    out_len: usize,
    out_sd: *mut f64,
) -> i32 {
    run(|| {
        let p = triples(input(m, n.saturating_mul(3), "momenta")?);
        let s = triples(input(s, ns.saturating_mul(3), "std_dev")?);
        let out = output(out, out_len, "out")?;
        Ok(rs::fox_wolfram_u(
            &p,
            &s,
            out,
            output(out_sd, out_len, "out_std_dev")?,
        )?)
    })
}

/// Jet image filter.
#[unsafe(no_mangle)]
pub extern "C" fn jet_image_filter(
    image: *const f64,
    rows: usize,
    cols: usize,
    kernel: *const f64,
    krows: usize,
    kcols: usize,
    out: *mut f64,
) -> i32 {
    run(|| {
        let img = input(image, rows.saturating_mul(cols), "image")?;
        let k = input(kernel, krows.saturating_mul(kcols), "kernel")?;
        let out = output(out, rows.saturating_mul(cols), "out")?;
        with_scratch(|s| rs::jet_image_filter(img, [rows, cols], k, [krows, kcols], out, s))
    })
}
/// Jet image filter with uncertainties.
#[unsafe(no_mangle)]
pub extern "C" fn jet_image_filter_u(
    image: *const f64,
    sd: *const f64,
    nsd: usize,
    rows: usize,
    cols: usize,
    kernel: *const f64,
    krows: usize,
    kcols: usize,
    out: *mut f64,
    out_sd: *mut f64,
) -> i32 {
    run(|| {
        let n = rows.saturating_mul(cols);
        let img = input(image, n, "image")?;
        let sd = input(sd, nsd, "std_dev")?;
        let k = input(kernel, krows.saturating_mul(kcols), "kernel")?;
        let out = output(out, n, "out")?;
        let out_sd = output(out_sd, n, "out_std_dev")?;
        with_scratch(|s| {
            rs::jet_image_filter_u(img, sd, [rows, cols], k, [krows, kcols], out, out_sd, s)
        })
    })
}

fn limits(tolerance: f64, t_max: f64, max_panels: usize) -> rs::InversionLimits<f64> {
    rs::InversionLimits {
        tolerance,
        t_max,
        max_panels,
    }
}
/// Density from the characteristic function `host_phi`; `out` is value, error.
#[unsafe(no_mangle)]
pub extern "C" fn density_at(x: f64, tol: f64, t_max: f64, panels: usize, out: *mut f64) -> i32 {
    run(|| {
        let r = rs::density_at(phi, x, &limits(tol, t_max, panels))?;
        put(out, &[r.value, r.error])
    })
}
/// Distribution from the characteristic function `host_phi`; `out` is value, error.
#[unsafe(no_mangle)]
pub extern "C" fn distribution_at(
    x: f64,
    tol: f64,
    t_max: f64,
    panels: usize,
    out: *mut f64,
) -> i32 {
    run(|| {
        let r = rs::distribution_at(phi, x, &limits(tol, t_max, panels))?;
        put(out, &[r.value, r.error])
    })
}

/// Length of the scratch for `compound_poisson`.
#[unsafe(no_mangle)]
pub extern "C" fn compound_poisson_scratch_len(n: usize, single_len: usize, out: *mut f64) -> i32 {
    run(|| {
        let len = rs::compound_poisson_scratch_len(n, single_len)?;
        // A length is below 2^53 here, so the cast is exact.
        put(out, &[f64::from(u32::try_from(len).unwrap_or(u32::MAX))])
    })
}
/// Compound Poisson by FFT.
#[unsafe(no_mangle)]
pub extern "C" fn compound_poisson(
    mean: f64,
    single: *const f64,
    ns: usize,
    out: *mut f64,
    n: usize,
) -> i32 {
    run(|| {
        let single = input(single, ns, "single")?;
        let out = output(out, n, "out")?;
        with_scratch(|s| rs::compound_poisson(mean, single, out, s))
    })
}
/// Compound Poisson by the Panjer recursion.
#[unsafe(no_mangle)]
pub extern "C" fn compound_poisson_panjer(
    mean: f64,
    single: *const f64,
    ns: usize,
    out: *mut f64,
    n: usize,
) -> i32 {
    run(|| {
        let single = input(single, ns, "single")?;
        Ok(rs::compound_poisson_panjer(
            mean,
            single,
            output(out, n, "out")?,
        )?)
    })
}
/// Compound Poisson with uncertainties.
#[unsafe(no_mangle)]
pub extern "C" fn compound_poisson_u(
    mean: f64,
    single: *const f64,
    ns: usize,
    std_mean: f64,
    std_single: *const f64,
    nss: usize,
    out: *mut f64,
    n: usize,
    out_sd: *mut f64,
) -> i32 {
    run(|| {
        let single = input(single, ns, "single")?;
        let ss = input(std_single, nss, "std_dev")?;
        let out = output(out, n, "out")?;
        let out_sd = output(out_sd, n, "out_std_dev")?;
        with_scratch(|s| rs::compound_poisson_u(mean, single, std_mean, ss, out, out_sd, s))
    })
}

/// Optimal filter; `out` is the amplitude variance and the time variance.
#[unsafe(no_mangle)]
pub extern "C" fn optimal_filter(
    pulse: *const f64,
    n: usize,
    slope: *const f64,
    cov: *const f64,
    amplitude: *mut f64,
    time: *mut f64,
    out: *mut f64,
) -> i32 {
    run(|| {
        let pulse = input(pulse, n, "pulse")?;
        let slope = input(slope, n, "slope")?;
        let cov = input(cov, n.saturating_mul(n), "covariance")?;
        let a = output(amplitude, n, "amplitude_weights")?;
        let t = output(time, n, "time_weights")?;
        let v = with_scratch(|s| rs::optimal_filter(pulse, slope, cov, a, t, s))?;
        put(out, &[v.0, v.1])
    })
}
/// Apply a filter; `out` is amplitude and amplitude-times-time.
#[unsafe(no_mangle)]
pub extern "C" fn apply_filter(
    samples: *const f64,
    n: usize,
    amplitude: *const f64,
    time: *const f64,
    out: *mut f64,
) -> i32 {
    run(|| {
        let s = input(samples, n, "samples")?;
        let a = input(amplitude, n, "amplitude_weights")?;
        let t = input(time, n, "time_weights")?;
        let r = rs::apply_filter(s, a, t)?;
        put(out, &[r.0, r.1])
    })
}
/// Apply a filter with uncertainties; `out` is two values and two uncertainties.
#[unsafe(no_mangle)]
pub extern "C" fn apply_filter_u(
    samples: *const f64,
    n: usize,
    amplitude: *const f64,
    time: *const f64,
    sd: *const f64,
    nsd: usize,
    out: *mut f64,
) -> i32 {
    run(|| {
        let s = input(samples, n, "samples")?;
        let a = input(amplitude, n, "amplitude_weights")?;
        let t = input(time, n, "time_weights")?;
        let sd = input(sd, nsd, "std_dev")?;
        let (v, u) = rs::apply_filter_u(s, a, t, sd)?;
        put(out, &[v.0, v.1, u.0, u.1])
    })
}

/// Length of the scratch for `smear`.
#[unsafe(no_mangle)]
pub extern "C" fn smear_scratch_len(n: usize, step: f64, resolution: f64, out: *mut f64) -> i32 {
    run(|| {
        let len = rs::smear_scratch_len(n, step, resolution)?;
        put(out, &[f64::from(u32::try_from(len).unwrap_or(u32::MAX))])
    })
}
/// Length of the scratch for `smear_kernel`.
#[unsafe(no_mangle)]
pub extern "C" fn smear_kernel_scratch_len(n: usize, kernel_len: usize, out: *mut f64) -> i32 {
    run(|| {
        let len = rs::smear_kernel_scratch_len(n, kernel_len)?;
        put(out, &[f64::from(u32::try_from(len).unwrap_or(u32::MAX))])
    })
}
/// Smear with a Gauss resolution.
#[unsafe(no_mangle)]
pub extern "C" fn smear(
    density: *const f64,
    n: usize,
    step: f64,
    resolution: f64,
    out: *mut f64,
) -> i32 {
    run(|| {
        let d = input(density, n, "density")?;
        let out = output(out, n, "out")?;
        with_scratch(|s| rs::smear(d, step, resolution, out, s))
    })
}
/// Smear with a table kernel.
#[unsafe(no_mangle)]
pub extern "C" fn smear_kernel(
    density: *const f64,
    n: usize,
    kernel: *const f64,
    nk: usize,
    out: *mut f64,
) -> i32 {
    run(|| {
        let d = input(density, n, "density")?;
        let k = input(kernel, nk, "kernel")?;
        let out = output(out, n, "out")?;
        with_scratch(|s| rs::smear_kernel(d, k, out, s))
    })
}
/// Smear with a Gauss resolution and uncertainties.
#[unsafe(no_mangle)]
pub extern "C" fn smear_u(
    density: *const f64,
    n: usize,
    sd: *const f64,
    nsd: usize,
    step: f64,
    resolution: f64,
    out: *mut f64,
    out_sd: *mut f64,
) -> i32 {
    run(|| {
        let d = input(density, n, "density")?;
        let sd = input(sd, nsd, "std_dev")?;
        let out = output(out, n, "out")?;
        let out_sd = output(out_sd, n, "out_std_dev")?;
        with_scratch(|s| rs::smear_u(d, sd, step, resolution, out, out_sd, s))
    })
}
/// Smear with a table kernel and uncertainties.
#[unsafe(no_mangle)]
pub extern "C" fn smear_kernel_u(
    density: *const f64,
    n: usize,
    sd: *const f64,
    nsd: usize,
    kernel: *const f64,
    nk: usize,
    out: *mut f64,
    out_sd: *mut f64,
) -> i32 {
    run(|| {
        let d = input(density, n, "density")?;
        let sd = input(sd, nsd, "std_dev")?;
        let k = input(kernel, nk, "kernel")?;
        let out = output(out, n, "out")?;
        let out_sd = output(out_sd, n, "out_std_dev")?;
        with_scratch(|s| rs::smear_kernel_u(d, sd, k, out, out_sd, s))
    })
}

/// Transverse momentum integral of the host function `host_f`; `out` is value, error.
#[unsafe(no_mangle)]
pub extern "C" fn transverse_momentum(q: f64, step: f64, terms: usize, out: *mut f64) -> i32 {
    run(|| {
        let r = rs::transverse_momentum(host, q, step, terms)?;
        put(out, &[r.value, r.error])
    })
}

/// Beam tune.
#[unsafe(no_mangle)]
pub extern "C" fn beam_tune(turns: *const f64, n: usize, out: *mut f64) -> i32 {
    run(|| {
        let t = input(turns, n, "turns")?;
        let v = with_scratch(|s| rs::beam_tune(t, s))?;
        put(out, &[v])
    })
}
/// Beam tune with its uncertainty; `out` is tune, uncertainty.
#[unsafe(no_mangle)]
pub extern "C" fn beam_tune_u(
    turns: *const f64,
    n: usize,
    sd: *const f64,
    nsd: usize,
    out: *mut f64,
) -> i32 {
    run(|| {
        let t = input(turns, n, "turns")?;
        let sd = input(sd, nsd, "std_dev")?;
        let v = with_scratch(|s| rs::beam_tune_u(t, sd, s))?;
        put(out, &[v.0, v.1])
    })
}

/// Wiener deconvolution.
#[unsafe(no_mangle)]
pub extern "C" fn wiener_deconvolve(
    data: *const f64,
    n: usize,
    response: *const f64,
    noise: *const f64,
    signal: *const f64,
    out: *mut f64,
) -> i32 {
    run(|| {
        let d = input(data, n, "data")?;
        let r = input(response, n, "response")?;
        let nz = input(noise, n, "noise_power")?;
        let sg = input(signal, n, "signal_power")?;
        let out = output(out, n, "out")?;
        with_scratch(|s| rs::wiener_deconvolve(d, r, nz, sg, out, s))
    })
}
/// Wiener deconvolution with uncertainties.
#[unsafe(no_mangle)]
pub extern "C" fn wiener_deconvolve_u(
    data: *const f64,
    n: usize,
    response: *const f64,
    noise: *const f64,
    signal: *const f64,
    sd: *const f64,
    nsd: usize,
    out: *mut f64,
    out_sd: *mut f64,
) -> i32 {
    run(|| {
        let d = input(data, n, "data")?;
        let r = input(response, n, "response")?;
        let nz = input(noise, n, "noise_power")?;
        let sg = input(signal, n, "signal_power")?;
        let sd = input(sd, nsd, "std_dev")?;
        let out = output(out, n, "out")?;
        let out_sd = output(out_sd, n, "out_std_dev")?;
        with_scratch(|s| rs::wiener_deconvolve_u(d, r, nz, sg, sd, out, out_sd, s))
    })
}

fn thrust_values(t: &rs::Thrust<f64>) -> [f64; 12] {
    [
        t.thrust,
        t.axis[0],
        t.axis[1],
        t.axis[2],
        t.major,
        t.major_axis[0],
        t.major_axis[1],
        t.major_axis[2],
        t.minor,
        t.minor_axis[0],
        t.minor_axis[1],
        t.minor_axis[2],
    ]
}
fn sphericity_values(s: &rs::Sphericity<f64>) -> [f64; 5] {
    let e = s.eigenvalues;
    [s.sphericity, s.aplanarity, e[0], e[1], e[2]]
}
fn tensor_values(l: &rs::LinearTensor<f64>) -> [f64; 5] {
    let e = l.eigenvalues;
    [l.c, l.d, e[0], e[1], e[2]]
}

/// Thrust; `out` has 12 values: thrust, axis, major, major axis, minor, minor axis.
#[unsafe(no_mangle)]
pub extern "C" fn thrust(m: *const f64, n: usize, out: *mut f64) -> i32 {
    run(|| {
        let p = triples(input(m, n.saturating_mul(3), "momenta")?);
        put(out, &thrust_values(&rs::thrust(&p)?))
    })
}
/// Thrust with the uncertainty of the thrust; `out` has 12 values, `out_sd` has 1.
#[unsafe(no_mangle)]
pub extern "C" fn thrust_u(
    m: *const f64,
    n: usize,
    s: *const f64,
    ns: usize,
    out: *mut f64,
    out_sd: *mut f64,
) -> i32 {
    run(|| {
        let p = triples(input(m, n.saturating_mul(3), "momenta")?);
        let s = triples(input(s, ns.saturating_mul(3), "std_dev")?);
        let (t, u) = rs::thrust_u(&p, &s)?;
        put(out, &thrust_values(&t))?;
        put(out_sd, &[u])
    })
}
/// Sphericity; `out` has 5 values: sphericity, aplanarity and 3 eigenvalues.
#[unsafe(no_mangle)]
pub extern "C" fn sphericity(m: *const f64, n: usize, out: *mut f64) -> i32 {
    run(|| {
        let p = triples(input(m, n.saturating_mul(3), "momenta")?);
        put(out, &sphericity_values(&rs::sphericity(&p)?))
    })
}
/// Sphericity with uncertainties; `out` has 5 values, `out_sd` has 2.
#[unsafe(no_mangle)]
pub extern "C" fn sphericity_u(
    m: *const f64,
    n: usize,
    s: *const f64,
    ns: usize,
    out: *mut f64,
    out_sd: *mut f64,
) -> i32 {
    run(|| {
        let p = triples(input(m, n.saturating_mul(3), "momenta")?);
        let s = triples(input(s, ns.saturating_mul(3), "std_dev")?);
        let (v, u) = rs::sphericity_u(&p, &s)?;
        put(out, &sphericity_values(&v))?;
        put(out_sd, &u)
    })
}
/// Linear tensor; `out` has 5 values: C, D and 3 eigenvalues.
#[unsafe(no_mangle)]
pub extern "C" fn linear_tensor(m: *const f64, n: usize, out: *mut f64) -> i32 {
    run(|| {
        let p = triples(input(m, n.saturating_mul(3), "momenta")?);
        put(out, &tensor_values(&rs::linear_tensor(&p)?))
    })
}
/// Linear tensor with uncertainties; `out` has 5 values, `out_sd` has 2.
#[unsafe(no_mangle)]
pub extern "C" fn linear_tensor_u(
    m: *const f64,
    n: usize,
    s: *const f64,
    ns: usize,
    out: *mut f64,
    out_sd: *mut f64,
) -> i32 {
    run(|| {
        let p = triples(input(m, n.saturating_mul(3), "momenta")?);
        let s = triples(input(s, ns.saturating_mul(3), "std_dev")?);
        let (v, u) = rs::linear_tensor_u(&p, &s)?;
        put(out, &tensor_values(&v))?;
        put(out_sd, &u)
    })
}
/// Length of the work buffer of the isotropy for `n` particles; `out` has 1 value.
#[unsafe(no_mangle)]
pub extern "C" fn event_isotropy_work_len(n: usize, out: *mut f64) -> i32 {
    run(|| {
        let len = u32::try_from(rs::event_isotropy_work_len(n)).unwrap_or(u32::MAX);
        put(out, &[f64::from(len)])
    })
}
/// Ring isotropy in radians with the arc metric; the work buffer is made inside; `out` has 1 value.
#[unsafe(no_mangle)]
pub extern "C" fn event_isotropy(m: *const f64, n: usize, ring: usize, out: *mut f64) -> i32 {
    run(|| {
        let p = triples(input(m, n.saturating_mul(3), "momenta")?);
        let d = with_scratch(|w| rs::event_isotropy(&p, ring, rs::RingMetric::default(), w))?;
        put(out, &[d])
    })
}
