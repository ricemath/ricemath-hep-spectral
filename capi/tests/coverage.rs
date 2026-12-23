//! Check the C export list against the public Rust functions.
#[test]
fn every_public_function_has_both_exports() {
    let exports = include_str!("../include/ricemath_hep_spectral.h");
    for source in [
        include_str!("../../src/energy_loss.rs"),
        include_str!("../../src/fox_wolfram.rs"),
        include_str!("../../src/image.rs"),
        include_str!("../../src/inversion.rs"),
        include_str!("../../src/pileup.rs"),
        include_str!("../../src/pulse.rs"),
        include_str!("../../src/smear.rs"),
        include_str!("../../src/transverse.rs"),
        include_str!("../../src/tune.rs"),
        include_str!("../../src/waveform.rs"),
    ] {
        for line in source
            .lines()
            .filter_map(|line| line.strip_prefix("pub fn "))
        {
            let name = line.split(['<', '(']).next().unwrap();
            for suffix in ["", "_f32"] {
                assert!(exports.contains(&format!("int32_t rm_hepspectral_{name}{suffix}(")));
            }
        }
    }
}
