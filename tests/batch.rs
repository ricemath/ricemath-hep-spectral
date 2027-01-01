//! Batch calls give the bits of the plain function for each element.

use ricemath_hep_spectral::{
    Error, Langaus, langaus_cdf, langaus_cdf_batch, langaus_pdf, langaus_pdf_batch,
};

const LENGTHS: [usize; 6] = [0, 1, 63, 64, 65, 200];

#[cfg(test)]
fn params() -> Langaus<f64> {
    Langaus {
        location: 0.5,
        width: 1.25,
        sigma: 0.5,
    }
}

#[cfg(test)]
fn table(n: usize) -> Vec<f64> {
    let mut index = 0.0_f64;
    (0..n)
        .map(|_| {
            let value = -3.0 + 0.173 * index;
            index += 1.0;
            value
        })
        .collect()
}

type Plain = fn(f64, Langaus<f64>) -> Result<f64, Error>;
type Batch = fn(&[f64], Langaus<f64>, &mut [f64]) -> Result<(), ricemath_hep_spectral::BatchError>;

#[cfg(test)]
fn pairs() -> [(Plain, Batch); 2] {
    [
        (langaus_pdf::<f64>, langaus_pdf_batch),
        (langaus_cdf::<f64>, langaus_cdf_batch),
    ]
}

#[test]
fn each_length_gives_the_bits_of_the_plain_function() {
    for (plain, batch) in pairs() {
        for n in LENGTHS {
            let x = table(n);
            let mut out = vec![0.0; n];
            assert_eq!(batch(&x, params(), &mut out), Ok(()));
            for (v, o) in x.iter().zip(&out) {
                assert_eq!(o.to_bits(), plain(*v, params()).unwrap().to_bits());
            }
        }
    }
}

#[test]
fn one_bad_element_gets_nan_and_the_first_index_is_returned() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (plain, batch) in pairs() {
            for n in LENGTHS.into_iter().filter(|&n| n != 0) {
                let mut x = table(n);
                let bad_index = n / 2;
                x[bad_index] = bad;
                let mut out = vec![0.0; n];
                let err = batch(&x, params(), &mut out).unwrap_err();
                assert_eq!(err.index, bad_index);
                assert_eq!(Err(err.error), plain(bad, params()));
                for (i, (v, o)) in x.iter().zip(&out).enumerate() {
                    if i == bad_index {
                        assert!(o.is_nan());
                    } else {
                        assert_eq!(o.to_bits(), plain(*v, params()).unwrap().to_bits());
                    }
                }
            }
        }
    }
}

#[test]
fn the_first_of_two_bad_elements_is_reported() {
    let mut x = table(10);
    x[7] = f64::NAN;
    x[3] = f64::INFINITY;
    for (plain, batch) in pairs() {
        let mut out = vec![0.0; 10];
        let error = batch(&x, params(), &mut out).unwrap_err();
        assert_eq!(error.index, 3);
        assert_eq!(Err(error.error), plain(x[3], params()));
        assert!(out[3].is_nan());
        assert!(out[7].is_nan());
    }
}

#[test]
fn an_invalid_parameter_makes_each_element_nan() {
    let p = Langaus {
        width: -1.0,
        ..params()
    };
    for (plain, batch) in pairs() {
        for n in LENGTHS {
            let x = table(n);
            let mut out = vec![0.0; n];
            if n == 0 {
                assert_eq!(batch(&x, p, &mut out), Ok(()));
            } else {
                let err = batch(&x, p, &mut out).unwrap_err();
                assert_eq!(err.index, 0);
                assert_eq!(Err(err.error), plain(x[0], p));
                assert!(out.iter().all(|v| v.is_nan()));
            }
        }
    }
}

#[test]
fn a_length_error_writes_nothing() {
    for (_, batch) in pairs() {
        for (n, m) in [(4, 3), (4, 5), (0, 1), (1, 0)] {
            let x = table(n);
            let mut out = vec![7.0; m];
            let err = batch(&x, params(), &mut out).unwrap_err();
            assert_eq!(
                err.error,
                Error::Length {
                    name: "out",
                    expected: n,
                    found: m
                }
            );
            assert!(out.iter().all(|v| v.to_bits() == 7.0_f64.to_bits()));
        }
    }
}

#[test]
fn the_generated_c_header_keeps_batch_and_number_forms() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gen_capi.py").is_file() {
        return;
    }
    let status = std::process::Command::new("python3")
        .args(["-I", "tools/gen_capi.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .unwrap();
    assert!(status.success());
    let header =
        std::fs::read_to_string(root.join("capi/include/ricemath_hep_spectral.h")).unwrap();
    for name in [
        "langaus_pdf_batch",
        "langaus_cdf_batch",
        "langaus_pdf_ratio",
        "langaus_cdf_i64",
    ] {
        assert!(header.contains(&format!("int32_t rm_hepspectral_{name}(")));
    }
}

#[test]
fn the_generated_python_types_keep_batches_without_number_dispatch() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gen_python_forms.py").is_file() {
        return;
    }
    let status = std::process::Command::new("python3")
        .args(["-I", "tools/gen_python_forms.py", "--check"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
    let stub =
        std::fs::read_to_string(root.join("python/pyrmathhepspectral/__init__.pyi")).unwrap();
    let forms = std::fs::read_to_string(root.join("python/pyrmathhepspectral/_forms.py")).unwrap();
    for name in ["langaus_pdf_batch", "langaus_cdf_batch"] {
        assert!(stub.contains(&format!(
            "def {name}(\n    x: Vector | memoryview | c.Array[c.c_double],"
        )));
        assert!(!forms.contains(&format!("namespace[\"{name}\"]")));
    }
}

#[test]
fn the_benchmark_page_explains_each_batch_simd_decision() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/benchmarks.md");
    if !path.is_file() {
        return;
    }
    let page = std::fs::read_to_string(path).unwrap();
    let decisions = page.split("### SIMD decision").nth(1).unwrap();
    for name in ["langaus_pdf_batch", "langaus_cdf_batch"] {
        let prefix = format!("| `{name}` |");
        let row = decisions
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap();
        let columns: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(columns[2], "No");
        assert!(!columns[3].is_empty(), "{name} needs a SIMD reason");
    }
    assert!(decisions.contains("`exp`, `log`, `sin` and `cos`"));
    assert!(page.contains("They are whole-array algorithms"));
    assert!(page.contains("measured no speed of a batch call"));
}
