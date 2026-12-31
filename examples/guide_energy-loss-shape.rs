//! The example of `docs/guide/energy-loss-shape.md`: the energy loss in a thin layer.

use ricemath_hep_spectral::{Langaus, langaus_cdf, langaus_mode, langaus_pdf};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut stdout = std::io::stdout().lock();
    // Location 10 MeV, width 1 MeV, detector blur 0.5 MeV.
    let shape = Langaus {
        location: 10.0_f64,
        width: 1.0,
        sigma: 0.5,
    };
    writeln!(
        stdout,
        "density at 10 MeV: {:.4}",
        langaus_pdf(10.0, shape)?
    )?;
    writeln!(
        stdout,
        "chance below 10 MeV: {:.4}",
        langaus_cdf(10.0, shape)?
    )?;
    writeln!(stdout, "peak: {:.4} MeV", langaus_mode(shape)?)?;
    Ok(())
}
