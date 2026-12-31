//! The example of `docs/guide/blur-a-curve.md`: a line at 32 `GeV` that a detector blurs.

use ricemath_hep_spectral::{smear, smear_scratch_len};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut stdout = std::io::stdout().lock();
    // 64 bins of 1 GeV. All the weight is in bin 32.
    let mut density = [0.0_f64; 64];
    density[32] = 1.0;
    let mut blurred = [0.0_f64; 64];
    // The resolution is 2 GeV (one standard deviation).
    let mut scratch = vec![0.0; smear_scratch_len(64, 1.0, 2.0)?];
    smear(&density, 1.0, 2.0, &mut blurred, &mut scratch)?;
    writeln!(stdout, "bin 32: {:.4}", blurred[32])?;
    writeln!(stdout, "bin 34: {:.4}", blurred[34])?;
    writeln!(stdout, "total: {:.4}", blurred.iter().sum::<f64>())?;
    Ok(())
}
