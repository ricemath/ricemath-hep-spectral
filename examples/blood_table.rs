//! Deterministic locked-libm reference rows for native Blood replay.

use ricemath_hep_spectral::{
    Error, Float, RingMetric, apply_filter, beam_tune, compound_poisson, compound_poisson_panjer,
    compound_poisson_scratch_len, compound_poisson_u, event_isotropy, event_isotropy_work_len,
    jet_image_filter, jet_image_filter_u, linear_tensor, linear_tensor_u, optimal_filter, smear,
    smear_kernel, smear_kernel_scratch_len, smear_kernel_u, smear_scratch_len, smear_u,
    wiener_deconvolve, wiener_deconvolve_u,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    // Error rows retain the original native error coverage.
    let mut out = io::BufWriter::new(io::stdout().lock());
    let name = "x";
    let reason = "must be finite";
    let error = Error::InvalidInput { name, reason };
    writeln!(out, "InvalidInput\t{name}\t{reason}\t{error}")?;
    let name = "out";
    let expected = 4;
    let found = 3;
    let error = Error::Length {
        name,
        expected,
        found,
    };
    writeln!(out, "Length\t{name}\t{expected}\t{found}\t{error}")?;
    let function = "f";
    let error = Error::Overflow { function };
    writeln!(out, "Overflow\t{function}\t{error}")?;
    writeln!(out, "Write\t{}", Error::Write)?;
    math_rows(&mut out)?;
    pulse_rows(&mut out)?;
    tune_rows(&mut out)?;
    waveform_rows(&mut out)?;
    image_rows(&mut out)?;
    pileup_rows(&mut out)?;
    smear_rows(&mut out)?;
    event_shapes_rows(&mut out)?;
    out.flush()?;
    // Internal libm functions are crate-private. Compile their unchanged locked
    // sources in an isolated Rust driver, then append its text rows only.
    let reference = std::process::Command::new("python3")
        .args(["-I", "blood/generate_math_tests.py", "--table"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    if !reference.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&reference.stderr)));
    }
    out.write_all(&reference.stdout)?;
    out.flush()
}

// All bit patterns are source inputs. Expected values always come from libm.
fn math_rows(out: &mut impl Write) -> io::Result<()> {
    let mut inputs = vec![
        0,
        1,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x7fef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0x7ff8_0000_0000_0123,
    ];
    // Include both sides of every branch threshold in the translated sources.
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("blood/hep_spectral");
    for entry in std::fs::read_dir(source)? {
        let path = entry?.path();
        if !path
            .file_name()
            .is_some_and(|s| s.to_string_lossy().starts_with("math_"))
            || path.to_string_lossy().ends_with("_tests.blood")
        {
            continue;
        }
        for word in std::fs::read_to_string(path)?
            .split(|c: char| !c.is_ascii_hexdigit() && c != 'x' && c != '_')
        {
            if let Some(hex) = word.strip_prefix("0x") {
                if let Ok(value) = u64::from_str_radix(&hex.replace('_', ""), 16) {
                    let bits = if u32::try_from(value).is_ok() {
                        value << 32
                    } else {
                        value
                    };
                    inputs.extend([bits.wrapping_sub(1), bits, bits.wrapping_add(1)]);
                }
            }
        }
    }
    // Fixed full-width recurrence, with no runtime seed or random source.
    let mut state = 1u64;
    for _ in 0..2048 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        inputs.push(state);
    }
    for value in [
        709.782_712_893_384_f64,
        708.396_418_532_264_1,
        745.133_219_101_941_1,
    ] {
        let bits = value.to_bits();
        inputs.extend([bits - 1, bits, bits + 1]);
    }
    inputs.sort_unstable();
    inputs.dedup();
    let positive = inputs.clone();
    inputs.extend(positive.into_iter().map(|v| v | (1 << 63)));
    inputs.sort_unstable();
    inputs.dedup();
    for bits in inputs {
        let x = f64::from_bits(bits);
        let y = f64::from_bits(bits.rotate_left(29));
        for (name, value) in [
            ("atan", libm::atan(x)),
            ("atan2", libm::atan2(x, y)),
            ("hypot", libm::hypot(x, y)),
            ("cos", libm::cos(x)),
            ("exp", libm::exp(x)),
            ("log", libm::log(x)),
        ] {
            writeln!(out, "{name}\t{bits}\t{}\t{}", y.to_bits(), value.to_bits())?;
        }
        let (s, c) = libm::sincos(x);
        writeln!(out, "sincos\t{bits}\t{}\t{}", s.to_bits(), c.to_bits())?;
    }
    single_rows(out)
}

fn single_rows(out: &mut impl Write) -> io::Result<()> {
    let mut singles = vec![
        0u32,
        1,
        0x007f_ffff,
        0x0080_0000,
        0x7f7f_ffff,
        0x7f80_0000,
        0x7fc0_0123,
    ];
    // Every single-precision threshold, including the adjacent representable values.
    for high in [
        0x3100_0000_u32,
        0x4016_cbe3,
        0x42cf_f1b5,
        0x3eb1_7218,
        0x3f85_1592,
        0x3f35_04f3,
        0x0010_0000,
        0x3180_0000,
        0x3300_0000,
        0x3900_0000,
        0x3980_0000,
        0x3ee0_0000,
        0x3f30_0000,
        0x3f49_0fda,
        0x3f49_0fdb,
        0x3f80_0000,
        0x3f98_0000,
        0x401c_0000,
        0x407b_53d1,
        0x40af_eddf,
        0x40e2_31d5,
        0x4110_0000,
        0x42ae_ac50,
        0x42b1_7218,
        0x42cf_f1b4,
        0x4c80_0000,
        0x4dc9_0fdb,
        0x5080_0000,
    ] {
        singles.extend([high - 1, high, high + 1]);
    }
    let mut state = 1u32;
    for _ in 0..2048 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        singles.push(state);
    }
    let positive = singles.clone();
    singles.extend(positive.into_iter().map(|v| v | (1 << 31)));
    singles.sort_unstable();
    singles.dedup();
    for bits in singles {
        let x = f32::from_bits(bits);
        let y = f32::from_bits(bits.rotate_left(13));
        for (name, value) in [
            ("atanf", libm::atanf(x)),
            ("atan2f", libm::atan2f(x, y)),
            ("hypotf", libm::hypotf(x, y)),
            ("cosf", libm::cosf(x)),
            ("expf", libm::expf(x)),
            ("logf", libm::logf(x)),
        ] {
            writeln!(out, "{name}\t{bits}\t{}\t{}", y.to_bits(), value.to_bits())?;
        }
        let (s, c) = libm::sincosf(x);
        writeln!(out, "sincosf\t{bits}\t{}\t{}", s.to_bits(), c.to_bits())?;
    }
    Ok(())
}

