//! Replay the event shape fixtures through the C exports and test invalid input.
use ricemath_hep_spectral::Float;
use ricemath_hep_spectral_capi::*;

#[cfg(test)]
fn rows(function: &str) -> Vec<(Vec<&'static str>, Vec<f64>)> {
    let text = include_str!("../../tests/fixtures/event_shapes.tsv");
    text.lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            (c[0] == function && c[2].is_empty()).then(|| {
                let v = c[3].split(',').map(|t| t.parse().unwrap()).collect();
                (c[1].split(';').collect(), v)
            })
        })
        .collect()
}

#[cfg(test)]
fn flat(text: &str) -> Vec<f64> {
    text.split(',').map(|t| t.parse().unwrap()).collect()
}

#[cfg(test)]
fn detail() -> Detail {
    Detail {
        kind: 0,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    }
}

// One body for both precisions; the limits are those of the Rust test.
macro_rules! shapes_replay {
    ($module:ident, $f:ident, $eps:expr, $Triples:ident, $Thrust:ident, $thrust:ident,
     $ThrustU:ident, $thrust_u:ident, $Sph:ident, $sph:ident, $SphU:ident, $sph_u:ident,
     $Lin:ident, $lin:ident, $LinU:ident, $lin_u:ident, $Len:ident, $len:ident,
     $Iso:ident, $iso:ident) => {
        #[cfg(test)]
        mod $module {
            use super::*;
            fn near(got: $f, want: f64, scale: f64) {
                let limit = scale * 256.0 * f64::from($eps);
                assert!((f64::from(got) - want).abs() <= limit, "{got} {want}");
            }
            fn triples(text: &str) -> Vec<[$f; 3]> {
                flat(text)
                    .chunks(3)
                    .map(|p| {
                        [
                            <$f as Float>::from_f64(p[0]),
                            <$f as Float>::from_f64(p[1]),
                            <$f as Float>::from_f64(p[2]),
                        ]
                    })
                    .collect()
            }
            #[test]
            fn replays_thrust_fixtures() {
                for (args, v) in rows("thrust") {
                    let m = triples(args[0]);
                    let sd = vec![[<$f>::default(); 3]; m.len()];
                    let mt = $Triples {
                        data: m.as_ptr(),
                        len: m.len(),
                    };
                    let st = $Triples {
                        data: sd.as_ptr(),
                        len: sd.len(),
                    };
                    let mut out = [<$f>::default(); 12];
                    let mut d = detail();
                    // SAFETY: Inputs and outputs are live and disjoint.
                    let s = unsafe {
                        $thrust(
                            $Thrust {
                                momenta: mt,
                                out: out.as_mut_ptr(),
                            },
                            &mut d,
                        )
                    };
                    assert_eq!(s, 0);
                    near(out[0], v[0], 1.0);
                    near(out[4], v[1], 1.0);
                    near(out[8], v[2], 1.0);
                    let mut outu = [<$f>::default(); 12];
                    let mut spread = [<$f>::from(1_u8); 1];
                    // SAFETY: Inputs and outputs are live and disjoint.
                    let s = unsafe {
                        $thrust_u(
                            $ThrustU {
                                momenta: mt,
                                std_dev: st,
                                out: outu.as_mut_ptr(),
                                out_std_dev: spread.as_mut_ptr(),
                            },
                            &mut d,
                        )
                    };
                    assert_eq!(s, 0);
                    assert_eq!(outu, out);
                    assert_eq!(spread[0], 0.0);
                }
            }
            #[test]
            fn replays_tensor_fixtures() {
                for (args, v) in rows("tensors") {
                    let m = triples(args[0]);
                    let sd = vec![[<$f>::default(); 3]; m.len()];
                    let mt = $Triples {
                        data: m.as_ptr(),
                        len: m.len(),
                    };
                    let st = $Triples {
                        data: sd.as_ptr(),
                        len: sd.len(),
                    };
                    let (mut sp, mut li) = ([<$f>::default(); 5], [<$f>::default(); 5]);
                    let mut d = detail();
                    // SAFETY: Inputs and outputs are live and disjoint.
                    let s = unsafe {
                        $sph(
                            $Sph {
                                momenta: mt,
                                out: sp.as_mut_ptr(),
                            },
                            &mut d,
                        )
                    };
                    assert_eq!(s, 0);
                    // SAFETY: Inputs and outputs are live and disjoint.
                    let s = unsafe {
                        $lin(
                            $Lin {
                                momenta: mt,
                                out: li.as_mut_ptr(),
                            },
                            &mut d,
                        )
                    };
                    assert_eq!(s, 0);
                    near(sp[0], v[0], 1.0);
                    near(sp[1], v[1], 1.0);
                    near(li[0], v[2], 1.0);
                    near(li[1], v[3], 1.0);
                    for k in 0..3 {
                        near(sp[2 + k], v[4 + k], 1.0);
                        near(li[2 + k], v[7 + k], 1.0);
                    }
                    let (mut spu, mut liu) = ([<$f>::default(); 5], [<$f>::default(); 5]);
                    let (mut a, mut b) = ([<$f>::from(1_u8); 2], [<$f>::from(1_u8); 2]);
                    // SAFETY: Inputs and outputs are live and disjoint.
                    let s = unsafe {
                        $sph_u(
                            $SphU {
                                momenta: mt,
                                std_dev: st,
                                out: spu.as_mut_ptr(),
                                out_std_dev: a.as_mut_ptr(),
                            },
                            &mut d,
                        )
                    };
                    assert_eq!(s, 0);
                    // SAFETY: Inputs and outputs are live and disjoint.
                    let s = unsafe {
                        $lin_u(
                            $LinU {
                                momenta: mt,
                                std_dev: st,
                                out: liu.as_mut_ptr(),
                                out_std_dev: b.as_mut_ptr(),
                            },
                            &mut d,
                        )
                    };
                    assert_eq!(s, 0);
                    assert_eq!((spu, liu, a, b), (sp, li, [0.0; 2], [0.0; 2]));
                }
            }
            #[test]
            fn replays_isotropy_fixtures() {
                for (args, v) in rows("event_isotropy") {
                    let m = triples(args[0]);
                    let mt = $Triples {
                        data: m.as_ptr(),
                        len: m.len(),
                    };
                    let mut n = 0_usize;
                    let mut d = detail();
                    // SAFETY: The result pointer is live.
                    let s = unsafe {
                        $len(
                            $Len {
                                particles: m.len(),
                                result: &mut n,
                            },
                            &mut d,
                        )
                    };
                    assert_eq!((s, n), (0, 2 * m.len()));
                    let mut work = vec![<$f>::default(); n];
                    let mut out = <$f>::default();
                    // SAFETY: Inputs and outputs are live and disjoint.
                    let s = unsafe {
                        $iso(
                            $Iso {
                                momenta: mt,
                                ring_points: args[1].parse().unwrap(),
                                work: work.as_mut_ptr(),
                                work_len: n,
                                out: &mut out,
                            },
                            &mut d,
                        )
                    };
                    assert_eq!(s, 0);
                    near(out, v[0], 4.0);
                }
            }
            #[test]
            fn rejects_invalid_input() {
                let m = [[<$f>::from(1_u8), 0.0, 0.0]];
                let mt = $Triples {
                    data: m.as_ptr(),
                    len: 1,
                };
                let mut work = [<$f>::default(); 2];
                let mut out = <$f>::default();
                let mut d = detail();
                // SAFETY: Inputs and outputs are live and disjoint; ring_points is invalid.
                let s = unsafe {
                    $iso(
                        $Iso {
                            momenta: mt,
                            ring_points: 0,
                            work: work.as_mut_ptr(),
                            work_len: 2,
                            out: &mut out,
                        },
                        &mut d,
                    )
                };
                assert_eq!(s, 1);
                assert_eq!(&d.name[..d.name_len], b"ring_points");
                // SAFETY: A null output is reported before any use.
                let s = unsafe {
                    $sph(
                        $Sph {
                            momenta: mt,
                            out: core::ptr::null_mut(),
                        },
                        &mut d,
                    )
                };
                assert_eq!(s, 4);
            }
        }
    };
}

