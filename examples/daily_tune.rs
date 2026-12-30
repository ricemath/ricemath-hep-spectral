//! A beam position monitor reads 64 turns. The beam oscillates 0.31 times per turn.
use ricemath_hep_spectral::beam_tune;

fn main() -> Result<(), ricemath_hep_spectral::Error> {
    let turns: [f64; 64] = core::array::from_fn(|j| {
        let n = f64::from(u32::try_from(j).unwrap_or(0));
        (core::f64::consts::TAU * 0.31 * n).cos()
    });
    let mut work = [0.0_f64; 64];
    let tune = beam_tune(&turns, &mut work)?;
    println!("tune: {tune:.3} oscillations per turn");
    Ok(())
}