/// Inputs of the `optimal_filter` lines of the fixture file values.tsv (pulse, slope, covariance).
const FIXTURE_FILTERS: [(&[f64], &[f64], &[f64]); 3] = [
    (
        &[
            0.333_333_333_333_333_3,
            0.444_444_444_444_444_4,
            0.333_333_333_333_333_3,
        ],
        &[0.0, 0.5, 0.3125],
        &[
            1.0,
            0.333_333_333_333_333_3,
            0.111_111_111_111_111_1,
            0.333_333_333_333_333_3,
            1.0,
            0.333_333_333_333_333_3,
            0.111_111_111_111_111_1,
            0.333_333_333_333_333_3,
            1.0,
        ],
    ),
    (
        &[0.2, 0.32, 0.36, 0.32, 0.2],
        &[0.4375, 0.25, -0.3125, 0.0, -0.3125],
        &[
            1.0,
            0.333_333_333_333_333_3,
            0.111_111_111_111_111_1,
            0.052_631_578_947_368_42,
            0.030_303_030_303_030_304,
            0.333_333_333_333_333_3,
            1.0,
            0.333_333_333_333_333_3,
            0.111_111_111_111_111_1,
            0.052_631_578_947_368_42,
            0.111_111_111_111_111_1,
            0.333_333_333_333_333_3,
            1.0,
            0.333_333_333_333_333_3,
            0.111_111_111_111_111_1,
            0.052_631_578_947_368_42,
            0.111_111_111_111_111_1,
            0.333_333_333_333_333_3,
            1.0,
            0.333_333_333_333_333_3,
            0.030_303_030_303_030_304,
            0.052_631_578_947_368_42,
            0.111_111_111_111_111_1,
            0.333_333_333_333_333_3,
            1.0,
        ],
    ),
    (
        &[
            0.142_857_142_857_142_85,
            0.244_897_959_183_673_46,
            0.306_122_448_979_591_84,
            0.326_530_612_244_897_93,
            0.306_122_448_979_591_84,
            0.244_897_959_183_673_46,
            0.142_857_142_857_142_85,
        ],
        &[-0.375, 0.25, 0.25, -0.3125, -0.4375, 0.125, -0.0625],
        &[
            1.0,
            0.333_333_333_333_333_3,
            0.111_111_111_111_111_1,
            0.052_631_578_947_368_42,
            0.030_303_030_303_030_304,
            0.019_607_843_137_254_9,
            0.013_698_630_136_986_3,
            0.333_333_333_333_333_3,
            1.0,
            0.333_333_333_333_333_3,
            0.111_111_111_111_111_1,
            0.052_631_578_947_368_42,
            0.030_303_030_303_030_304,
            0.019_607_843_137_254_9,
            0.111_111_111_111_111_1,
            0.333_333_333_333_333_3,
            1.0,
            0.333_333_333_333_333_3,
            0.111_111_111_111_111_1,
            0.052_631_578_947_368_42,
            0.030_303_030_303_030_304,
            0.052_631_578_947_368_42,
            0.111_111_111_111_111_1,
            0.333_333_333_333_333_3,
            1.0,
            0.333_333_333_333_333_3,
            0.111_111_111_111_111_1,
            0.052_631_578_947_368_42,
            0.030_303_030_303_030_304,
            0.052_631_578_947_368_42,
            0.111_111_111_111_111_1,
            0.333_333_333_333_333_3,
            1.0,
            0.333_333_333_333_333_3,
            0.111_111_111_111_111_1,
            0.019_607_843_137_254_9,
            0.030_303_030_303_030_304,
            0.052_631_578_947_368_42,
            0.111_111_111_111_111_1,
            0.333_333_333_333_333_3,
            1.0,
            0.333_333_333_333_333_3,
            0.013_698_630_136_986_3,
            0.019_607_843_137_254_9,
            0.030_303_030_303_030_304,
            0.052_631_578_947_368_42,
            0.111_111_111_111_111_1,
            0.333_333_333_333_333_3,
            1.0,
        ],
    ),
];

fn bits64(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn bits32(x: f32) -> String {
    format!("{:08x}", x.to_bits())
}

fn list<T: Float>(values: &[T], bits: fn(T) -> String) -> String {
    let parts: Vec<String> = values.iter().map(|&v| bits(v)).collect();
    parts.join(",")
}

fn convert<T: Float>(values: &[f64]) -> Vec<T> {
    values.iter().map(|&v| T::from_f64(v)).collect()
}

// One `optimal_filter` line: inputs as bits, three list lengths, then the result.
fn filter_line<T: Float>(
    out: &mut impl Write,
    name: &str,
    bits: fn(T) -> String,
    case: (&[T], &[T], &[T]),
    lengths: (usize, usize, usize),
) -> io::Result<()> {
    let (pulse, slope, covariance) = case;
    let mut a = vec![T::ZERO; lengths.0];
    let mut b = vec![T::ZERO; lengths.1];
    let mut work = vec![T::ZERO; lengths.2];
    let result = optimal_filter(pulse, slope, covariance, &mut a, &mut b, &mut work);
    let text = match result {
        Ok((va, vb)) => format!(
            "{},{};{};{}",
            bits(va),
            bits(vb),
            list(&a, bits),
            list(&b, bits)
        ),
        Err(error) => format!("Error:{error}"),
    };
    writeln!(
        out,
        "{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{text}",
        list(pulse, bits),
        list(slope, bits),
        list(covariance, bits),
        lengths.0,
        lengths.1,
        lengths.2
    )
}

fn apply_line<T: Float>(
    out: &mut impl Write,
    name: &str,
    bits: fn(T) -> String,
    case: (&[T], &[T], &[T]),
) -> io::Result<()> {
    let text = match apply_filter(case.0, case.1, case.2) {
        Ok((x, y)) => format!("{},{}", bits(x), bits(y)),
        Err(error) => format!("Error:{error}"),
    };
    writeln!(
        out,
        "{name}\t{}\t{}\t{}\t{text}",
        list(case.0, bits),
        list(case.1, bits),
        list(case.2, bits)
    )
}

type ErrorCase<'a, T> = (&'a [T], &'a [T], &'a [T], (usize, usize, usize));

fn pulse_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let filter = format!("optimal_filter{suffix}");
    let apply = format!("apply_filter{suffix}");
    let f = |v: f64| T::from_f64(v);
    for (p, s, c) in FIXTURE_FILTERS {
        let (p, s, c) = (convert::<T>(p), convert::<T>(s), convert::<T>(c));
        let n = p.len();
        filter_line(out, &filter, bits, (&p, &s, &c), (n, n, n * n + 2 * n))?;
        // Weights from this line feed the `apply_filter` cases.
        let (mut a, mut b) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        optimal_filter(
            &p,
            &s,
            &c,
            &mut a,
            &mut b,
            &mut vec![T::ZERO; n * n + 2 * n],
        )
        .ok();
        apply_line(out, &apply, bits, (&p, &a, &b))?;
    }
    let id = [f(1.0), f(0.0), f(0.0), f(1.0)];
    let (p, s) = ([f(1.0), f(0.0)], [f(0.0), f(1.0)]);
    let nan = f(f64::NAN);
    let inf = f(f64::INFINITY);
    let big = T::from_f64(1e30);
    let errors: [ErrorCase<'_, T>; 13] = [
        (&[f(1.0)], &[f(0.0)], &[f(1.0)], (2, 2, 8)),
        (&[nan, f(0.0)], &s, &id, (2, 2, 8)),
        (&p, &[f(0.0)], &id, (2, 2, 8)),
        (&p, &[f(0.0), inf], &id, (2, 2, 8)),
        (&p, &s, &[f(1.0), f(0.0), f(1.0)], (2, 2, 8)),
        (&p, &s, &[f(1.0), nan, f(0.0), f(1.0)], (2, 2, 8)),
        (&p, &s, &id, (1, 2, 8)),
        (&p, &s, &id, (2, 1, 8)),
        (&p, &s, &id, (2, 2, 7)),
        (&p, &s, &[f(1.0), f(0.5), f(0.0), f(1.0)], (2, 2, 8)),
        (&p, &s, &[f(1.0), f(2.0), f(2.0), f(1.0)], (2, 2, 8)),
        (&p, &[f(0.0), f(0.0)], &id, (2, 2, 8)),
        (&[big, f(1.0)], &[f(0.0), f(1.0)], &id, (2, 2, 8)),
    ];
    for (p, s, c, lengths) in errors {
        filter_line(out, &filter, bits, (p, s, c), lengths)?;
    }
    let parallel = [f(1.0), f(2.0)];
    filter_line(
        out,
        &filter,
        bits,
        (&parallel, &[f(2.0), f(4.0)], &id),
        (2, 2, 8),
    )?;
    let overflow = [T::from_f64(1e200), f(1.0)];
    // Overflow needs a value beyond the range of the type.
    filter_line(out, &filter, bits, (&overflow, &s, &id), (2, 2, 8))?;
    let w = [f(1.0), f(1.0)];
    let apply_errors: [(&[T], &[T], &[T]); 6] = [
        (&[], &[], &[]),
        (&[nan], &[f(1.0)], &[f(1.0)]),
        (&[f(1.0), f(2.0)], &[f(1.0)], &w),
        (&[f(1.0)], &[nan], &[f(1.0)]),
        (&[f(1.0), f(2.0)], &w, &[f(1.0)]),
        (&[big], &[big], &[f(1.0)]),
    ];
    for case in apply_errors {
        apply_line(out, &apply, bits, case)?;
    }
    Ok(())
}

fn pulse_rows(out: &mut impl Write) -> io::Result<()> {
    pulse_cases::<f64>(out, "", bits64)?;
    pulse_cases::<f32>(out, "_f32", bits32)
}

