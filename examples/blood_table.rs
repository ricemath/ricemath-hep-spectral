//! Deterministic locked-libm reference rows for native Blood replay.

use ricemath_hep_spectral::{Error, Float, apply_filter, beam_tune, optimal_filter};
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
