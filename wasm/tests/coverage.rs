//! Each public Rust function has an export, a JavaScript function and a type; the exports keep Rust bits.
use ricemath_hep_spectral as rs;
use ricemath_hep_spectral_wasm as w;

fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in name.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.push(c.to_ascii_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn every_public_function_has_an_export_a_function_and_a_type() {
    let exports = include_str!("../src/exports.rs");
    let js = include_str!("../js/index.js");
    let types = include_str!("../js/index.d.ts");
    let mut found = 0;
    for source in [
        include_str!("../../src/energy_loss.rs"),
        include_str!("../../src/event_shapes/mod.rs"),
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
        for line in source.lines().filter_map(|l| l.strip_prefix("pub fn ")) {
            let name = line.split(['<', '(']).next().unwrap();
            let js_name = camel(name);
            assert!(
                exports.contains(&format!("pub extern \"C\" fn {name}(")),
                "export {name}"
            );
            assert!(
                js.contains(&format!("export function {js_name}("))
                    || js.contains(&format!("export const {js_name} =")),
                "js {js_name}"
            );
            assert!(
                types.contains(&format!("export function {js_name}(")),
                "type {js_name}"
            );
            found += 1;
        }
    }
    assert!(found >= 25, "found {found}");
}

#[test]
fn smear_u_export_has_the_bits_of_the_rust_function() {
    let density: Vec<f64> = (0..64)
        .map(|i| (-f64::from(i - 32).powi(2) / 20.0).exp())
        .collect();
    let sd = [0.01_f64];
    let (mut out, mut out_sd) = (vec![0.0; 64], vec![0.0; 64]);
    let status = w::smear_u(
        density.as_ptr(),
        64,
        sd.as_ptr(),
        1,
        0.25,
        0.5,
        out.as_mut_ptr(),
        out_sd.as_mut_ptr(),
    );
    assert_eq!(status, 0);
    let (mut want, mut want_sd) = (vec![0.0; 64], vec![0.0; 64]);
    let mut scratch = vec![0.0; rs::smear_scratch_len(64, 0.25, 0.5).unwrap()];
    rs::smear_u(
        &density,
        &sd,
        0.25,
        0.5,
        &mut want,
        &mut want_sd,
        &mut scratch,
    )
    .unwrap();
    assert!(
        out.iter()
            .zip(&want)
            .chain(out_sd.iter().zip(&want_sd))
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    let bad = [-1.0_f64];
    assert_eq!(
        w::smear_u(
            density.as_ptr(),
            64,
            bad.as_ptr(),
            1,
            0.25,
            0.5,
            out.as_mut_ptr(),
            out_sd.as_mut_ptr()
        ),
        1
    );
    assert_eq!(w::error_kind(), 1);
    // SAFETY: The module gives the address and length of a static text.
    let name = unsafe { core::slice::from_raw_parts(w::error_name_ptr(), w::error_name_len()) };
    assert_eq!(name, b"std_dev");
}