// One `beam_tune` line: the turns as bits, the length of `work`, then the result.
fn tune_line<T: Float>(
    out: &mut impl Write,
    name: &str,
    bits: fn(T) -> String,
    turns: &[T],
    work_len: usize,
) -> io::Result<()> {
    let mut work = vec![T::ZERO; work_len];
    let text = match beam_tune(turns, &mut work) {
        Ok(tune) => bits(tune),
        Err(error) => format!("Error:{error}"),
    };
    writeln!(out, "{name}\t{}\t{work_len}\t{text}", list(turns, bits))
}

fn tune_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let name = format!("beam_tune{suffix}");
    let f = |v: f64| T::from_f64(v);
    // The tones of the fixture lines of values.tsv: cos(2 pi (tune j + phase)).
    for tune in [0.12, 0.271_828_182_8, 0.31, 0.432_1] {
        let x: Vec<T> = (0..256_u32)
            .map(|j| {
                f(libm::cos(
                    core::f64::consts::TAU * (tune * f64::from(j) + 0.1),
                ))
            })
            .collect();
        tune_line(out, &name, bits, &x, x.len())?;
    }
    // The samples of the unit tests of tests/edge_inputs.rs.
    let eight: Vec<T> = [0.0, 0.31, 0.59, 0.81, 0.95, 0.99, 0.91, 0.77]
        .iter()
        .map(|&v| f(v))
        .collect();
    tune_line(out, &name, bits, &eight, 8)?;
    // Extra work entries stay unchanged and give the same result.
    tune_line(out, &name, bits, &eight, 11)?;
    // A constant signal: the DC line dominates and the tune is zero.
    let dc = vec![f(1.0); 16];
    tune_line(out, &name, bits, &dc, 16)?;
    // An alternating signal: the largest line is at the Nyquist end point.
    let alternating: Vec<T> = (0..16)
        .map(|j| f(if j % 2 == 0 { 1.0 } else { -1.0 }))
        .collect();
    tune_line(out, &name, bits, &alternating, 16)?;
    // Error cases in the order of the checks.
    let short = [f(1.0), f(2.0), f(3.0)];
    tune_line(out, &name, bits, &short, 3)?;
    let with_nan = [
        f(0.0),
        f(0.31),
        f(f64::NAN),
        f(0.81),
        f(0.95),
        f(0.99),
        f(0.91),
        f(0.77),
    ];
    tune_line(out, &name, bits, &with_nan, 8)?;
    let with_inf = [
        f(0.0),
        f(0.31),
        f(0.59),
        f(0.81),
        f(0.95),
        f(f64::INFINITY),
        f(0.91),
        f(0.77),
    ];
    tune_line(out, &name, bits, &with_inf, 8)?;
    tune_line(out, &name, bits, &eight, 7)?;
    tune_line(out, &name, bits, &[f(0.0); 6], 6)?;
    // The window is zero at both ends: only the end samples are not zero.
    let ends = [f(1.0), f(0.0), f(0.0), f(1.0)];
    tune_line(out, &name, bits, &ends, 4)
}

fn tune_rows(out: &mut impl Write) -> io::Result<()> {
    tune_cases::<f64>(out, "", bits64)?;
    tune_cases::<f32>(out, "_f32", bits32)
}

// The data, response, noise and signal inputs of the fixture lines of values.tsv.
const WAVE_EIGHT: [&[f64]; 4] = [
    &[
        -0.1875, 0.9375, 1.0, -1.0, -0.46875, -1.65625, -1.34375, -0.90625,
    ],
    &[
        1.0,
        0.606_530_659_712_633_4,
        0.367_879_441_171_442_33,
        0.223_130_160_148_429_82,
        0.135_335_283_236_612_7,
        0.082_084_998_623_898_8,
        0.049_787_068_367_863_944,
        0.030_197_383_422_318_5,
    ],
    &[0.25, 0.375, 0.5, 0.25, 0.375, 0.25, 0.5, 0.375],
    &[
        4.0,
        2.0,
        1.333_333_333_333_333_3,
        1.0,
        0.8,
        1.0,
        1.333_333_333_333_333_3,
        2.0,
    ],
];

const WAVE_FIFTEEN: [&[f64]; 4] = [
    &[
        -0.03125, -0.34375, 1.1875, -1.78125, 1.65625, 1.875, 1.625, 1.09375, 1.9375, -0.46875,
        1.21875, -1.3125, 1.875, -0.15625, -1.84375,
    ],
    &[
        1.0,
        0.606_530_659_712_633_4,
        0.367_879_441_171_442_33,
        0.223_130_160_148_429_82,
        0.135_335_283_236_612_7,
        0.082_084_998_623_898_8,
        0.049_787_068_367_863_944,
        0.030_197_383_422_318_5,
        0.018_315_638_888_734_18,
        0.011_108_996_538_242_306,
        0.006_737_946_999_085_467,
        0.004_086_771_438_464_067,
        0.002_478_752_176_666_358_5,
        0.001_503_439_192_977_572_4,
        0.000_911_881_965_554_516_2,
    ],
    &[
        0.25, 0.375, 0.5, 0.25, 0.375, 0.5, 0.25, 0.375, 0.375, 0.25, 0.5, 0.375, 0.25, 0.5, 0.375,
    ],
    &[
        4.0,
        2.0,
        1.333_333_333_333_333_3,
        1.0,
        0.8,
        0.666_666_666_666_666_6,
        0.571_428_571_428_571_4,
        0.5,
        0.5,
        0.571_428_571_428_571_4,
        0.666_666_666_666_666_6,
        0.8,
        1.0,
        1.333_333_333_333_333_3,
        2.0,
    ],
];

// One `wiener_deconvolve` line: four inputs as bits, the length of `out` and of
// `scratch`, then the result.
fn wiener_line<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
    inputs: [&[T]; 4],
    lengths: (usize, usize),
) -> io::Result<()> {
    let mut o = vec![T::ZERO; lengths.0];
    let mut s = vec![T::ZERO; lengths.1];
    let [d, h, np, sp] = inputs;
    let text = match wiener_deconvolve(d, h, np, sp, &mut o, &mut s) {
        Ok(()) => list(&o, bits),
        Err(error) => format!("Error:{error}"),
    };
    writeln!(
        out,
        "wiener_deconvolve{suffix}\t{}\t{}\t{}\t{}\t{}\t{}\t{text}",
        list(d, bits),
        list(h, bits),
        list(np, bits),
        list(sp, bits),
        lengths.0,
        lengths.1
    )
}

// One `wiener_deconvolve_u` line: five inputs, three lengths, then the result.
fn wiener_u_line<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
    inputs: [&[T]; 5],
    lengths: (usize, usize, usize),
) -> io::Result<()> {
    let mut o = vec![T::ZERO; lengths.0];
    let mut q = vec![T::ZERO; lengths.1];
    let mut s = vec![T::ZERO; lengths.2];
    let [d, h, np, sp, sd] = inputs;
    let text = match wiener_deconvolve_u(d, h, np, sp, sd, &mut o, &mut q, &mut s) {
        Ok(()) => format!("{};{}", list(&o, bits), list(&q, bits)),
        Err(error) => format!("Error:{error}"),
    };
    writeln!(
        out,
        "wiener_deconvolve_u{suffix}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{text}",
        list(d, bits),
        list(h, bits),
        list(np, bits),
        list(sp, bits),
        list(sd, bits),
        lengths.0,
        lengths.1,
        lengths.2
    )
}

type WaveCase<'a, T> = ([&'a [T]; 4], (usize, usize));
type WaveUCase<'a, T> = ([&'a [T]; 5], (usize, usize, usize));

