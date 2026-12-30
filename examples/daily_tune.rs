//! A beam position monitor reads 64 turns. The beam oscillates 0.31 times per turn.
use std::io::Write;

use ricemath_hep_spectral::beam_tune;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out_io = std::io::stdout().lock();
    let turns: [f64; 64] = core::array::from_fn(|j| {
        let n = f64::from(u32::try_from(j).unwrap_or(0));
        (core::f64::consts::TAU * 0.31 * n).cos()
    });
    let mut work = [0.0_f64; 64];
    let tune = beam_tune(&turns, &mut work)?;
    writeln!(out_io, "tune: {tune:.3} oscillations per turn")?;
    Ok(())
}
