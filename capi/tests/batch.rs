//! Batch exports preserve scalar bits and write all rows when one row is invalid.
use ricemath_hep_spectral::{Error, Langaus, langaus_cdf, langaus_pdf};
use ricemath_hep_spectral_capi::{
    Input64, Langaus64, LangausBatch64, rm_hepspectral_langaus_cdf_batch,
    rm_hepspectral_langaus_pdf_batch,
};

type Plain = fn(f64, Langaus<f64>) -> Result<f64, Error>;
type Batch = unsafe extern "C" fn(LangausBatch64, *mut ricemath_hep_spectral_capi::Detail) -> i32;

#[test]
fn c_batches_match_scalar_bits_and_preserve_valid_rows_on_error() {
    let pairs: [(Plain, Batch); 2] = [
        (langaus_pdf::<f64>, rm_hepspectral_langaus_pdf_batch),
        (langaus_cdf::<f64>, rm_hepspectral_langaus_cdf_batch),
    ];
    let parameters = Langaus {
        location: 0.5,
        width: 1.25,
        sigma: 0.5,
    };
    for (plain, batch) in pairs {
        for n in [0, 1, 63, 64, 65, 200] {
            for bad in [
                None,
                Some(f64::NAN),
                Some(f64::INFINITY),
                Some(f64::NEG_INFINITY),
            ] {
                let mut value = -3.0;
                let mut x: Vec<f64> = (0..n)
                    .map(|_| {
                        let current = value;
                        value += 0.173;
                        current
                    })
                    .collect();
                if n != 0 {
                    if let Some(value) = bad {
                        x[n / 2] = value;
                    }
                }
                let mut out = vec![7.0; n];
                let args = LangausBatch64 {
                    x: Input64 {
                        data: x.as_ptr(),
                        len: n,
                    },
                    parameters: Langaus64 {
                        location: parameters.location,
                        width: parameters.width,
                        sigma: parameters.sigma,
                    },
                    result: out.as_mut_ptr(),
                };
                // SAFETY: The live input and writable output ranges are aligned and disjoint.
                let status = unsafe { batch(args, core::ptr::null_mut()) };
                assert_eq!(status, i32::from(n != 0 && bad.is_some()));
                for (&value, result) in x.iter().zip(&out) {
                    match plain(value, parameters) {
                        Ok(expected) => assert_eq!(result.to_bits(), expected.to_bits()),
                        Err(_) => assert!(result.is_nan()),
                    }
                }
            }
        }
    }
}