fn wave_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = |v: f64| T::from_f64(v);
    let eight = WAVE_EIGHT.map(convert::<T>);
    let fifteen = WAVE_FIFTEEN.map(convert::<T>);
    let [e0, e1, e2, e3] = &eight;
    let [f0, f1, f2, f3] = &fifteen;
    // The fixture lines: a radix-two length and a direct transform length.
    wiener_line(out, suffix, bits, [e0, e1, e2, e3], (8, 48))?;
    wiener_line(out, suffix, bits, [f0, f1, f2, f3], (15, 90))?;
    // The example of the documentation, with extra buffer entries.
    let unit = [f(1.0), f(0.0)];
    let ones = [f(1.0), f(1.0)];
    let data = [f(2.0), f(4.0)];
    wiener_line(out, suffix, bits, [&data, &unit, &ones, &ones], (2, 12))?;
    wiener_line(out, suffix, bits, [&data, &unit, &ones, &ones], (3, 14))?;
    // The edge lengths one and three.
    wiener_line(
        out,
        suffix,
        bits,
        [&[f(2.0)], &[f(1.0)], &[f(0.0)], &[f(1.0)]],
        (1, 6),
    )?;
    let three = [f(3.0), f(6.0), f(9.0)];
    let zero3 = [f(0.0); 3];
    wiener_line(
        out,
        suffix,
        bits,
        [&three, &[f(1.0), f(0.0), f(0.0)], &zero3, &[f(1.0); 3]],
        (3, 18),
    )?;
    // Error cases in the order of the checks.
    let nan = f(f64::NAN);
    let inf = f(f64::INFINITY);
    let big = T::from_f64(1e30);
    let errors: [WaveCase<'_, T>; 13] = [
        ([&[], &[], &[], &[]], (2, 12)),
        ([&[nan, f(1.0)], &unit, &ones, &ones], (2, 12)),
        ([&data, &[f(1.0)], &ones, &ones], (2, 12)),
        ([&data, &[inf, f(0.0)], &ones, &ones], (2, 12)),
        ([&data, &unit, &[f(1.0)], &ones], (2, 12)),
        ([&data, &unit, &[nan, f(1.0)], &ones], (2, 12)),
        ([&data, &unit, &ones, &[f(1.0)]], (2, 12)),
        ([&data, &unit, &ones, &[f(1.0), inf]], (2, 12)),
        ([&data, &unit, &[f(-1.0), f(1.0)], &ones], (2, 12)),
        ([&data, &unit, &ones, &[f(1.0), f(0.0)]], (2, 12)),
        ([&data, &unit, &ones, &ones], (1, 12)),
        ([&data, &unit, &ones, &ones], (2, 11)),
        ([&data, &[f(0.0), f(0.0)], &[f(0.0); 2], &ones], (2, 12)),
    ];
    for (inputs, lengths) in errors {
        wiener_line(out, suffix, bits, inputs, lengths)?;
    }
    // Overflow of the filter denominator.
    wiener_line(
        out,
        suffix,
        bits,
        [&data, &[big, f(0.0)], &ones, &ones],
        (2, 12),
    )?;
    wave_u_cases::<T>(out, suffix, bits)
}

fn wave_u_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = |v: f64| T::from_f64(v);
    let eight = WAVE_EIGHT.map(convert::<T>);
    let fifteen = WAVE_FIFTEEN.map(convert::<T>);
    let [e0, e1, e2, e3] = &eight;
    let [f0, f1, f2, f3] = &fifteen;
    let unit = [f(1.0), f(0.0)];
    let ones = [f(1.0), f(1.0)];
    let data = [f(2.0), f(4.0)];
    let nan = f(f64::NAN);
    let big = T::from_f64(1e30);
    // The uncertainty form.
    let sd = [f(0.2)];
    wiener_u_line(
        out,
        suffix,
        bits,
        [&data, &unit, &ones, &ones, &sd],
        (2, 2, 12),
    )?;
    wiener_u_line(
        out,
        suffix,
        bits,
        [&data, &unit, &ones, &ones, &[f(0.2), f(0.3)]],
        (2, 2, 12),
    )?;
    wiener_u_line(out, suffix, bits, [e0, e1, e2, e3, &[f(0.1)]], (8, 8, 48))?;
    wiener_u_line(out, suffix, bits, [f0, f1, f2, f3, &[f(0.1)]], (15, 15, 90))?;
    wiener_u_line(
        out,
        suffix,
        bits,
        [&data, &unit, &ones, &ones, &[f(0.0), f(0.0)]],
        (2, 2, 12),
    )?;
    let u_errors: [WaveUCase<'_, T>; 6] = [
        ([&[], &[], &[], &[], &sd], (2, 2, 12)),
        ([&data, &unit, &ones, &ones, &[f(1.0); 3]], (2, 2, 12)),
        ([&data, &unit, &ones, &ones, &[f(-1.0)]], (2, 2, 12)),
        ([&data, &unit, &ones, &ones, &[nan, f(1.0)]], (2, 2, 12)),
        ([&data, &unit, &ones, &ones, &sd], (2, 1, 12)),
        ([&data, &unit, &ones, &ones, &sd], (2, 2, 11)),
    ];
    for (inputs, lengths) in u_errors {
        wiener_u_line(out, suffix, bits, inputs, lengths)?;
    }
    wiener_u_line(
        out,
        suffix,
        bits,
        [&data, &unit, &ones, &ones, &sd],
        (1, 2, 12),
    )?;
    wiener_u_line(
        out,
        suffix,
        bits,
        [&data, &[big, f(0.0)], &ones, &ones, &sd],
        (2, 2, 12),
    )?;
    wave_huge_cases::<T>(out, suffix, bits)?;
    // A deviation whose square does not fit.
    wiener_u_line(
        out,
        suffix,
        bits,
        [&data, &unit, &ones, &ones, &[big, big]],
        (2, 2, 12),
    )
}

fn wave_huge_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = |v: f64| T::from_f64(v);
    let unit = [f(1.0), f(0.0)];
    let ones = [f(1.0), f(1.0)];
    let data = [f(2.0), f(4.0)];
    let sd = [f(0.2)];
    // Values beyond the range of the narrow type do not exist in `f32`; use the wide range.
    if suffix.is_empty() {
        let huge = T::from_f64(1e200);
        wiener_line(
            out,
            suffix,
            bits,
            [&data, &[huge, f(0.0)], &ones, &ones],
            (2, 12),
        )?;
        wiener_u_line(
            out,
            suffix,
            bits,
            [&data, &[huge, f(0.0)], &ones, &ones, &sd],
            (2, 2, 12),
        )?;
        wiener_u_line(
            out,
            suffix,
            bits,
            [&data, &unit, &ones, &ones, &[huge, huge]],
            (2, 2, 12),
        )?;
    }
    Ok(())
}

fn waveform_rows(out: &mut impl Write) -> io::Result<()> {
    wave_cases::<f64>(out, "", bits64)?;
    wave_cases::<f32>(out, "_f32", bits32)
}

// One image case: image, standard deviations (empty for the plain filter), shape, kernel, kernel
// shape and the three buffer lengths (out, out_std_dev, scratch).
struct ImageCase {
    image: Vec<f64>,
    sd: Vec<f64>,
    shape: [usize; 2],
    kernel: Vec<f64>,
    kernel_shape: [usize; 2],
    lengths: [usize; 3],
}

fn image_case(
    image: &[f64],
    sd: &[f64],
    shape: [usize; 2],
    kernel: &[f64],
    kernel_shape: [usize; 2],
    lengths: [usize; 3],
) -> ImageCase {
    ImageCase {
        image: image.to_vec(),
        sd: sd.to_vec(),
        shape,
        kernel: kernel.to_vec(),
        kernel_shape,
        lengths,
    }
}

fn image_line<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
    plain: bool,
    case: &ImageCase,
) -> io::Result<()> {
    let image = convert::<T>(&case.image);
    let sd = convert::<T>(&case.sd);
    let kernel = convert::<T>(&case.kernel);
    let [n, m, k] = case.lengths;
    let mut o = vec![T::ZERO; n];
    let mut q = vec![T::ZERO; m];
    let mut s = vec![T::ZERO; k];
    let (name, text) = if plain {
        let r = jet_image_filter(
            &image,
            case.shape,
            &kernel,
            case.kernel_shape,
            &mut o,
            &mut s,
        );
        let text = match r {
            Ok(()) => list(&o, bits),
            Err(error) => format!("Error:{error}"),
        };
        ("jet_image_filter", text)
    } else {
        let r = jet_image_filter_u(
            &image,
            &sd,
            case.shape,
            &kernel,
            case.kernel_shape,
            &mut o,
            &mut q,
            &mut s,
        );
        let text = match r {
            Ok(()) => format!("{};{}", list(&o, bits), list(&q, bits)),
            Err(error) => format!("Error:{error}"),
        };
        ("jet_image_filter_u", text)
    };
    let sd_field = if plain {
        String::new()
    } else {
        format!("{}\t", list(&sd, bits))
    };
    writeln!(
        out,
        "{name}{suffix}\t{}\t{sd_field}{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{text}",
        list(&image, bits),
        case.shape[0],
        case.shape[1],
        list(&kernel, bits),
        case.kernel_shape[0],
        case.kernel_shape[1],
        n,
        if plain { 0 } else { m },
        k
    )
}