shapes_replay!(
    f64_exports,
    f64,
    f64::EPSILON,
    Triples64,
    ThrustArgs64,
    rm_hepspectral_thrust,
    ThrustUArgs64,
    rm_hepspectral_thrust_u,
    SphericityArgs64,
    rm_hepspectral_sphericity,
    SphericityUArgs64,
    rm_hepspectral_sphericity_u,
    LinearTensorArgs64,
    rm_hepspectral_linear_tensor,
    LinearTensorUArgs64,
    rm_hepspectral_linear_tensor_u,
    IsoLen64,
    rm_hepspectral_event_isotropy_work_len,
    Iso64,
    rm_hepspectral_event_isotropy
);
shapes_replay!(
    f32_exports,
    f32,
    f32::EPSILON,
    Triples32,
    ThrustArgs32,
    rm_hepspectral_thrust_f32,
    ThrustUArgs32,
    rm_hepspectral_thrust_u_f32,
    SphericityArgs32,
    rm_hepspectral_sphericity_f32,
    SphericityUArgs32,
    rm_hepspectral_sphericity_u_f32,
    LinearTensorArgs32,
    rm_hepspectral_linear_tensor_f32,
    LinearTensorUArgs32,
    rm_hepspectral_linear_tensor_u_f32,
    IsoLen32,
    rm_hepspectral_event_isotropy_work_len_f32,
    Iso32,
    rm_hepspectral_event_isotropy_f32
);
