//! Deterministic locked-libm reference rows for native Blood replay.

use ricemath_hep_spectral::Error;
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
        0x000fffffffffffff,
        0x0010000000000000,
        0x7fefffffffffffff,
        0x7ff0000000000000,
        0x7ff8000000000123,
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
                    let bits = if value <= u64::from(u32::MAX) {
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
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        inputs.push(state);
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
    let mut singles = vec![
        0u32, 1, 0x007fffff, 0x00800000, 0x7f7fffff, 0x7f800000, 0x7fc00123,
    ];
    // Every single-precision threshold, including the adjacent representable values.
    for high in [
        0x31000000u32,
        0x31800000,
        0x33000000,
        0x39000000,
        0x39800000,
        0x3ee00000,
        0x3f300000,
        0x3f490fda,
        0x3f490fdb,
        0x3f800000,
        0x3f980000,
        0x401c0000,
        0x407b53d1,
        0x40afeddf,
        0x40e231d5,
        0x41100000,
        0x42aeac50,
        0x42b17218,
        0x42cff1b4,
        0x4c800000,
        0x4dc90fdb,
        0x50800000,
    ] {
        singles.extend([high - 1, high, high + 1]);
    }
    let mut state = 1u32;
    for _ in 0..2048 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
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