fn image_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let id = [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let im = [1.0, 2.0, 3.0, 4.0];
    let wide = [
        0.1, -0.7, 2.5, 3.25, 0.5, -1.5, 8.0, 0.3, 0.9, 1.1, -2.2, 0.6,
    ];
    let blur = [
        0.0625, 0.125, 0.0625, 0.125, 0.25, 0.125, 0.0625, 0.125, 0.0625,
    ];
    let plain = [
        image_case(&im, &[], [2, 2], &id, [3, 3], [4, 0, 2]),
        image_case(&[1.0, 2.0, 4.0], &[], [1, 3], &[1.0; 3], [1, 3], [3, 0, 3]),
        image_case(&wide, &[], [3, 4], &blur, [3, 3], [12, 0, 4]),
        image_case(&wide, &[], [3, 4], &[0.5, -0.25, 0.75], [1, 3], [12, 0, 6]),
        image_case(&im, &[], [0, 2], &id, [3, 3], [4, 0, 2]),
        image_case(&im, &[], [2, 2], &id, [2, 3], [4, 0, 2]),
        image_case(&im, &[], [2, 2], &id, [3, 3], [3, 0, 2]),
        image_case(&im, &[], [2, 2], &id, [3, 3], [4, 0, 1]),
        image_case(&[1.0, 2.0, 3.0], &[], [2, 2], &id, [3, 3], [4, 0, 2]),
        image_case(
            &[1.0, f64::INFINITY, 3.0, 4.0],
            &[],
            [2, 2],
            &id,
            [3, 3],
            [4, 0, 2],
        ),
        image_case(&[1.0e30; 4], &[], [1, 4], &[1.0e30; 3], [1, 3], [4, 0, 4]),
    ];
    for case in &plain {
        image_line(out, suffix, bits, true, case)?;
    }
    let with_sd = [
        image_case(&[1.0; 3], &[2.0], [1, 3], &[0.5; 3], [1, 3], [3, 3, 3]),
        image_case(&im, &[0.0; 4], [2, 2], &blur, [3, 3], [4, 4, 2]),
        image_case(&wide, &[0.25], [3, 4], &blur, [3, 3], [12, 12, 4]),
        image_case(
            &wide,
            &[0.5; 12],
            [3, 4],
            &[1.0, -2.0, 0.5],
            [1, 3],
            [12, 12, 4],
        ),
        image_case(&im, &[1.0; 2], [2, 2], &id, [3, 3], [4, 4, 2]),
        image_case(&im, &[-1.0], [2, 2], &id, [3, 3], [4, 4, 2]),
        image_case(&im, &[f64::INFINITY], [2, 2], &id, [3, 3], [4, 4, 2]),
        image_case(&im, &[1.0], [2, 2], &id, [3, 3], [4, 3, 2]),
        image_case(&im, &[1.0], [2, 2], &id, [3, 3], [4, 4, 1]),
        image_case(&im, &[1.0], [2, 0], &id, [3, 3], [4, 4, 2]),
        image_case(&im, &[1.0e30], [2, 2], &[1.0e30; 9], [3, 3], [4, 4, 2]),
    ];
    for case in &with_sd {
        image_line(out, suffix, bits, false, case)?;
    }
    Ok(())
}

fn image_rows(out: &mut impl Write) -> io::Result<()> {
    image_cases::<f64>(out, "", bits64)?;
    image_cases::<f32>(out, "_f32", bits32)
}

// The fixture inputs of `compound_poisson`: mean and single-deposit law. Each has 40 outputs.
const PILEUP_MEANS: [f64; 3] = [0.25, 2.0, 7.5];
const PILEUP_SINGLES: [&[f64]; 2] = [&[0.0, 0.5, 0.25, 0.25], &[0.125, 0.25, 0.5, 0.0, 0.125]];

fn pileup_text<T: Float>(bits: fn(T) -> String, r: Result<(), Error>, parts: &[&[T]]) -> String {
    match r {
        Ok(()) => parts
            .iter()
            .map(|p| list(p, bits))
            .collect::<Vec<_>>()
            .join(";"),
        Err(error) => format!("Error:{error}"),
    }
}

// One `compound_poisson` line: mean, single, the lengths of `out` and `scratch`, the result.
fn pileup_line<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
    mean: T,
    single: &[T],
    lengths: (usize, usize),
) -> io::Result<()> {
    let mut o = vec![T::ZERO; lengths.0];
    let mut s = vec![T::ZERO; lengths.1];
    let r = compound_poisson(mean, single, &mut o, &mut s);
    let text = pileup_text(bits, r, &[&o]);
    writeln!(
        out,
        "compound_poisson{suffix}\t{}\t{}\t{}\t{}\t{text}",
        bits(mean),
        list(single, bits),
        lengths.0,
        lengths.1
    )
}

// One `compound_poisson_panjer` line: mean, single, the length of `out`, the result.
fn panjer_line<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
    mean: T,
    single: &[T],
    length: usize,
) -> io::Result<()> {
    let mut o = vec![T::ZERO; length];
    let r = compound_poisson_panjer(mean, single, &mut o);
    let text = pileup_text(bits, r, &[&o]);
    writeln!(
        out,
        "compound_poisson_panjer{suffix}\t{}\t{}\t{}\t{text}",
        bits(mean),
        list(single, bits),
        length
    )
}

// One `compound_poisson_u` line: mean, single, std_mean, std_single, three lengths, the result.
fn pileup_u_line<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
    inputs: (T, &[T], T, &[T]),
    lengths: (usize, usize, usize),
) -> io::Result<()> {
    let (mean, single, std_mean, std_single) = inputs;
    let mut o = vec![T::ZERO; lengths.0];
    let mut q = vec![T::ZERO; lengths.1];
    let mut s = vec![T::ZERO; lengths.2];
    let r = compound_poisson_u(mean, single, std_mean, std_single, &mut o, &mut q, &mut s);
    let text = pileup_text(bits, r, &[&o, &q]);
    writeln!(
        out,
        "compound_poisson_u{suffix}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{text}",
        bits(mean),
        list(single, bits),
        bits(std_mean),
        list(std_single, bits),
        lengths.0,
        lengths.1,
        lengths.2
    )
}

fn pileup_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = |v: f64| T::from_f64(v);
    let nan = f(f64::NAN);
    let inf = f(f64::INFINITY);
    let singles = PILEUP_SINGLES.map(convert::<T>);
    // The fixture lines of tests/fixtures/values.tsv: 40 outputs.
    for mean in PILEUP_MEANS {
        for single in &singles {
            pileup_line(out, suffix, bits, f(mean), single, (40, 512))?;
            panjer_line(out, suffix, bits, f(mean), single, 40)?;
        }
    }
    // The example of the documentation and the error cases, in the order of the checks.
    let unit = convert::<T>(&[0.0, 1.0]);
    let half = convert::<T>(&[0.5, 0.5]);
    pileup_line(out, suffix, bits, f(1.0), &unit, (3, 32))?;
    pileup_line(out, suffix, bits, f(1.0), &unit, (3, 40))?;
    pileup_line(out, suffix, bits, f(-1.0), &half, (3, 32))?;
    pileup_line(out, suffix, bits, nan, &half, (3, 32))?;
    pileup_line(out, suffix, bits, inf, &half, (3, 32))?;
    pileup_line(out, suffix, bits, f(1.0), &[], (3, 32))?;
    pileup_line(out, suffix, bits, f(1.0), &[f(0.5), nan], (3, 32))?;
    pileup_line(out, suffix, bits, f(1.0), &[f(0.5), f(-0.5)], (3, 32))?;
    pileup_line(out, suffix, bits, f(1.0), &unit, (0, 32))?;
    pileup_line(out, suffix, bits, f(1.0), &unit, (3, 31))?;
    pileup_line(out, suffix, bits, f(1.0e30), &half, (3, 32))?;
    panjer_line(out, suffix, bits, f(1.0), &unit, 3)?;
    panjer_line(out, suffix, bits, f(1.0), &unit, 1)?;
    panjer_line(out, suffix, bits, f(-1.0), &half, 3)?;
    panjer_line(out, suffix, bits, nan, &half, 3)?;
    panjer_line(out, suffix, bits, f(1.0), &[], 3)?;
    panjer_line(out, suffix, bits, f(1.0), &[f(0.5), inf], 3)?;
    panjer_line(out, suffix, bits, f(1.0), &unit, 0)?;
    panjer_line(out, suffix, bits, f(1.0e4), &unit, 3)?;
    panjer_line(out, suffix, bits, f(1.0e30), &half, 3)?;
    pileup_u_cases::<T>(out, suffix, bits)
}

