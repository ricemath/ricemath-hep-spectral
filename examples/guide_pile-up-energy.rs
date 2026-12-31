//! The example of `docs/guide/pile-up-energy.md`: on average 2 collisions of 1 `GeV` overlap.

use ricemath_hep_spectral::{compound_poisson, compound_poisson_scratch_len};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut stdout = std::io::stdout().lock();
    let mut totals = [0.0_f64; 4];
    let mut scratch = vec![0.0; compound_poisson_scratch_len(4, 2)?];
    // One collision leaves 1 GeV for sure: no chance of 0 GeV.
    compound_poisson(2.0, &[0.0, 1.0], &mut totals, &mut scratch)?;
    for (gev, chance) in totals.iter().enumerate() {
        writeln!(stdout, "{gev} GeV: {chance:.4}")?;
    }
    Ok(())
}
