//! The assigned number forms have complete lists and public exports.

use std::process::Command;

#[test]
fn assigned_number_forms_are_complete() {
    // The packaged crate has no repository tools; numerical tests below still run.
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/gen_number_forms.py")
        .is_file()
    {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("number forms check runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn public_ratio_forms_agree_with_plain_results() {
    use ricemath_hep_spectral::{
        Fraction, Langaus, apply_filter, apply_filter_ratio, langaus_cdf, langaus_cdf_ratio,
        langaus_pdf, langaus_pdf_ratio, smear_scratch_len, smear_scratch_len_ratio,
    };

    let parameters = Langaus {
        location: 0.0,
        width: 1.0,
        sigma: 0.5,
    };
    for (numerator, denominator) in [(-3, 2), (0, 1), (1, 3), (5, 2)] {
        let x = f64::from(numerator) / f64::from(denominator);
        let ratio = (i64::from(numerator), i64::from(denominator));
        assert_eq!(
            langaus_pdf_ratio(ratio, parameters).unwrap().to_bits(),
            langaus_pdf(x, parameters).unwrap().to_bits()
        );
        assert_eq!(
            langaus_cdf_ratio(ratio, parameters).unwrap().to_bits(),
            langaus_cdf(x, parameters).unwrap().to_bits()
        );
    }
    let samples = [Fraction::new(1, 3).unwrap(), Fraction::new(-2, 5).unwrap()];
    let got = apply_filter_ratio(&samples, &[2_i32, -1], &[1_u64, 3], &mut [0.0; 6]).unwrap();
    let want: (f64, f64) =
        apply_filter(&[1.0 / 3.0, -2.0 / 5.0], &[2.0, -1.0], &[1.0, 3.0]).unwrap();
    assert_eq!(
        (got.0.to_bits(), got.1.to_bits()),
        (want.0.to_bits(), want.1.to_bits())
    );
    assert_eq!(
        smear_scratch_len_ratio(8, 1_u32, 0_i64),
        smear_scratch_len(8, 1.0, 0.0)
    );
}

#[test]
fn ratio_forms_reject_invalid_exact_inputs_and_short_work() {
    use ricemath_hep_spectral::{
        Error, Langaus, apply_filter_ratio, langaus_cdf_ratio, langaus_pdf_ratio,
        smear_scratch_len_ratio,
    };

    let parameters = Langaus {
        location: 0.0,
        width: 1.0,
        sigma: 0.5,
    };
    assert!(langaus_pdf_ratio((1, 0), parameters).is_err());
    assert!(langaus_cdf_ratio(9_007_199_254_740_993_i64, parameters).is_err());
    assert!(smear_scratch_len_ratio(8, (1, 0), 0_i32).is_err());
    assert!(apply_filter_ratio(&[(1, 0)], &[1_i32], &[1_i32], &mut [0.0; 3]).is_err());
    assert!(matches!(
        apply_filter_ratio(&[1_i64], &[1_i64], &[1_i64], &mut [0.0; 2]),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}