fn pileup_u_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = |v: f64| T::from_f64(v);
    let singles = PILEUP_SINGLES.map(convert::<T>);
    let unit = convert::<T>(&[0.0, 1.0]);
    // The uncertainty form: the example, the fixture laws and each error case.
    let zero = [f(0.0)];
    let one_sd = [f(0.01)];
    let sds = convert::<T>(&[0.01, 0.02, 0.03, 0.04]);
    pileup_u_line(
        out,
        suffix,
        bits,
        (f(1.0), &unit, f(0.0), &zero),
        (3, 3, 32),
    )?;
    pileup_u_line(
        out,
        suffix,
        bits,
        (f(1.0), &unit, f(0.1), &one_sd),
        (3, 3, 32),
    )?;
    pileup_u_line(
        out,
        suffix,
        bits,
        (f(1.0), &unit, f(0.1), &one_sd),
        (3, 5, 40),
    )?;
    for mean in PILEUP_MEANS {
        let single = &singles[0];
        pileup_u_line(
            out,
            suffix,
            bits,
            (f(mean), single, f(0.05), &one_sd),
            (40, 40, 512),
        )?;
        pileup_u_line(
            out,
            suffix,
            bits,
            (f(mean), single, f(0.05), &sds),
            (40, 40, 512),
        )?;
    }
    let long = &singles[1];
    pileup_u_line(
        out,
        suffix,
        bits,
        (f(2.0), long, f(0.05), &[f(0.01); 5]),
        (40, 40, 512),
    )?;
    pileup_u_errors::<T>(out, suffix, bits)
}

fn pileup_u_errors<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = |v: f64| T::from_f64(v);
    let nan = f(f64::NAN);
    let inf = f(f64::INFINITY);
    let unit = convert::<T>(&[0.0, 1.0]);
    let half = convert::<T>(&[0.5, 0.5]);
    let zero = [f(0.0)];
    pileup_u_line(
        out,
        suffix,
        bits,
        (f(-1.0), &half, f(0.0), &zero),
        (3, 3, 32),
    )?;
    pileup_u_line(
        out,
        suffix,
        bits,
        (f(1.0), &unit, f(-0.1), &zero),
        (3, 3, 32),
    )?;
    pileup_u_line(out, suffix, bits, (f(1.0), &unit, nan, &zero), (3, 3, 32))?;
    pileup_u_line(
        out,
        suffix,
        bits,
        (f(1.0), &unit, f(0.0), &[f(0.0), inf]),
        (3, 3, 32),
    )?;
    pileup_u_line(
        out,
        suffix,
        bits,
        (f(1.0), &unit, f(0.0), &[f(0.0), f(0.0), f(0.0)]),
        (3, 3, 32),
    )?;
    pileup_u_line(
        out,
        suffix,
        bits,
        (f(1.0), &unit, f(0.0), &zero),
        (3, 2, 32),
    )?;
    pileup_u_line(
        out,
        suffix,
        bits,
        (f(1.0), &unit, f(0.0), &zero),
        (3, 3, 31),
    )?;
    Ok(())
}

fn pileup_rows(out: &mut impl Write) -> io::Result<()> {
    // The scratch length has one form: it holds no real number.
    for (n, single_len) in [(40, 4), (40, 5), (3, 2), (1, 1), (8, 3), (0, 3), (4, 0)] {
        let text = match compound_poisson_scratch_len(n, single_len) {
            Ok(len) => len.to_string(),
            Err(error) => format!("Error:{error}"),
        };
        writeln!(
            out,
            "compound_poisson_scratch_len\t{n}\t{single_len}\t{text}"
        )?;
    }
    pileup_cases::<f64>(out, "", bits64)?;
    pileup_cases::<f32>(out, "_f32", bits32)
}

// One `smear_scratch_len` line: n, step, resolution, the result.
fn smear_len_line<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
    n: usize,
    step: T,
    resolution: T,
) -> io::Result<()> {
    let text = match smear_scratch_len(n, step, resolution) {
        Ok(len) => len.to_string(),
        Err(error) => format!("Error:{error}"),
    };
    writeln!(
        out,
        "smear_scratch_len{suffix}\t{n}\t{}\t{}\t{text}",
        bits(step),
        bits(resolution)
    )
}

// One `smear` line: density, step, resolution, the lengths of `out` and `scratch`, the result.
fn smear_line<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
    density: &[T],
    (step, resolution): (T, T),
    lengths: (usize, usize),
) -> io::Result<()> {
    let mut o = vec![T::ZERO; lengths.0];
    let mut s = vec![T::ZERO; lengths.1];
    let r = smear(density, step, resolution, &mut o, &mut s);
    let text = pileup_text(bits, r, &[&o]);
    writeln!(
        out,
        "smear{suffix}\t{}\t{}\t{}\t{}\t{}\t{text}",
        list(density, bits),
        bits(step),
        bits(resolution),
        lengths.0,
        lengths.1
    )
}

fn smear_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = T::from_f64;
    let nan = f(f64::NAN);
    let inf = f(f64::INFINITY);
    for (n, step, res) in [
        (100, 0.25, 1.0),
        (16, 0.1, 0.07),
        (1, 1.0, 0.0),
        (64, 0.031, 0.2),
        (8, 0.0, 1.0),
        (8, -1.0, 1.0),
        (8, 1.0, -0.5),
    ] {
        smear_len_line(out, suffix, bits, n, f(step), f(res))?;
    }
    smear_len_line(out, suffix, bits, 8, nan, f(1.0))?;
    smear_len_line(out, suffix, bits, 8, f(1.0), inf)?;
    smear_len_line(out, suffix, bits, 8, f(1.0e-30), f(1.0e30))?;
    let impulse: Vec<T> = (0..64)
        .map(|i| f(if i == 32 { 1.0 } else { 0.0 }))
        .collect();
    let ramp: Vec<T> = (0..12).map(|i| f(0.5 + 0.25 * f64::from(i))).collect();
    let tri = [f(0.5), f(1.0), f(0.5)];
    smear_line(out, suffix, bits, &impulse, (f(1.0), f(2.0)), (64, 1024))?;
    smear_line(out, suffix, bits, &ramp, (f(0.25), f(1.0)), (12, 1024))?;
    smear_line(out, suffix, bits, &tri, (f(1.0), f(1.0)), (3, 1024))?;
    smear_line(out, suffix, bits, &tri, (f(1.0), f(0.0)), (3, 1024))?;
    smear_line(out, suffix, bits, &[], (f(1.0), f(1.0)), (3, 1024))?;
    smear_line(
        out,
        suffix,
        bits,
        &[f(1.0), nan],
        (f(1.0), f(1.0)),
        (3, 1024),
    )?;
    smear_line(out, suffix, bits, &tri, (f(0.0), f(1.0)), (3, 1024))?;
    smear_line(out, suffix, bits, &tri, (f(1.0), f(-1.0)), (3, 1024))?;
    smear_line(out, suffix, bits, &tri, (f(1.0), f(1.0)), (2, 1024))?;
    smear_line(out, suffix, bits, &tri, (f(1.0), f(1.0)), (3, 31))?;
    // Two samples near the largest value: the transform overflows.
    let big = f(if suffix.is_empty() { 1.0e308 } else { 3.0e38 });
    smear_line(out, suffix, bits, &[big, big], (f(1.0), f(0.0)), (2, 1024))
}

