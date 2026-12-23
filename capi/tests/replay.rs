//! Replay fixture inputs through each C export and compare Rust result bits.
#[cfg(test)]
mod support;
use ricemath_hep_spectral as rust;
use ricemath_hep_spectral_capi::*;
use support::{cases, integrand, phi};
#[cfg(test)]
extern "C" fn phi64(t: f64, context: *mut core::ffi::c_void) -> Pair64 {
    phi(t, context).into()
}
#[cfg(test)]
extern "C" fn integrand64(t: f64, context: *mut core::ffi::c_void) -> f64 {
    integrand(t, context)
}
#[test]
fn langaus_pdf_fixture_bits() {
    for case in cases::<f64>("langaus") {
        let parameters = rust::Langaus {
            location: 0.0,
            width: 1.0,
            sigma: case.b,
        };
        let mut c_result = 0.0_f64;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::langaus_pdf(case.a, parameters);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_langaus_pdf(
                LangausPdf64 {
                    x: case.a,
                    parameters: Langaus64 {
                        location: parameters.location,
                        width: parameters.width,
                        sigma: parameters.sigma,
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.to_bits(), value.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn langaus_cdf_fixture_bits() {
    for case in cases::<f64>("langaus") {
        let parameters = rust::Langaus {
            location: 0.0,
            width: 1.0,
            sigma: case.b,
        };
        let mut c_result = 0.0_f64;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::langaus_cdf(case.a, parameters);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_langaus_cdf(
                LangausCdf64 {
                    x: case.a,
                    parameters: Langaus64 {
                        location: parameters.location,
                        width: parameters.width,
                        sigma: parameters.sigma,
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.to_bits(), value.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn langaus_pdf_u_fixture_bits() {
    for case in cases::<f64>("langaus") {
        for deviation in [0.0_f64, 0.125, -1.0, f64::NAN, f64::INFINITY] {
            let parameters = rust::Langaus {
                location: 0.0,
                width: 1.0,
                sigma: case.b,
            };
            let std_dev = rust::Langaus {
                location: deviation,
                width: deviation,
                sigma: deviation,
            };
            let mut c_result = Pair64 {
                first: 0.0,
                second: 0.0,
            };
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::langaus_pdf_u(case.a, parameters, std_dev);
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_langaus_pdf_u(
                    LangausPdfU64 {
                        x: case.a,
                        parameters: Langaus64 {
                            location: parameters.location,
                            width: parameters.width,
                            sigma: parameters.sigma,
                        },
                        std_dev: Langaus64 {
                            location: std_dev.location,
                            width: std_dev.width,
                            sigma: std_dev.sigma,
                        },
                        result: &raw mut c_result,
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(value) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(c_result.first.to_bits(), value.0.to_bits());
                    assert_eq!(c_result.second.to_bits(), value.1.to_bits());
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                }
            }
        }
    }
}
#[test]
fn langaus_cdf_u_fixture_bits() {
    for case in cases::<f64>("langaus") {
        for deviation in [0.0_f64, 0.125, -1.0, f64::NAN, f64::INFINITY] {
            let parameters = rust::Langaus {
                location: 0.0,
                width: 1.0,
                sigma: case.b,
            };
            let std_dev = rust::Langaus {
                location: deviation,
                width: deviation,
                sigma: deviation,
            };
            let mut c_result = Pair64 {
                first: 0.0,
                second: 0.0,
            };
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::langaus_cdf_u(case.a, parameters, std_dev);
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_langaus_cdf_u(
                    LangausCdfU64 {
                        x: case.a,
                        parameters: Langaus64 {
                            location: parameters.location,
                            width: parameters.width,
                            sigma: parameters.sigma,
                        },
                        std_dev: Langaus64 {
                            location: std_dev.location,
                            width: std_dev.width,
                            sigma: std_dev.sigma,
                        },
                        result: &raw mut c_result,
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(value) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(c_result.first.to_bits(), value.0.to_bits());
                    assert_eq!(c_result.second.to_bits(), value.1.to_bits());
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                }
            }
        }
    }
}
#[test]
fn langaus_mode_fixture_bits() {
    for case in cases::<f64>("langaus") {
        let parameters = rust::Langaus {
            location: 0.0,
            width: 1.0,
            sigma: case.b,
        };
        let mut c_result = 0.0_f64;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::langaus_mode(parameters);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_langaus_mode(
                LangausMode64 {
                    parameters: Langaus64 {
                        location: parameters.location,
                        width: parameters.width,
                        sigma: parameters.sigma,
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.to_bits(), value.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn fox_wolfram_fixture_bits() {
    for case in cases::<f64>("fox_wolfram") {
        let momenta = &case.momenta;
        let mut out = vec![0.0_f64; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::fox_wolfram(momenta, &mut out);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_fox_wolfram(
                FoxWolfram64 {
                    momenta: Triples64 {
                        data: momenta.as_ptr(),
                        len: momenta.len(),
                    },
                    out: Output64 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "fox_wolfram: out"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn jet_image_filter_fixture_bits() {
    for case in cases::<f64>("jet_image_filter") {
        let image = &case.data;
        let kernel = &case.second;
        let mut out = vec![0.0_f64; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut scratch = vec![0.0_f64; case.shape[1]];
        let mut c_scratch = scratch.clone();
        let mut s_scratch = scratch.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::jet_image_filter(
            image,
            case.shape,
            kernel,
            case.kernel_shape,
            &mut out,
            &mut scratch,
        );
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_jet_image_filter(
                JetImageFilter64 {
                    image: Input64 {
                        data: image.as_ptr(),
                        len: image.len(),
                    },
                    shape: case.shape,
                    kernel: Input64 {
                        data: kernel.as_ptr(),
                        len: kernel.len(),
                    },
                    kernel_shape: case.kernel_shape,
                    out: Output64 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                    scratch: Output64 {
                        data: c_scratch.as_mut_ptr(),
                        staging: s_scratch.as_mut_ptr(),
                        len: c_scratch.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "jet_image_filter: out"
                );
                assert_eq!(
                    c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "jet_image_filter: scratch"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
                assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn jet_image_filter_u_fixture_bits() {
    for case in cases::<f64>("jet_image_filter") {
        for deviation in [0.0_f64, 0.125, -1.0, f64::NAN, f64::INFINITY] {
            let deviations = [deviation];
            let image = &case.data;
            let std_dev = &deviations;
            let kernel = &case.second;
            let mut out = vec![0.0_f64; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f64; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut scratch = vec![0.0_f64; case.shape[1]];
            let mut c_scratch = scratch.clone();
            let mut s_scratch = scratch.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::jet_image_filter_u(
                image,
                std_dev,
                case.shape,
                kernel,
                case.kernel_shape,
                &mut out,
                &mut out_std_dev,
                &mut scratch,
            );
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_jet_image_filter_u(
                    JetImageFilterU64 {
                        image: Input64 {
                            data: image.as_ptr(),
                            len: image.len(),
                        },
                        std_dev: Input64 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        shape: case.shape,
                        kernel: Input64 {
                            data: kernel.as_ptr(),
                            len: kernel.len(),
                        },
                        kernel_shape: case.kernel_shape,
                        out: Output64 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output64 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                        scratch: Output64 {
                            data: c_scratch.as_mut_ptr(),
                            staging: s_scratch.as_mut_ptr(),
                            len: c_scratch.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "jet_image_filter_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "jet_image_filter_u: out_std_dev"
                    );
                    assert_eq!(
                        c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "jet_image_filter_u: scratch"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                    assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn fox_wolfram_u_fixture_bits() {
    for case in cases::<f64>("fox_wolfram") {
        for deviation in [0.0_f64, 0.125, -1.0, f64::NAN, f64::INFINITY] {
            let deviations = [[deviation; 3]];
            let momenta = &case.momenta;
            let std_dev = &deviations;
            let mut out = vec![0.0_f64; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f64; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::fox_wolfram_u(momenta, std_dev, &mut out, &mut out_std_dev);
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_fox_wolfram_u(
                    FoxWolframU64 {
                        momenta: Triples64 {
                            data: momenta.as_ptr(),
                            len: momenta.len(),
                        },
                        std_dev: Triples64 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        out: Output64 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output64 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "fox_wolfram_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "fox_wolfram_u: out_std_dev"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn density_at_fixture_bits() {
    for case in cases::<f64>("characteristic_inversion") {
        let limits = rust::InversionLimits {
            tolerance: 1e-5_f64,
            t_max: 1e8,
            max_panels: 200_000,
        };
        let mut c_result = Inverted64 {
            value: 0.0,
            error: 0.0,
        };
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::density_at(|t| phi(t, case.context), case.a, &limits);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_density_at(
                DensityAt64 {
                    phi: Some(phi64),
                    context: case.context,
                    x: case.a,
                    limits: Limits64 {
                        tolerance: limits.tolerance,
                        t_max: limits.t_max,
                        max_panels: limits.max_panels,
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.value.to_bits(), value.value.to_bits());
                assert_eq!(c_result.error.to_bits(), value.error.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn distribution_at_fixture_bits() {
    for case in cases::<f64>("characteristic_inversion") {
        let limits = rust::InversionLimits {
            tolerance: 1e-5_f64,
            t_max: 1e8,
            max_panels: 200_000,
        };
        let mut c_result = Inverted64 {
            value: 0.0,
            error: 0.0,
        };
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::distribution_at(|t| phi(t, case.context), case.a, &limits);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_distribution_at(
                DistributionAt64 {
                    phi: Some(phi64),
                    context: case.context,
                    x: case.a,
                    limits: Limits64 {
                        tolerance: limits.tolerance,
                        t_max: limits.t_max,
                        max_panels: limits.max_panels,
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.value.to_bits(), value.value.to_bits());
                assert_eq!(c_result.error.to_bits(), value.error.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn compound_poisson_scratch_len_fixture_bits() {
    for case in cases::<f64>("compound_poisson") {
        let mut c_result = 0;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::compound_poisson_scratch_len(case.n, case.data.len());
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_compound_poisson_scratch_len(
                CompoundPoissonScratchLen64 {
                    n: case.n,
                    single_len: case.data.len(),
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result, value);
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn compound_poisson_fixture_bits() {
    for case in cases::<f64>("compound_poisson") {
        let single = &case.data;
        let mut out = vec![0.0_f64; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut scratch =
            vec![0.0_f64; rust::compound_poisson_scratch_len(case.n, case.data.len()).unwrap()];
        let mut c_scratch = scratch.clone();
        let mut s_scratch = scratch.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::compound_poisson(case.a, single, &mut out, &mut scratch);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_compound_poisson(
                CompoundPoisson64 {
                    mean: case.a,
                    single: Input64 {
                        data: single.as_ptr(),
                        len: single.len(),
                    },
                    out: Output64 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                    scratch: Output64 {
                        data: c_scratch.as_mut_ptr(),
                        staging: s_scratch.as_mut_ptr(),
                        len: c_scratch.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "compound_poisson: out"
                );
                assert_eq!(
                    c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "compound_poisson: scratch"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
                assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn compound_poisson_panjer_fixture_bits() {
    for case in cases::<f64>("compound_poisson") {
        let single = &case.data;
        let mut out = vec![0.0_f64; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::compound_poisson_panjer(case.a, single, &mut out);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_compound_poisson_panjer(
                CompoundPoissonPanjer64 {
                    mean: case.a,
                    single: Input64 {
                        data: single.as_ptr(),
                        len: single.len(),
                    },
                    out: Output64 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "compound_poisson_panjer: out"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn compound_poisson_u_fixture_bits() {
    for case in cases::<f64>("compound_poisson") {
        for deviation in [0.0_f64, 0.125, -1.0, f64::NAN, f64::INFINITY] {
            let deviations = [deviation];
            let single = &case.data;
            let std_single = &deviations;
            let mut out = vec![0.0_f64; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f64; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut scratch =
                vec![0.0_f64; rust::compound_poisson_scratch_len(case.n, case.data.len()).unwrap()];
            let mut c_scratch = scratch.clone();
            let mut s_scratch = scratch.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::compound_poisson_u(
                case.a,
                single,
                deviation,
                std_single,
                &mut out,
                &mut out_std_dev,
                &mut scratch,
            );
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_compound_poisson_u(
                    CompoundPoissonU64 {
                        mean: case.a,
                        single: Input64 {
                            data: single.as_ptr(),
                            len: single.len(),
                        },
                        std_mean: deviation,
                        std_single: Input64 {
                            data: std_single.as_ptr(),
                            len: std_single.len(),
                        },
                        out: Output64 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output64 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                        scratch: Output64 {
                            data: c_scratch.as_mut_ptr(),
                            staging: s_scratch.as_mut_ptr(),
                            len: c_scratch.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "compound_poisson_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "compound_poisson_u: out_std_dev"
                    );
                    assert_eq!(
                        c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "compound_poisson_u: scratch"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                    assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn optimal_filter_fixture_bits() {
    for case in cases::<f64>("optimal_filter") {
        let pulse = &case.data;
        let slope = &case.second;
        let covariance = &case.third;
        let mut amplitude_weights = vec![0.0_f64; case.n];
        let mut c_amplitude_weights = amplitude_weights.clone();
        let mut s_amplitude_weights = amplitude_weights.clone();
        let mut time_weights = vec![0.0_f64; case.n];
        let mut c_time_weights = time_weights.clone();
        let mut s_time_weights = time_weights.clone();
        let mut work = vec![0.0_f64; case.n * case.n + 2 * case.n];
        let mut c_work = work.clone();
        let mut s_work = work.clone();
        let mut c_result = Pair64 {
            first: 0.0,
            second: 0.0,
        };
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::optimal_filter(
            pulse,
            slope,
            covariance,
            &mut amplitude_weights,
            &mut time_weights,
            &mut work,
        );
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_optimal_filter(
                OptimalFilter64 {
                    pulse: Input64 {
                        data: pulse.as_ptr(),
                        len: pulse.len(),
                    },
                    slope: Input64 {
                        data: slope.as_ptr(),
                        len: slope.len(),
                    },
                    covariance: Input64 {
                        data: covariance.as_ptr(),
                        len: covariance.len(),
                    },
                    amplitude_weights: Output64 {
                        data: c_amplitude_weights.as_mut_ptr(),
                        staging: s_amplitude_weights.as_mut_ptr(),
                        len: c_amplitude_weights.len(),
                    },
                    time_weights: Output64 {
                        data: c_time_weights.as_mut_ptr(),
                        staging: s_time_weights.as_mut_ptr(),
                        len: c_time_weights.len(),
                    },
                    work: Output64 {
                        data: c_work.as_mut_ptr(),
                        staging: s_work.as_mut_ptr(),
                        len: c_work.len(),
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_amplitude_weights
                        .iter()
                        .map(|x| x.to_bits())
                        .collect::<Vec<_>>(),
                    amplitude_weights
                        .iter()
                        .map(|x| x.to_bits())
                        .collect::<Vec<_>>(),
                    "optimal_filter: amplitude_weights"
                );
                assert_eq!(
                    c_time_weights
                        .iter()
                        .map(|x| x.to_bits())
                        .collect::<Vec<_>>(),
                    time_weights.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "optimal_filter: time_weights"
                );
                assert_eq!(
                    c_work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "optimal_filter: work"
                );
                assert_eq!(c_result.first.to_bits(), value.0.to_bits());
                assert_eq!(c_result.second.to_bits(), value.1.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_amplitude_weights.iter().all(|x| x.to_bits() == 0));
                assert!(c_time_weights.iter().all(|x| x.to_bits() == 0));
                assert!(c_work.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn apply_filter_fixture_bits() {
    for case in cases::<f64>("optimal_filter") {
        let samples = &case.data;
        let amplitude_weights = &case.second;
        let time_weights = &case.data;
        let mut c_result = Pair64 {
            first: 0.0,
            second: 0.0,
        };
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::apply_filter(samples, amplitude_weights, time_weights);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_apply_filter(
                ApplyFilter64 {
                    samples: Input64 {
                        data: samples.as_ptr(),
                        len: samples.len(),
                    },
                    amplitude_weights: Input64 {
                        data: amplitude_weights.as_ptr(),
                        len: amplitude_weights.len(),
                    },
                    time_weights: Input64 {
                        data: time_weights.as_ptr(),
                        len: time_weights.len(),
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.first.to_bits(), value.0.to_bits());
                assert_eq!(c_result.second.to_bits(), value.1.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn apply_filter_u_fixture_bits() {
    for case in cases::<f64>("optimal_filter") {
        for deviation in [0.0_f64, 0.125, -1.0, f64::NAN, f64::INFINITY] {
            let deviations = [deviation];
            let samples = &case.data;
            let amplitude_weights = &case.second;
            let time_weights = &case.data;
            let std_dev = &deviations;
            let mut c_result = Quad64 {
                value: Pair64 {
                    first: 0.0,
                    second: 0.0,
                },
                std_dev: Pair64 {
                    first: 0.0,
                    second: 0.0,
                },
            };
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::apply_filter_u(samples, amplitude_weights, time_weights, std_dev);
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_apply_filter_u(
                    ApplyFilterU64 {
                        samples: Input64 {
                            data: samples.as_ptr(),
                            len: samples.len(),
                        },
                        amplitude_weights: Input64 {
                            data: amplitude_weights.as_ptr(),
                            len: amplitude_weights.len(),
                        },
                        time_weights: Input64 {
                            data: time_weights.as_ptr(),
                            len: time_weights.len(),
                        },
                        std_dev: Input64 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        result: &raw mut c_result,
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(value) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(c_result.value.first.to_bits(), value.0.0.to_bits());
                    assert_eq!(c_result.value.second.to_bits(), value.0.1.to_bits());
                    assert_eq!(c_result.std_dev.first.to_bits(), value.1.0.to_bits());
                    assert_eq!(c_result.std_dev.second.to_bits(), value.1.1.to_bits());
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                }
            }
        }
    }
}
#[test]
fn smear_scratch_len_fixture_bits() {
    for case in cases::<f64>("smear") {
        let mut c_result = 0;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::smear_scratch_len(case.n, case.a, case.b);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_smear_scratch_len(
                SmearScratchLen64 {
                    n: case.n,
                    step: case.a,
                    resolution: case.b,
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result, value);
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn smear_kernel_scratch_len_fixture_bits() {
    for case in cases::<f64>("smear") {
        let kernel = [0.25_f64, 0.5, 0.25];
        let mut c_result = 0;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::smear_kernel_scratch_len(case.n, 3);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_smear_kernel_scratch_len(
                SmearKernelScratchLen64 {
                    n: case.n,
                    kernel_len: 3,
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result, value);
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn smear_fixture_bits() {
    for case in cases::<f64>("smear") {
        let density = &case.data;
        let mut out = vec![0.0_f64; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut scratch = vec![0.0_f64; rust::smear_scratch_len(case.n, case.a, case.b).unwrap()];
        let mut c_scratch = scratch.clone();
        let mut s_scratch = scratch.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::smear(density, case.a, case.b, &mut out, &mut scratch);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_smear(
                Smear64 {
                    density: Input64 {
                        data: density.as_ptr(),
                        len: density.len(),
                    },
                    step: case.a,
                    resolution: case.b,
                    out: Output64 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                    scratch: Output64 {
                        data: c_scratch.as_mut_ptr(),
                        staging: s_scratch.as_mut_ptr(),
                        len: c_scratch.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "smear: out"
                );
                assert_eq!(
                    c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "smear: scratch"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
                assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn smear_kernel_fixture_bits() {
    for case in cases::<f64>("smear") {
        let kernel = [0.25_f64, 0.5, 0.25];
        let density = &case.data;
        let kernel = &kernel;
        let mut out = vec![0.0_f64; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut scratch = vec![0.0_f64; rust::smear_kernel_scratch_len(case.n, 3).unwrap()];
        let mut c_scratch = scratch.clone();
        let mut s_scratch = scratch.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::smear_kernel(density, kernel, &mut out, &mut scratch);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_smear_kernel(
                SmearKernel64 {
                    density: Input64 {
                        data: density.as_ptr(),
                        len: density.len(),
                    },
                    kernel: Input64 {
                        data: kernel.as_ptr(),
                        len: kernel.len(),
                    },
                    out: Output64 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                    scratch: Output64 {
                        data: c_scratch.as_mut_ptr(),
                        staging: s_scratch.as_mut_ptr(),
                        len: c_scratch.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "smear_kernel: out"
                );
                assert_eq!(
                    c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "smear_kernel: scratch"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
                assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn smear_u_fixture_bits() {
    for case in cases::<f64>("smear") {
        for deviation in [0.0_f64, 0.125, -1.0, f64::NAN, f64::INFINITY] {
            let deviations = [deviation];
            let density = &case.data;
            let std_dev = &deviations;
            let mut out = vec![0.0_f64; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f64; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut scratch =
                vec![0.0_f64; rust::smear_scratch_len(case.n, case.a, case.b).unwrap()];
            let mut c_scratch = scratch.clone();
            let mut s_scratch = scratch.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::smear_u(
                density,
                std_dev,
                case.a,
                case.b,
                &mut out,
                &mut out_std_dev,
                &mut scratch,
            );
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_smear_u(
                    SmearU64 {
                        density: Input64 {
                            data: density.as_ptr(),
                            len: density.len(),
                        },
                        std_dev: Input64 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        step: case.a,
                        resolution: case.b,
                        out: Output64 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output64 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                        scratch: Output64 {
                            data: c_scratch.as_mut_ptr(),
                            staging: s_scratch.as_mut_ptr(),
                            len: c_scratch.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_u: out_std_dev"
                    );
                    assert_eq!(
                        c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_u: scratch"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                    assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn smear_kernel_u_fixture_bits() {
    for case in cases::<f64>("smear") {
        for deviation in [0.0_f64, 0.125, -1.0, f64::NAN, f64::INFINITY] {
            let deviations = [deviation];
            let kernel = [0.25_f64, 0.5, 0.25];
            let density = &case.data;
            let std_dev = &deviations;
            let kernel = &kernel;
            let mut out = vec![0.0_f64; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f64; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut scratch = vec![0.0_f64; rust::smear_kernel_scratch_len(case.n, 3).unwrap()];
            let mut c_scratch = scratch.clone();
            let mut s_scratch = scratch.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::smear_kernel_u(
                density,
                std_dev,
                kernel,
                &mut out,
                &mut out_std_dev,
                &mut scratch,
            );
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_smear_kernel_u(
                    SmearKernelU64 {
                        density: Input64 {
                            data: density.as_ptr(),
                            len: density.len(),
                        },
                        std_dev: Input64 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        kernel: Input64 {
                            data: kernel.as_ptr(),
                            len: kernel.len(),
                        },
                        out: Output64 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output64 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                        scratch: Output64 {
                            data: c_scratch.as_mut_ptr(),
                            staging: s_scratch.as_mut_ptr(),
                            len: c_scratch.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_kernel_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_kernel_u: out_std_dev"
                    );
                    assert_eq!(
                        c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_kernel_u: scratch"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                    assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn transverse_momentum_fixture_bits() {
    for case in cases::<f64>("transverse_momentum") {
        let mut c_result = Inverted64 {
            value: 0.0,
            error: 0.0,
        };
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::transverse_momentum(|t| integrand(t, case.context), case.a, 0.05, 80);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_transverse_momentum(
                TransverseMomentum64 {
                    f: Some(integrand64),
                    context: case.context,
                    q: case.a,
                    step: 0.05,
                    terms: 80,
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.value.to_bits(), value.value.to_bits());
                assert_eq!(c_result.error.to_bits(), value.error.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn beam_tune_fixture_bits() {
    for case in cases::<f64>("beam_tune") {
        let turns = &case.data;
        let mut work = vec![0.0_f64; case.n];
        let mut c_work = work.clone();
        let mut s_work = work.clone();
        let mut c_result = 0.0_f64;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::beam_tune(turns, &mut work);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_beam_tune(
                BeamTune64 {
                    turns: Input64 {
                        data: turns.as_ptr(),
                        len: turns.len(),
                    },
                    work: Output64 {
                        data: c_work.as_mut_ptr(),
                        staging: s_work.as_mut_ptr(),
                        len: c_work.len(),
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "beam_tune: work"
                );
                assert_eq!(c_result.to_bits(), value.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_work.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn beam_tune_u_fixture_bits() {
    for case in cases::<f64>("beam_tune") {
        for deviation in [0.0_f64, 0.125, -1.0, f64::NAN, f64::INFINITY] {
            let deviations = [deviation];
            let turns = &case.data;
            let std_dev = &deviations;
            let mut work = vec![0.0_f64; case.n];
            let mut c_work = work.clone();
            let mut s_work = work.clone();
            let mut c_result = Pair64 {
                first: 0.0,
                second: 0.0,
            };
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::beam_tune_u(turns, std_dev, &mut work);
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_beam_tune_u(
                    BeamTuneU64 {
                        turns: Input64 {
                            data: turns.as_ptr(),
                            len: turns.len(),
                        },
                        std_dev: Input64 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        work: Output64 {
                            data: c_work.as_mut_ptr(),
                            staging: s_work.as_mut_ptr(),
                            len: c_work.len(),
                        },
                        result: &raw mut c_result,
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(value) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "beam_tune_u: work"
                    );
                    assert_eq!(c_result.first.to_bits(), value.0.to_bits());
                    assert_eq!(c_result.second.to_bits(), value.1.to_bits());
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_work.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn wiener_deconvolve_fixture_bits() {
    for case in cases::<f64>("wiener_deconvolve") {
        let data = &case.data;
        let response = &case.second;
        let noise_power = &case.third;
        let signal_power = &case.fourth;
        let mut out = vec![0.0_f64; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut scratch = vec![0.0_f64; 6 * case.n];
        let mut c_scratch = scratch.clone();
        let mut s_scratch = scratch.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::wiener_deconvolve(
            data,
            response,
            noise_power,
            signal_power,
            &mut out,
            &mut scratch,
        );
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_wiener_deconvolve(
                WienerDeconvolve64 {
                    data: Input64 {
                        data: data.as_ptr(),
                        len: data.len(),
                    },
                    response: Input64 {
                        data: response.as_ptr(),
                        len: response.len(),
                    },
                    noise_power: Input64 {
                        data: noise_power.as_ptr(),
                        len: noise_power.len(),
                    },
                    signal_power: Input64 {
                        data: signal_power.as_ptr(),
                        len: signal_power.len(),
                    },
                    out: Output64 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                    scratch: Output64 {
                        data: c_scratch.as_mut_ptr(),
                        staging: s_scratch.as_mut_ptr(),
                        len: c_scratch.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "wiener_deconvolve: out"
                );
                assert_eq!(
                    c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "wiener_deconvolve: scratch"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
                assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn wiener_deconvolve_u_fixture_bits() {
    for case in cases::<f64>("wiener_deconvolve") {
        for deviation in [0.0_f64, 0.125, -1.0, f64::NAN, f64::INFINITY] {
            let deviations = [deviation];
            let data = &case.data;
            let response = &case.second;
            let noise_power = &case.third;
            let signal_power = &case.fourth;
            let std_dev = &deviations;
            let mut out = vec![0.0_f64; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f64; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut scratch = vec![0.0_f64; 6 * case.n];
            let mut c_scratch = scratch.clone();
            let mut s_scratch = scratch.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::wiener_deconvolve_u(
                data,
                response,
                noise_power,
                signal_power,
                std_dev,
                &mut out,
                &mut out_std_dev,
                &mut scratch,
            );
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_wiener_deconvolve_u(
                    WienerDeconvolveU64 {
                        data: Input64 {
                            data: data.as_ptr(),
                            len: data.len(),
                        },
                        response: Input64 {
                            data: response.as_ptr(),
                            len: response.len(),
                        },
                        noise_power: Input64 {
                            data: noise_power.as_ptr(),
                            len: noise_power.len(),
                        },
                        signal_power: Input64 {
                            data: signal_power.as_ptr(),
                            len: signal_power.len(),
                        },
                        std_dev: Input64 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        out: Output64 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output64 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                        scratch: Output64 {
                            data: c_scratch.as_mut_ptr(),
                            staging: s_scratch.as_mut_ptr(),
                            len: c_scratch.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "wiener_deconvolve_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "wiener_deconvolve_u: out_std_dev"
                    );
                    assert_eq!(
                        c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "wiener_deconvolve_u: scratch"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                    assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[cfg(test)]
extern "C" fn phi32(t: f32, context: *mut core::ffi::c_void) -> Pair32 {
    phi(t, context).into()
}
#[cfg(test)]
extern "C" fn integrand32(t: f32, context: *mut core::ffi::c_void) -> f32 {
    integrand(t, context)
}
#[test]
fn langaus_pdf_f32_fixture_bits() {
    for case in cases::<f32>("langaus") {
        let parameters = rust::Langaus {
            location: 0.0,
            width: 1.0,
            sigma: case.b,
        };
        let mut c_result = 0.0_f32;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::langaus_pdf(case.a, parameters);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_langaus_pdf_f32(
                LangausPdf32 {
                    x: case.a,
                    parameters: Langaus32 {
                        location: parameters.location,
                        width: parameters.width,
                        sigma: parameters.sigma,
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.to_bits(), value.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn langaus_cdf_f32_fixture_bits() {
    for case in cases::<f32>("langaus") {
        let parameters = rust::Langaus {
            location: 0.0,
            width: 1.0,
            sigma: case.b,
        };
        let mut c_result = 0.0_f32;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::langaus_cdf(case.a, parameters);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_langaus_cdf_f32(
                LangausCdf32 {
                    x: case.a,
                    parameters: Langaus32 {
                        location: parameters.location,
                        width: parameters.width,
                        sigma: parameters.sigma,
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.to_bits(), value.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn langaus_pdf_u_f32_fixture_bits() {
    for case in cases::<f32>("langaus") {
        for deviation in [0.0_f32, 0.125, -1.0, f32::NAN, f32::INFINITY] {
            let parameters = rust::Langaus {
                location: 0.0,
                width: 1.0,
                sigma: case.b,
            };
            let std_dev = rust::Langaus {
                location: deviation,
                width: deviation,
                sigma: deviation,
            };
            let mut c_result = Pair32 {
                first: 0.0,
                second: 0.0,
            };
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::langaus_pdf_u(case.a, parameters, std_dev);
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_langaus_pdf_u_f32(
                    LangausPdfU32 {
                        x: case.a,
                        parameters: Langaus32 {
                            location: parameters.location,
                            width: parameters.width,
                            sigma: parameters.sigma,
                        },
                        std_dev: Langaus32 {
                            location: std_dev.location,
                            width: std_dev.width,
                            sigma: std_dev.sigma,
                        },
                        result: &raw mut c_result,
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(value) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(c_result.first.to_bits(), value.0.to_bits());
                    assert_eq!(c_result.second.to_bits(), value.1.to_bits());
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                }
            }
        }
    }
}
#[test]
fn langaus_cdf_u_f32_fixture_bits() {
    for case in cases::<f32>("langaus") {
        for deviation in [0.0_f32, 0.125, -1.0, f32::NAN, f32::INFINITY] {
            let parameters = rust::Langaus {
                location: 0.0,
                width: 1.0,
                sigma: case.b,
            };
            let std_dev = rust::Langaus {
                location: deviation,
                width: deviation,
                sigma: deviation,
            };
            let mut c_result = Pair32 {
                first: 0.0,
                second: 0.0,
            };
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::langaus_cdf_u(case.a, parameters, std_dev);
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_langaus_cdf_u_f32(
                    LangausCdfU32 {
                        x: case.a,
                        parameters: Langaus32 {
                            location: parameters.location,
                            width: parameters.width,
                            sigma: parameters.sigma,
                        },
                        std_dev: Langaus32 {
                            location: std_dev.location,
                            width: std_dev.width,
                            sigma: std_dev.sigma,
                        },
                        result: &raw mut c_result,
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(value) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(c_result.first.to_bits(), value.0.to_bits());
                    assert_eq!(c_result.second.to_bits(), value.1.to_bits());
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                }
            }
        }
    }
}
#[test]
fn langaus_mode_f32_fixture_bits() {
    for case in cases::<f32>("langaus") {
        let parameters = rust::Langaus {
            location: 0.0,
            width: 1.0,
            sigma: case.b,
        };
        let mut c_result = 0.0_f32;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::langaus_mode(parameters);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_langaus_mode_f32(
                LangausMode32 {
                    parameters: Langaus32 {
                        location: parameters.location,
                        width: parameters.width,
                        sigma: parameters.sigma,
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.to_bits(), value.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn fox_wolfram_f32_fixture_bits() {
    for case in cases::<f32>("fox_wolfram") {
        let momenta = &case.momenta;
        let mut out = vec![0.0_f32; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::fox_wolfram(momenta, &mut out);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_fox_wolfram_f32(
                FoxWolfram32 {
                    momenta: Triples32 {
                        data: momenta.as_ptr(),
                        len: momenta.len(),
                    },
                    out: Output32 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "fox_wolfram: out"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn jet_image_filter_f32_fixture_bits() {
    for case in cases::<f32>("jet_image_filter") {
        let image = &case.data;
        let kernel = &case.second;
        let mut out = vec![0.0_f32; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut scratch = vec![0.0_f32; case.shape[1]];
        let mut c_scratch = scratch.clone();
        let mut s_scratch = scratch.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::jet_image_filter(
            image,
            case.shape,
            kernel,
            case.kernel_shape,
            &mut out,
            &mut scratch,
        );
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_jet_image_filter_f32(
                JetImageFilter32 {
                    image: Input32 {
                        data: image.as_ptr(),
                        len: image.len(),
                    },
                    shape: case.shape,
                    kernel: Input32 {
                        data: kernel.as_ptr(),
                        len: kernel.len(),
                    },
                    kernel_shape: case.kernel_shape,
                    out: Output32 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                    scratch: Output32 {
                        data: c_scratch.as_mut_ptr(),
                        staging: s_scratch.as_mut_ptr(),
                        len: c_scratch.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "jet_image_filter: out"
                );
                assert_eq!(
                    c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "jet_image_filter: scratch"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
                assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn jet_image_filter_u_f32_fixture_bits() {
    for case in cases::<f32>("jet_image_filter") {
        for deviation in [0.0_f32, 0.125, -1.0, f32::NAN, f32::INFINITY] {
            let deviations = [deviation];
            let image = &case.data;
            let std_dev = &deviations;
            let kernel = &case.second;
            let mut out = vec![0.0_f32; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f32; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut scratch = vec![0.0_f32; case.shape[1]];
            let mut c_scratch = scratch.clone();
            let mut s_scratch = scratch.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::jet_image_filter_u(
                image,
                std_dev,
                case.shape,
                kernel,
                case.kernel_shape,
                &mut out,
                &mut out_std_dev,
                &mut scratch,
            );
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_jet_image_filter_u_f32(
                    JetImageFilterU32 {
                        image: Input32 {
                            data: image.as_ptr(),
                            len: image.len(),
                        },
                        std_dev: Input32 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        shape: case.shape,
                        kernel: Input32 {
                            data: kernel.as_ptr(),
                            len: kernel.len(),
                        },
                        kernel_shape: case.kernel_shape,
                        out: Output32 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output32 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                        scratch: Output32 {
                            data: c_scratch.as_mut_ptr(),
                            staging: s_scratch.as_mut_ptr(),
                            len: c_scratch.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "jet_image_filter_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "jet_image_filter_u: out_std_dev"
                    );
                    assert_eq!(
                        c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "jet_image_filter_u: scratch"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                    assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn fox_wolfram_u_f32_fixture_bits() {
    for case in cases::<f32>("fox_wolfram") {
        for deviation in [0.0_f32, 0.125, -1.0, f32::NAN, f32::INFINITY] {
            let deviations = [[deviation; 3]];
            let momenta = &case.momenta;
            let std_dev = &deviations;
            let mut out = vec![0.0_f32; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f32; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::fox_wolfram_u(momenta, std_dev, &mut out, &mut out_std_dev);
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_fox_wolfram_u_f32(
                    FoxWolframU32 {
                        momenta: Triples32 {
                            data: momenta.as_ptr(),
                            len: momenta.len(),
                        },
                        std_dev: Triples32 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        out: Output32 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output32 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "fox_wolfram_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "fox_wolfram_u: out_std_dev"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn density_at_f32_fixture_bits() {
    for case in cases::<f32>("characteristic_inversion") {
        let limits = rust::InversionLimits {
            tolerance: 1e-5_f32,
            t_max: 1e8,
            max_panels: 200_000,
        };
        let mut c_result = Inverted32 {
            value: 0.0,
            error: 0.0,
        };
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::density_at(|t| phi(t, case.context), case.a, &limits);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_density_at_f32(
                DensityAt32 {
                    phi: Some(phi32),
                    context: case.context,
                    x: case.a,
                    limits: Limits32 {
                        tolerance: limits.tolerance,
                        t_max: limits.t_max,
                        max_panels: limits.max_panels,
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.value.to_bits(), value.value.to_bits());
                assert_eq!(c_result.error.to_bits(), value.error.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn distribution_at_f32_fixture_bits() {
    for case in cases::<f32>("characteristic_inversion") {
        let limits = rust::InversionLimits {
            tolerance: 1e-5_f32,
            t_max: 1e8,
            max_panels: 200_000,
        };
        let mut c_result = Inverted32 {
            value: 0.0,
            error: 0.0,
        };
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::distribution_at(|t| phi(t, case.context), case.a, &limits);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_distribution_at_f32(
                DistributionAt32 {
                    phi: Some(phi32),
                    context: case.context,
                    x: case.a,
                    limits: Limits32 {
                        tolerance: limits.tolerance,
                        t_max: limits.t_max,
                        max_panels: limits.max_panels,
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.value.to_bits(), value.value.to_bits());
                assert_eq!(c_result.error.to_bits(), value.error.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn compound_poisson_scratch_len_f32_fixture_bits() {
    for case in cases::<f32>("compound_poisson") {
        let mut c_result = 0;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::compound_poisson_scratch_len(case.n, case.data.len());
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_compound_poisson_scratch_len_f32(
                CompoundPoissonScratchLen32 {
                    n: case.n,
                    single_len: case.data.len(),
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result, value);
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn compound_poisson_f32_fixture_bits() {
    for case in cases::<f32>("compound_poisson") {
        let single = &case.data;
        let mut out = vec![0.0_f32; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut scratch =
            vec![0.0_f32; rust::compound_poisson_scratch_len(case.n, case.data.len()).unwrap()];
        let mut c_scratch = scratch.clone();
        let mut s_scratch = scratch.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::compound_poisson(case.a, single, &mut out, &mut scratch);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_compound_poisson_f32(
                CompoundPoisson32 {
                    mean: case.a,
                    single: Input32 {
                        data: single.as_ptr(),
                        len: single.len(),
                    },
                    out: Output32 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                    scratch: Output32 {
                        data: c_scratch.as_mut_ptr(),
                        staging: s_scratch.as_mut_ptr(),
                        len: c_scratch.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "compound_poisson: out"
                );
                assert_eq!(
                    c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "compound_poisson: scratch"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
                assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn compound_poisson_panjer_f32_fixture_bits() {
    for case in cases::<f32>("compound_poisson") {
        let single = &case.data;
        let mut out = vec![0.0_f32; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::compound_poisson_panjer(case.a, single, &mut out);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_compound_poisson_panjer_f32(
                CompoundPoissonPanjer32 {
                    mean: case.a,
                    single: Input32 {
                        data: single.as_ptr(),
                        len: single.len(),
                    },
                    out: Output32 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "compound_poisson_panjer: out"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn compound_poisson_u_f32_fixture_bits() {
    for case in cases::<f32>("compound_poisson") {
        for deviation in [0.0_f32, 0.125, -1.0, f32::NAN, f32::INFINITY] {
            let deviations = [deviation];
            let single = &case.data;
            let std_single = &deviations;
            let mut out = vec![0.0_f32; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f32; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut scratch =
                vec![0.0_f32; rust::compound_poisson_scratch_len(case.n, case.data.len()).unwrap()];
            let mut c_scratch = scratch.clone();
            let mut s_scratch = scratch.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::compound_poisson_u(
                case.a,
                single,
                deviation,
                std_single,
                &mut out,
                &mut out_std_dev,
                &mut scratch,
            );
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_compound_poisson_u_f32(
                    CompoundPoissonU32 {
                        mean: case.a,
                        single: Input32 {
                            data: single.as_ptr(),
                            len: single.len(),
                        },
                        std_mean: deviation,
                        std_single: Input32 {
                            data: std_single.as_ptr(),
                            len: std_single.len(),
                        },
                        out: Output32 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output32 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                        scratch: Output32 {
                            data: c_scratch.as_mut_ptr(),
                            staging: s_scratch.as_mut_ptr(),
                            len: c_scratch.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "compound_poisson_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "compound_poisson_u: out_std_dev"
                    );
                    assert_eq!(
                        c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "compound_poisson_u: scratch"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                    assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn optimal_filter_f32_fixture_bits() {
    for case in cases::<f32>("optimal_filter") {
        let pulse = &case.data;
        let slope = &case.second;
        let covariance = &case.third;
        let mut amplitude_weights = vec![0.0_f32; case.n];
        let mut c_amplitude_weights = amplitude_weights.clone();
        let mut s_amplitude_weights = amplitude_weights.clone();
        let mut time_weights = vec![0.0_f32; case.n];
        let mut c_time_weights = time_weights.clone();
        let mut s_time_weights = time_weights.clone();
        let mut work = vec![0.0_f32; case.n * case.n + 2 * case.n];
        let mut c_work = work.clone();
        let mut s_work = work.clone();
        let mut c_result = Pair32 {
            first: 0.0,
            second: 0.0,
        };
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::optimal_filter(
            pulse,
            slope,
            covariance,
            &mut amplitude_weights,
            &mut time_weights,
            &mut work,
        );
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_optimal_filter_f32(
                OptimalFilter32 {
                    pulse: Input32 {
                        data: pulse.as_ptr(),
                        len: pulse.len(),
                    },
                    slope: Input32 {
                        data: slope.as_ptr(),
                        len: slope.len(),
                    },
                    covariance: Input32 {
                        data: covariance.as_ptr(),
                        len: covariance.len(),
                    },
                    amplitude_weights: Output32 {
                        data: c_amplitude_weights.as_mut_ptr(),
                        staging: s_amplitude_weights.as_mut_ptr(),
                        len: c_amplitude_weights.len(),
                    },
                    time_weights: Output32 {
                        data: c_time_weights.as_mut_ptr(),
                        staging: s_time_weights.as_mut_ptr(),
                        len: c_time_weights.len(),
                    },
                    work: Output32 {
                        data: c_work.as_mut_ptr(),
                        staging: s_work.as_mut_ptr(),
                        len: c_work.len(),
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_amplitude_weights
                        .iter()
                        .map(|x| x.to_bits())
                        .collect::<Vec<_>>(),
                    amplitude_weights
                        .iter()
                        .map(|x| x.to_bits())
                        .collect::<Vec<_>>(),
                    "optimal_filter: amplitude_weights"
                );
                assert_eq!(
                    c_time_weights
                        .iter()
                        .map(|x| x.to_bits())
                        .collect::<Vec<_>>(),
                    time_weights.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "optimal_filter: time_weights"
                );
                assert_eq!(
                    c_work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "optimal_filter: work"
                );
                assert_eq!(c_result.first.to_bits(), value.0.to_bits());
                assert_eq!(c_result.second.to_bits(), value.1.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_amplitude_weights.iter().all(|x| x.to_bits() == 0));
                assert!(c_time_weights.iter().all(|x| x.to_bits() == 0));
                assert!(c_work.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn apply_filter_f32_fixture_bits() {
    for case in cases::<f32>("optimal_filter") {
        let samples = &case.data;
        let amplitude_weights = &case.second;
        let time_weights = &case.data;
        let mut c_result = Pair32 {
            first: 0.0,
            second: 0.0,
        };
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::apply_filter(samples, amplitude_weights, time_weights);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_apply_filter_f32(
                ApplyFilter32 {
                    samples: Input32 {
                        data: samples.as_ptr(),
                        len: samples.len(),
                    },
                    amplitude_weights: Input32 {
                        data: amplitude_weights.as_ptr(),
                        len: amplitude_weights.len(),
                    },
                    time_weights: Input32 {
                        data: time_weights.as_ptr(),
                        len: time_weights.len(),
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.first.to_bits(), value.0.to_bits());
                assert_eq!(c_result.second.to_bits(), value.1.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn apply_filter_u_f32_fixture_bits() {
    for case in cases::<f32>("optimal_filter") {
        for deviation in [0.0_f32, 0.125, -1.0, f32::NAN, f32::INFINITY] {
            let deviations = [deviation];
            let samples = &case.data;
            let amplitude_weights = &case.second;
            let time_weights = &case.data;
            let std_dev = &deviations;
            let mut c_result = Quad32 {
                value: Pair32 {
                    first: 0.0,
                    second: 0.0,
                },
                std_dev: Pair32 {
                    first: 0.0,
                    second: 0.0,
                },
            };
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::apply_filter_u(samples, amplitude_weights, time_weights, std_dev);
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_apply_filter_u_f32(
                    ApplyFilterU32 {
                        samples: Input32 {
                            data: samples.as_ptr(),
                            len: samples.len(),
                        },
                        amplitude_weights: Input32 {
                            data: amplitude_weights.as_ptr(),
                            len: amplitude_weights.len(),
                        },
                        time_weights: Input32 {
                            data: time_weights.as_ptr(),
                            len: time_weights.len(),
                        },
                        std_dev: Input32 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        result: &raw mut c_result,
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(value) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(c_result.value.first.to_bits(), value.0.0.to_bits());
                    assert_eq!(c_result.value.second.to_bits(), value.0.1.to_bits());
                    assert_eq!(c_result.std_dev.first.to_bits(), value.1.0.to_bits());
                    assert_eq!(c_result.std_dev.second.to_bits(), value.1.1.to_bits());
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                }
            }
        }
    }
}
#[test]
fn smear_scratch_len_f32_fixture_bits() {
    for case in cases::<f32>("smear") {
        let mut c_result = 0;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::smear_scratch_len(case.n, case.a, case.b);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_smear_scratch_len_f32(
                SmearScratchLen32 {
                    n: case.n,
                    step: case.a,
                    resolution: case.b,
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result, value);
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn smear_kernel_scratch_len_f32_fixture_bits() {
    for case in cases::<f32>("smear") {
        let kernel = [0.25_f32, 0.5, 0.25];
        let mut c_result = 0;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::smear_kernel_scratch_len(case.n, 3);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_smear_kernel_scratch_len_f32(
                SmearKernelScratchLen32 {
                    n: case.n,
                    kernel_len: 3,
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result, value);
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn smear_f32_fixture_bits() {
    for case in cases::<f32>("smear") {
        let density = &case.data;
        let mut out = vec![0.0_f32; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut scratch = vec![0.0_f32; rust::smear_scratch_len(case.n, case.a, case.b).unwrap()];
        let mut c_scratch = scratch.clone();
        let mut s_scratch = scratch.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::smear(density, case.a, case.b, &mut out, &mut scratch);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_smear_f32(
                Smear32 {
                    density: Input32 {
                        data: density.as_ptr(),
                        len: density.len(),
                    },
                    step: case.a,
                    resolution: case.b,
                    out: Output32 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                    scratch: Output32 {
                        data: c_scratch.as_mut_ptr(),
                        staging: s_scratch.as_mut_ptr(),
                        len: c_scratch.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "smear: out"
                );
                assert_eq!(
                    c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "smear: scratch"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
                assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn smear_kernel_f32_fixture_bits() {
    for case in cases::<f32>("smear") {
        let kernel = [0.25_f32, 0.5, 0.25];
        let density = &case.data;
        let kernel = &kernel;
        let mut out = vec![0.0_f32; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut scratch = vec![0.0_f32; rust::smear_kernel_scratch_len(case.n, 3).unwrap()];
        let mut c_scratch = scratch.clone();
        let mut s_scratch = scratch.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::smear_kernel(density, kernel, &mut out, &mut scratch);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_smear_kernel_f32(
                SmearKernel32 {
                    density: Input32 {
                        data: density.as_ptr(),
                        len: density.len(),
                    },
                    kernel: Input32 {
                        data: kernel.as_ptr(),
                        len: kernel.len(),
                    },
                    out: Output32 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                    scratch: Output32 {
                        data: c_scratch.as_mut_ptr(),
                        staging: s_scratch.as_mut_ptr(),
                        len: c_scratch.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "smear_kernel: out"
                );
                assert_eq!(
                    c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "smear_kernel: scratch"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
                assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn smear_u_f32_fixture_bits() {
    for case in cases::<f32>("smear") {
        for deviation in [0.0_f32, 0.125, -1.0, f32::NAN, f32::INFINITY] {
            let deviations = [deviation];
            let density = &case.data;
            let std_dev = &deviations;
            let mut out = vec![0.0_f32; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f32; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut scratch =
                vec![0.0_f32; rust::smear_scratch_len(case.n, case.a, case.b).unwrap()];
            let mut c_scratch = scratch.clone();
            let mut s_scratch = scratch.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::smear_u(
                density,
                std_dev,
                case.a,
                case.b,
                &mut out,
                &mut out_std_dev,
                &mut scratch,
            );
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_smear_u_f32(
                    SmearU32 {
                        density: Input32 {
                            data: density.as_ptr(),
                            len: density.len(),
                        },
                        std_dev: Input32 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        step: case.a,
                        resolution: case.b,
                        out: Output32 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output32 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                        scratch: Output32 {
                            data: c_scratch.as_mut_ptr(),
                            staging: s_scratch.as_mut_ptr(),
                            len: c_scratch.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_u: out_std_dev"
                    );
                    assert_eq!(
                        c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_u: scratch"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                    assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn smear_kernel_u_f32_fixture_bits() {
    for case in cases::<f32>("smear") {
        for deviation in [0.0_f32, 0.125, -1.0, f32::NAN, f32::INFINITY] {
            let deviations = [deviation];
            let kernel = [0.25_f32, 0.5, 0.25];
            let density = &case.data;
            let std_dev = &deviations;
            let kernel = &kernel;
            let mut out = vec![0.0_f32; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f32; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut scratch = vec![0.0_f32; rust::smear_kernel_scratch_len(case.n, 3).unwrap()];
            let mut c_scratch = scratch.clone();
            let mut s_scratch = scratch.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::smear_kernel_u(
                density,
                std_dev,
                kernel,
                &mut out,
                &mut out_std_dev,
                &mut scratch,
            );
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_smear_kernel_u_f32(
                    SmearKernelU32 {
                        density: Input32 {
                            data: density.as_ptr(),
                            len: density.len(),
                        },
                        std_dev: Input32 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        kernel: Input32 {
                            data: kernel.as_ptr(),
                            len: kernel.len(),
                        },
                        out: Output32 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output32 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                        scratch: Output32 {
                            data: c_scratch.as_mut_ptr(),
                            staging: s_scratch.as_mut_ptr(),
                            len: c_scratch.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_kernel_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_kernel_u: out_std_dev"
                    );
                    assert_eq!(
                        c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "smear_kernel_u: scratch"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                    assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn transverse_momentum_f32_fixture_bits() {
    for case in cases::<f32>("transverse_momentum") {
        let mut c_result = Inverted32 {
            value: 0.0,
            error: 0.0,
        };
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::transverse_momentum(|t| integrand(t, case.context), case.a, 0.05, 80);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_transverse_momentum_f32(
                TransverseMomentum32 {
                    f: Some(integrand32),
                    context: case.context,
                    q: case.a,
                    step: 0.05,
                    terms: 80,
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(c_result.value.to_bits(), value.value.to_bits());
                assert_eq!(c_result.error.to_bits(), value.error.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
            }
        }
    }
}
#[test]
fn beam_tune_f32_fixture_bits() {
    for case in cases::<f32>("beam_tune") {
        let turns = &case.data;
        let mut work = vec![0.0_f32; case.n];
        let mut c_work = work.clone();
        let mut s_work = work.clone();
        let mut c_result = 0.0_f32;
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::beam_tune(turns, &mut work);
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_beam_tune_f32(
                BeamTune32 {
                    turns: Input32 {
                        data: turns.as_ptr(),
                        len: turns.len(),
                    },
                    work: Output32 {
                        data: c_work.as_mut_ptr(),
                        staging: s_work.as_mut_ptr(),
                        len: c_work.len(),
                    },
                    result: &raw mut c_result,
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(value) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "beam_tune: work"
                );
                assert_eq!(c_result.to_bits(), value.to_bits());
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_work.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn beam_tune_u_f32_fixture_bits() {
    for case in cases::<f32>("beam_tune") {
        for deviation in [0.0_f32, 0.125, -1.0, f32::NAN, f32::INFINITY] {
            let deviations = [deviation];
            let turns = &case.data;
            let std_dev = &deviations;
            let mut work = vec![0.0_f32; case.n];
            let mut c_work = work.clone();
            let mut s_work = work.clone();
            let mut c_result = Pair32 {
                first: 0.0,
                second: 0.0,
            };
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::beam_tune_u(turns, std_dev, &mut work);
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_beam_tune_u_f32(
                    BeamTuneU32 {
                        turns: Input32 {
                            data: turns.as_ptr(),
                            len: turns.len(),
                        },
                        std_dev: Input32 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        work: Output32 {
                            data: c_work.as_mut_ptr(),
                            staging: s_work.as_mut_ptr(),
                            len: c_work.len(),
                        },
                        result: &raw mut c_result,
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(value) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        work.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "beam_tune_u: work"
                    );
                    assert_eq!(c_result.first.to_bits(), value.0.to_bits());
                    assert_eq!(c_result.second.to_bits(), value.1.to_bits());
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_work.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
#[test]
fn wiener_deconvolve_f32_fixture_bits() {
    for case in cases::<f32>("wiener_deconvolve") {
        let data = &case.data;
        let response = &case.second;
        let noise_power = &case.third;
        let signal_power = &case.fourth;
        let mut out = vec![0.0_f32; case.n];
        let mut c_out = out.clone();
        let mut s_out = out.clone();
        let mut scratch = vec![0.0_f32; 6 * case.n];
        let mut c_scratch = scratch.clone();
        let mut s_scratch = scratch.clone();
        let mut detail = Detail {
            kind: 0,
            name: [0; 64],
            reason: [0; 192],
            name_len: 0,
            reason_len: 0,
        };
        let expected = rust::wiener_deconvolve(
            data,
            response,
            noise_power,
            signal_power,
            &mut out,
            &mut scratch,
        );
        // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
        let status = unsafe {
            rm_hepspectral_wiener_deconvolve_f32(
                WienerDeconvolve32 {
                    data: Input32 {
                        data: data.as_ptr(),
                        len: data.len(),
                    },
                    response: Input32 {
                        data: response.as_ptr(),
                        len: response.len(),
                    },
                    noise_power: Input32 {
                        data: noise_power.as_ptr(),
                        len: noise_power.len(),
                    },
                    signal_power: Input32 {
                        data: signal_power.as_ptr(),
                        len: signal_power.len(),
                    },
                    out: Output32 {
                        data: c_out.as_mut_ptr(),
                        staging: s_out.as_mut_ptr(),
                        len: c_out.len(),
                    },
                    scratch: Output32 {
                        data: c_scratch.as_mut_ptr(),
                        staging: s_scratch.as_mut_ptr(),
                        len: c_scratch.len(),
                    },
                },
                &raw mut detail,
            )
        };
        match expected {
            Ok(()) => {
                assert_eq!(status, 0, "{detail:?}");
                assert_eq!(
                    c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "wiener_deconvolve: out"
                );
                assert_eq!(
                    c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "wiener_deconvolve: scratch"
                );
            }
            Err(error) => {
                let (kind, name) = match error {
                    rust::Error::InvalidInput { name, .. } => (1, name),
                    rust::Error::Length { name, .. } => (2, name),
                    rust::Error::Overflow { function } => (3, function),
                    _ => (5, "internal"),
                };
                assert_eq!(status, kind);
                assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                assert!(c_out.iter().all(|x| x.to_bits() == 0));
                assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
            }
        }
    }
}
#[test]
fn wiener_deconvolve_u_f32_fixture_bits() {
    for case in cases::<f32>("wiener_deconvolve") {
        for deviation in [0.0_f32, 0.125, -1.0, f32::NAN, f32::INFINITY] {
            let deviations = [deviation];
            let data = &case.data;
            let response = &case.second;
            let noise_power = &case.third;
            let signal_power = &case.fourth;
            let std_dev = &deviations;
            let mut out = vec![0.0_f32; case.n];
            let mut c_out = out.clone();
            let mut s_out = out.clone();
            let mut out_std_dev = vec![0.0_f32; case.n];
            let mut c_out_std_dev = out_std_dev.clone();
            let mut s_out_std_dev = out_std_dev.clone();
            let mut scratch = vec![0.0_f32; 6 * case.n];
            let mut c_scratch = scratch.clone();
            let mut s_scratch = scratch.clone();
            let mut detail = Detail {
                kind: 0,
                name: [0; 64],
                reason: [0; 192],
                name_len: 0,
                reason_len: 0,
            };
            let expected = rust::wiener_deconvolve_u(
                data,
                response,
                noise_power,
                signal_power,
                std_dev,
                &mut out,
                &mut out_std_dev,
                &mut scratch,
            );
            // SAFETY: Inputs and initialized outputs are live and disjoint; staging has equal lengths.
            let status = unsafe {
                rm_hepspectral_wiener_deconvolve_u_f32(
                    WienerDeconvolveU32 {
                        data: Input32 {
                            data: data.as_ptr(),
                            len: data.len(),
                        },
                        response: Input32 {
                            data: response.as_ptr(),
                            len: response.len(),
                        },
                        noise_power: Input32 {
                            data: noise_power.as_ptr(),
                            len: noise_power.len(),
                        },
                        signal_power: Input32 {
                            data: signal_power.as_ptr(),
                            len: signal_power.len(),
                        },
                        std_dev: Input32 {
                            data: std_dev.as_ptr(),
                            len: std_dev.len(),
                        },
                        out: Output32 {
                            data: c_out.as_mut_ptr(),
                            staging: s_out.as_mut_ptr(),
                            len: c_out.len(),
                        },
                        out_std_dev: Output32 {
                            data: c_out_std_dev.as_mut_ptr(),
                            staging: s_out_std_dev.as_mut_ptr(),
                            len: c_out_std_dev.len(),
                        },
                        scratch: Output32 {
                            data: c_scratch.as_mut_ptr(),
                            staging: s_scratch.as_mut_ptr(),
                            len: c_scratch.len(),
                        },
                    },
                    &raw mut detail,
                )
            };
            match expected {
                Ok(()) => {
                    assert_eq!(status, 0, "{detail:?}");
                    assert_eq!(
                        c_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "wiener_deconvolve_u: out"
                    );
                    assert_eq!(
                        c_out_std_dev
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        out_std_dev.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "wiener_deconvolve_u: out_std_dev"
                    );
                    assert_eq!(
                        c_scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "wiener_deconvolve_u: scratch"
                    );
                }
                Err(error) => {
                    let (kind, name) = match error {
                        rust::Error::InvalidInput { name, .. } => (1, name),
                        rust::Error::Length { name, .. } => (2, name),
                        rust::Error::Overflow { function } => (3, function),
                        _ => (5, "internal"),
                    };
                    assert_eq!(status, kind);
                    assert_eq!(&detail.name[..detail.name_len], name.as_bytes());
                    assert!(c_out.iter().all(|x| x.to_bits() == 0));
                    assert!(c_out_std_dev.iter().all(|x| x.to_bits() == 0));
                    assert!(c_scratch.iter().all(|x| x.to_bits() == 0));
                }
            }
        }
    }
}
