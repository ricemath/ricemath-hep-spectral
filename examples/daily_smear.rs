//! A sharp line at 32 GeV is blurred by a detector with a resolution of 2 GeV.
use ricemath_hep_spectral::{smear, smear_scratch_len};

fn main() -> Result<(), ricemath_hep_spectral::Error> {
    // 64 bins of 1 GeV. All the weight is in bin 32 (a line at 32 GeV).
    let mut density = [0.0_f64; 64];
    density[32] = 1.0;
    let mut out = [0.0_f64; 64];
    let mut scratch = vec![0.0; smear_scratch_len(64, 1.0, 2.0)?];
    smear(&density, 1.0, 2.0, &mut out, &mut scratch)?;
    let total: f64 = out.iter().sum();
    println!("bin 32: {:.4}", out[32]);
    println!("bin 34: {:.4}", out[34]);
    println!("total: {:.4}", total);
    Ok(())
}