// One `smear_kernel` line: density, kernel, the lengths of `out` and `scratch`, the result.
fn smear_kernel_line<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
    (density, kernel): (&[T], &[T]),
    lengths: (usize, usize),
) -> io::Result<()> {
    let mut o = vec![T::ZERO; lengths.0];
    let mut s = vec![T::ZERO; lengths.1];
    let r = smear_kernel(density, kernel, &mut o, &mut s);
    let text = pileup_text(bits, r, &[&o]);
    writeln!(
        out,
        "smear_kernel{suffix}\t{}\t{}\t{}\t{}\t{text}",
        list(density, bits),
        list(kernel, bits),
        lengths.0,
        lengths.1
    )
}

// One `smear_u` line: density, std_dev, step, resolution, the lengths of `out`, `out_std_dev`
// and `scratch`, the result (`out` then `out_std_dev`).
fn smear_u_line<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
    (density, std): (&[T], &[T]),
    (step, resolution): (T, T),
    lengths: (usize, usize, usize),
) -> io::Result<()> {
    let mut o = vec![T::ZERO; lengths.0];
    let mut d = vec![T::ZERO; lengths.1];
    let mut s = vec![T::ZERO; lengths.2];
    let r = smear_u(density, std, step, resolution, &mut o, &mut d, &mut s);
    let text = pileup_text(bits, r, &[&o, &d]);
    writeln!(
        out,
        "smear_u{suffix}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{text}",
        list(density, bits),
        list(std, bits),
        bits(step),
        bits(resolution),
        lengths.0,
        lengths.1,
        lengths.2
    )
}

// One `smear_kernel_u` line: density, std_dev, kernel, the lengths of `out`, `out_std_dev` and
// `scratch`, the result (`out` then `out_std_dev`).
fn smear_kernel_u_line<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
    (density, std, kernel): (&[T], &[T], &[T]),
    lengths: (usize, usize, usize),
) -> io::Result<()> {
    let mut o = vec![T::ZERO; lengths.0];
    let mut d = vec![T::ZERO; lengths.1];
    let mut s = vec![T::ZERO; lengths.2];
    let r = smear_kernel_u(density, std, kernel, &mut o, &mut d, &mut s);
    let text = pileup_text(bits, r, &[&o, &d]);
    writeln!(
        out,
        "smear_kernel_u{suffix}\t{}\t{}\t{}\t{}\t{}\t{}\t{text}",
        list(density, bits),
        list(std, bits),
        list(kernel, bits),
        lengths.0,
        lengths.1,
        lengths.2
    )
}

// The table kernel and uncertainty functions of `smear`.
fn smear_more_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = T::from_f64;
    let nan = f(f64::NAN);
    let impulse = [f(0.0), f(1.0), f(0.0)];
    let ramp: Vec<T> = (0..12).map(|i| f(0.5 + 0.25 * f64::from(i))).collect();
    let tri = [f(0.25), f(0.5), f(0.25)];
    let five = [f(0.1), f(0.2), f(0.4), f(0.2), f(0.1)];
    let one = [f(1.0)];
    let big = f(if suffix.is_empty() { 1.0e308 } else { 3.0e38 });
    smear_kernel_line(out, suffix, bits, (&impulse, &tri), (3, 1024))?;
    smear_kernel_line(out, suffix, bits, (&ramp, &five), (12, 1024))?;
    smear_kernel_line(out, suffix, bits, (&ramp, &one), (12, 1024))?;
    smear_kernel_line(out, suffix, bits, (&[], &tri), (3, 1024))?;
    smear_kernel_line(out, suffix, bits, (&[f(1.0), nan], &tri), (3, 1024))?;
    smear_kernel_line(out, suffix, bits, (&impulse, &[]), (3, 1024))?;
    smear_kernel_line(
        out,
        suffix,
        bits,
        (&impulse, &[f(0.5), nan, f(0.5)]),
        (3, 1024),
    )?;
    smear_kernel_line(out, suffix, bits, (&impulse, &[f(0.5), f(0.5)]), (3, 1024))?;
    smear_kernel_line(out, suffix, bits, (&impulse, &tri), (2, 1024))?;
    smear_kernel_line(out, suffix, bits, (&impulse, &tri), (3, 31))?;
    smear_kernel_line(out, suffix, bits, (&[big, big], &[big]), (2, 1024))?;
    smear_more_u_cases(out, suffix, bits)?;
    smear_more_ku_cases(out, suffix, bits)
}

fn smear_more_u_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = T::from_f64;
    let impulse = [f(0.0), f(1.0), f(0.0)];
    let ramp: Vec<T> = (0..12).map(|i| f(0.5 + 0.25 * f64::from(i))).collect();
    let half = [f(0.5)];
    let sds: Vec<T> = (0..12).map(|i| f(0.1 + 0.05 * f64::from(i))).collect();
    smear_u_line(
        out,
        suffix,
        bits,
        (&ramp, &half),
        (f(0.25), f(1.0)),
        (12, 12, 1024),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&ramp, &sds),
        (f(1.0), f(2.0)),
        (12, 12, 1024),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&impulse, &[f(0.0)]),
        (f(1.0), f(1.0)),
        (3, 3, 1024),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&impulse, &half),
        (f(1.0), f(0.0)),
        (3, 3, 1024),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&[], &half),
        (f(1.0), f(1.0)),
        (3, 3, 1024),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&impulse, &half),
        (f(0.0), f(1.0)),
        (3, 3, 1024),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&impulse, &half),
        (f(1.0), f(-1.0)),
        (3, 3, 1024),
    )?;
    smear_more_u2_cases(out, suffix, bits)
}

fn smear_more_u2_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = T::from_f64;
    let nan = f(f64::NAN);
    let impulse = [f(0.0), f(1.0), f(0.0)];
    let big = f(if suffix.is_empty() { 1.0e308 } else { 3.0e38 });
    let half = [f(0.5)];
    smear_u_line(
        out,
        suffix,
        bits,
        (&impulse, &[f(0.5), f(0.5)]),
        (f(1.0), f(1.0)),
        (3, 3, 1024),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&impulse, &[f(0.5), f(-0.5), f(0.5)]),
        (f(1.0), f(1.0)),
        (3, 3, 1024),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&impulse, &[f(0.5), nan, f(0.5)]),
        (f(1.0), f(1.0)),
        (3, 3, 1024),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&impulse, &half),
        (f(1.0), f(1.0)),
        (2, 3, 1024),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&impulse, &half),
        (f(1.0), f(1.0)),
        (3, 2, 1024),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&impulse, &half),
        (f(1.0), f(1.0)),
        (3, 3, 31),
    )?;
    smear_u_line(
        out,
        suffix,
        bits,
        (&[big, big], &half),
        (f(1.0), f(0.0)),
        (2, 2, 1024),
    )?;
    Ok(())
}

fn smear_more_ku_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = T::from_f64;
    let impulse = [f(0.0), f(1.0), f(0.0)];
    let ramp: Vec<T> = (0..12).map(|i| f(0.5 + 0.25 * f64::from(i))).collect();
    let tri = [f(0.25), f(0.5), f(0.25)];
    let five = [f(0.1), f(0.2), f(0.4), f(0.2), f(0.1)];
    let one = [f(1.0)];
    let big = f(if suffix.is_empty() { 1.0e308 } else { 3.0e38 });
    let half = [f(0.5)];
    let sds: Vec<T> = (0..12).map(|i| f(0.1 + 0.05 * f64::from(i))).collect();
    smear_kernel_u_line(
        out,
        suffix,
        bits,
        (&[f(1.0); 4], &one, &[f(0.5); 3]),
        (4, 4, 1024),
    )?;
    smear_kernel_u_line(out, suffix, bits, (&ramp, &sds, &five), (12, 12, 1024))?;
    smear_kernel_u_line(out, suffix, bits, (&impulse, &half, &tri), (3, 3, 1024))?;
    smear_kernel_u_line(out, suffix, bits, (&impulse, &[f(0.0)], &tri), (3, 3, 1024))?;
    smear_kernel_u_line(out, suffix, bits, (&[], &half, &tri), (3, 3, 1024))?;
    smear_kernel_u_line(out, suffix, bits, (&impulse, &half, &[]), (3, 3, 1024))?;
    smear_kernel_u_line(
        out,
        suffix,
        bits,
        (&impulse, &half, &[f(0.5), f(0.5)]),
        (3, 3, 1024),
    )?;
    smear_kernel_u_line(
        out,
        suffix,
        bits,
        (&impulse, &[f(0.5), f(0.5)], &tri),
        (3, 3, 1024),
    )?;
    smear_kernel_u_line(
        out,
        suffix,
        bits,
        (&impulse, &[f(-0.5)], &tri),
        (3, 3, 1024),
    )?;
    smear_kernel_u_line(out, suffix, bits, (&impulse, &half, &tri), (2, 3, 1024))?;
    smear_kernel_u_line(out, suffix, bits, (&impulse, &half, &tri), (3, 2, 1024))?;
    smear_kernel_u_line(out, suffix, bits, (&impulse, &half, &tri), (3, 3, 31))?;
    smear_kernel_u_line(
        out,
        suffix,
        bits,
        (&[big, big], &half, &[big]),
        (2, 2, 1024),
    )
}

