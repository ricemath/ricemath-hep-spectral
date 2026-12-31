//! On average 2 collisions overlap in one bunch crossing. Each one leaves 1 `GeV`.
use std::io::Write;

use ricemath_hep_spectral::{compound_poisson, compound_poisson_scratch_len};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out_io = std::io::stdout().lock();
    let mut out = [0.0_f64; 4];
    let mut scratch = vec![0.0; compound_poisson_scratch_len(4, 2)?];
    // The deposit sizes: no chance of 0 GeV, certain 1 GeV.
    compound_poisson(2.0, &[0.0, 1.0], &mut out, &mut scratch)?;
    for (gev, p) in out.iter().enumerate() {
        writeln!(out_io, "{gev} GeV: {p:.4}")?;
    }
    Ok(())
}
