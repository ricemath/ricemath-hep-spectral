//! Check the C export list against the public Rust functions.
#[test]
fn every_public_function_has_both_exports() {
    let exports = include_str!("../include/ricemath_hep_spectral.h");
    let page = include_str!("../../docs/c-api.md");
    let section = page
        .split_once("## Forms with uncertainty that are not in this language yet\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    let deferred: Vec<_> = section
        .lines()
        .filter_map(|line| line.strip_prefix("| `"))
        .map(|line| {
            let (name, reason) = line.split_once("` | ").unwrap();
            assert!(!reason.trim_end_matches('|').trim().is_empty(), "{name}");
            let plain = name
                .strip_suffix("_u")
                .or_else(|| name.strip_suffix("_propagate"))
                .unwrap();
            public.push(name);
            if deferred.contains(&name) {
                continue;
            }
            for suffix in ["", "_f32"] {
                assert!(exports.contains(&format!("int32_t rm_hepspectral_{plain}{suffix}(")));
                assert!(!exports.contains(&format!("int32_t rm_hepspectral_{name}{suffix}(")));
            }
            name
        })
        .collect();
    let mut public = Vec::new();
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
            public.push(name);
            if deferred.contains(&name) {
                continue;
            }
            for suffix in ["", "_f32"] {
                assert!(exports.contains(&format!("int32_t rm_hepspectral_{name}{suffix}(")));
            }
        }
    }
    for name in deferred {
        assert!(public.contains(&name), "{name}");
    }
}
