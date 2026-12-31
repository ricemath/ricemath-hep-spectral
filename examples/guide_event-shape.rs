//! The example of `docs/guide/event-shape.md`: two back-to-back particles of 45 `GeV`.

use ricemath_hep_spectral::fox_wolfram;
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut stdout = std::io::stdout().lock();
    // Momenta [px, py, pz] in GeV.
    let momenta = [[0.0_f64, 0.0, 45.0], [0.0, 0.0, -45.0]];
    let mut moments = [0.0_f64; 4];
    fox_wolfram(&momenta, &mut moments)?;
    for (l, h) in moments.iter().enumerate() {
        writeln!(stdout, "H{l}: {h:.4}")?;
    }
    Ok(())
}