fn smear_rows(out: &mut impl Write) -> io::Result<()> {
    // The kernel scratch length has one form: it holds no real number.
    for (n, kernel_len) in [(100, 5), (1, 1), (16, 3), (40, 0), (1 << 30, 1)] {
        let text = match smear_kernel_scratch_len(n, kernel_len) {
            Ok(len) => len.to_string(),
            Err(error) => format!("Error:{error}"),
        };
        writeln!(out, "smear_kernel_scratch_len\t{n}\t{kernel_len}\t{text}")?;
    }
    smear_cases::<f64>(out, "", bits64)?;
    smear_cases::<f32>(out, "_f32", bits32)?;
    smear_more_cases::<f64>(out, "", bits64)?;
    smear_more_cases::<f32>(out, "_f32", bits32)
}

// Event-shape lines. The inputs are written here; the results come from the crate.
const SHAPE_EVENTS: [&[f64]; 6] = [
    &[
        -18.9375, 13.5, 13.5, -4.0, 21.3125, -12.375, 20.75, 25.5625, -16.5625,
    ],
    &[0.0, 0.0, 45.0, 0.0, 0.0, -45.0],
    &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
    &[
        24.625, 27.5, -9.8125, -39.625, -38.25, 7.4375, 34.875, 14.75, -31.1875, -21.5, -10.3125,
        -10.25,
    ],
    &[1.0e300, 2.0e300, -3.0e300, 4.0e300, 0.0, 1.0e300],
    &[1.0e-300, 2.0e-300, -3.0e-300, 4.0e-300, 0.0, 1.0e-300],
];

fn triples<T: Float>(flat: &[T]) -> Vec<[T; 3]> {
    flat.chunks_exact(3)
        .filter_map(|c| <[T; 3]>::try_from(c).ok())
        .collect()
}

fn tensor_text<T: Float>(
    t: &ricemath_hep_spectral::LinearTensor<T>,
    bits: fn(T) -> String,
) -> String {
    let parts = [
        t.c,
        t.d,
        t.eigenvalues[0],
        t.eigenvalues[1],
        t.eigenvalues[2],
    ];
    list(&parts, bits)
}

fn shape_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = |v: f64| T::from_f64(v);
    let name = format!("linear_tensor{suffix}");
    let name_u = format!("linear_tensor_u{suffix}");
    let mut inputs: Vec<Vec<T>> = SHAPE_EVENTS.iter().map(|e| convert::<T>(e)).collect();
    // Error cases in the order of the checks.
    inputs.push(Vec::new());
    inputs.push(vec![f(1.0), f(f64::NAN), f(0.0)]);
    inputs.push(vec![f(1.0), f(f64::INFINITY), f(0.0)]);
    inputs.push(vec![f(0.0); 6]);
    for flat in &inputs {
        let p = triples(flat);
        let text = match linear_tensor(&p) {
            Ok(t) => tensor_text(&t, bits),
            Err(error) => format!("Error:{error}"),
        };
        writeln!(out, "{name}\t{}\t{text}", list(flat, bits))?;
        let std_dev = vec![f(0.25); flat.len()];
        let sd = triples(&std_dev);
        let text = match linear_tensor_u(&p, &sd) {
            Ok((t, s)) => format!("{},{}", tensor_text(&t, bits), list(&s, bits)),
            Err(error) => format!("Error:{error}"),
        };
        writeln!(
            out,
            "{name_u}\t{}\t{}\t{text}",
            list(flat, bits),
            list(&std_dev, bits)
        )?;
    }
    // The uncertainty cases: zero deviations, a wrong length, a negative and a NaN value.
    let event = convert::<T>(SHAPE_EVENTS[0]);
    let p = triples(&event);
    let bad_devs: [Vec<T>; 4] = [
        vec![f(0.0); 9],
        vec![f(0.5); 6],
        vec![
            f(0.5),
            f(-0.5),
            f(0.5),
            f(0.5),
            f(0.5),
            f(0.5),
            f(0.5),
            f(0.5),
            f(0.5),
        ],
        vec![
            f(0.5),
            f(f64::NAN),
            f(0.5),
            f(0.5),
            f(0.5),
            f(0.5),
            f(0.5),
            f(0.5),
            f(0.5),
        ],
    ];
    for devs in &bad_devs {
        let sd = triples(devs);
        let text = match linear_tensor_u(&p, &sd) {
            Ok((t, s)) => format!("{},{}", tensor_text(&t, bits), list(&s, bits)),
            Err(error) => format!("Error:{error}"),
        };
        writeln!(
            out,
            "{name_u}\t{}\t{}\t{text}",
            list(&event, bits),
            list(devs, bits)
        )?;
    }
    isotropy_cases(out, suffix, bits)
}

fn isotropy_cases<T: Float>(
    out: &mut impl Write,
    suffix: &str,
    bits: fn(T) -> String,
) -> io::Result<()> {
    let f = |v: f64| T::from_f64(v);
    let name = format!("event_isotropy{suffix}");
    let cases: [(&[f64], usize, usize); 13] = [
        (&[-8.0, -15.0, 2.0], 3, 6),
        (&[3.0, 4.0, 5.0, 20.0, 21.0, -2.0], 4, 4),
        (&[3.0, 4.0, 2.0, -4.0, 3.0, 6.0, -7.0, 24.0, -2.0], 5, 9),
        (&[10.0, 0.0, 0.0, -10.0, 0.0, 0.0], 4, 4),
        (&[10.0, 0.0, 0.0, -10.0, 0.0, 0.0], 4, 9),
        (&[1.0, 0.0, 0.0], 1000, 2),
        (&[1.0e300, 2.0e300, 0.0, -3.0e300, 1.0e300, 0.0], 7, 4),
        (&[1.0e-300, 2.0e-300, 0.0, -3.0e-300, 1.0e-300, 0.0], 7, 4),
        (&[], 3, 0),
        (&[1.0, 0.0, 0.0], 0, 2),
        (&[1.0, 0.0, 0.0], 65537, 2),
        (&[1.0, 0.0, 0.0, 2.0, 0.0, 0.0], 3, 3),
        (&[0.0, 0.0, 5.0, 0.0, 0.0, -5.0], 3, 4),
    ];
    for (flat, ring, work_len) in cases {
        isotropy_line(out, &name, bits, &convert::<T>(flat), ring, work_len)?;
    }
    isotropy_line(out, &name, bits, &[f(1.0), f(f64::NAN), f(0.0)], 3, 2)?;
    isotropy_line(out, &name, bits, &[f(f64::MAX), f(f64::MAX), f(0.0)], 3, 2)
}

fn isotropy_line<T: Float>(
    out: &mut impl Write,
    name: &str,
    bits: fn(T) -> String,
    flat: &[T],
    ring: usize,
    work_len: usize,
) -> io::Result<()> {
    let mut work = vec![T::ZERO; work_len];
    let text = match event_isotropy(&triples(flat), ring, RingMetric::default(), &mut work) {
        Ok(d) => bits(d),
        Err(error) => format!("Error:{error}"),
    };
    writeln!(
        out,
        "{name}\t{}\t{ring}\t{work_len}\t{text}",
        list(flat, bits)
    )
}

fn event_shapes_rows(out: &mut impl Write) -> io::Result<()> {
    for particles in [
        0_usize,
        1,
        5,
        1 << 20,
        usize::MAX / 2,
        usize::MAX / 2 + 1,
        usize::MAX,
    ] {
        writeln!(
            out,
            "event_isotropy_work_len\t{particles}\t{}",
            event_isotropy_work_len(particles)
        )?;
    }
    shape_cases::<f64>(out, "", bits64)?;
    shape_cases::<f32>(out, "_f32", bits32)
}
