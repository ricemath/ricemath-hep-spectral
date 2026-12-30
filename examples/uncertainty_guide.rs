//! The example of `docs/guide/numbers-with-an-uncertainty.md`: a plain call and an uncertain call.

use ricemath_hep_spectral::{smear, smear_scratch_len, smear_u};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout().lock();
    // A flat curve of 8 samples, each 1.0 with a standard deviation of 0.5.
    let density = [1.0_f64; 8];
    let std_dev = [0.5_f64; 8];
    let mut scratch = vec![0.0; smear_scratch_len(8, 1.0, 1.0)?];

    let mut plain = [0.0_f64; 8];
    smear(&density, 1.0, 1.0, &mut plain, &mut scratch)?;
    writeln!(out, "plain     {:.4}", plain[4])?;

    let mut value = [0.0_f64; 8];
    let mut spread = [0.0_f64; 8];
    smear_u(
        &density,
        &std_dev,
        1.0,
        1.0,
        &mut value,
        &mut spread,
        &mut scratch,
    )?;
    writeln!(out, "uncertain {:.4} +- {:.4}", value[4], spread[4])?;

    // A std_dev of 0 is an exact number: the spread is 0.
    smear_u(
        &density,
        &[0.0],
        1.0,
        1.0,
        &mut value,
        &mut spread,
        &mut scratch,
    )?;
    writeln!(out, "exact     {:.4} +- {:.4}", value[4], spread[4])?;
    Ok(())
}
