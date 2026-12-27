//! Thrust, sphericity, the linear tensor and the ring isotropy against the fixtures of
//! `tools/oracle/gen_event_shapes.py` and against the exact properties of each shape.

use ricemath_hep_spectral::{
    Error, Float, RingMetric, event_isotropy, event_isotropy_work_len, linear_tensor,
    linear_tensor_u, sphericity, sphericity_u, thrust, thrust_u,
};

/// The error kind used by the fixture rows.
#[cfg(test)]
fn error_kind(error: &Error) -> String {
    match error {
        Error::InvalidInput { name, .. } => format!("invalid_input:{name}"),
        Error::Length { name, .. } => format!("length:{name}"),
        other => panic!("unexpected error: {other:?}"),
    }
}

/// The rows of one function: the argument texts and the value list.
#[cfg(test)]
fn rows(function: &str) -> Vec<(Vec<&'static str>, Vec<f64>, &'static str)> {
    let text = include_str!("fixtures/event_shapes.tsv");
    let mut found = Vec::new();
    for line in text.lines().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        if c[0] == function {
            let value = c[3]
                .split(',')
                .filter(|v| !v.is_empty())
                .map(|v| v.parse().unwrap())
                .collect();
            found.push((c[1].split(';').collect(), value, c[2]));
        }
    }
    assert!(found.len() >= 2, "no fixture rows for {function}");
    found
}

#[cfg(test)]
fn vectors<T: Float>(text: &str) -> Vec<[T; 3]> {
    let v: Vec<f64> = text.split(',').map(|t| t.parse().unwrap()).collect();
    v.chunks(3)
        .map(|p| [0, 1, 2].map(|i| T::from_f64(p[i])))
        .collect()
}

#[cfg(test)]
fn near<T: Float>(got: T, want: f64, scale: f64) {
    let limit = scale * 256.0 * T::EPSILON.to_f64();
    assert!((got.to_f64() - want).abs() <= limit, "{got} {want}");
}

#[cfg(test)]
fn replay<T: Float>() {
    for (args, v, error) in rows("thrust") {
        let got = thrust(&vectors::<T>(args[0]));
        if !error.is_empty() {
            assert_eq!(error_kind(&got.unwrap_err()), error);
            continue;
        }
        let t = got.unwrap();
        near(t.thrust, v[0], 1.0);
        near(t.major, v[1], 1.0);
        near(t.minor, v[2], 1.0);
    }
    for (args, v, error) in rows("tensors") {
        let m = vectors::<T>(args[0]);
        if !error.is_empty() {
            assert_eq!(error_kind(&sphericity(&m).unwrap_err()), error);
            assert_eq!(error_kind(&linear_tensor(&m).unwrap_err()), error);
            continue;
        }
        let s = sphericity(&m).unwrap();
        let l = linear_tensor(&m).unwrap();
        near(s.sphericity, v[0], 1.0);
        near(s.aplanarity, v[1], 1.0);
        near(l.c, v[2], 1.0);
        near(l.d, v[3], 1.0);
        for k in 0..3 {
            near(s.eigenvalues[k], v[4 + k], 1.0);
            near(l.eigenvalues[k], v[7 + k], 1.0);
        }
    }
    for (args, v, error) in rows("event_isotropy") {
        let m = vectors::<T>(args[0]);
        let mut work = vec![T::ZERO; event_isotropy_work_len(m.len())];
        let ring = args[1].parse().unwrap();
        let got = event_isotropy(&m, ring, RingMetric::default(), &mut work);
        if !error.is_empty() {
            assert_eq!(error_kind(&got.unwrap_err()), error);
            continue;
        }
        let d = got.unwrap();
        near(d, v[0], 4.0);
    }
}

#[test]
fn replays_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn two_opposite_particles() {
    let m = [[0.0_f64, 0.0, 45.0], [0.0, 0.0, -45.0]];
    let t = thrust(&m).unwrap();
    assert_eq!((t.thrust, t.major, t.minor), (1.0, 0.0, 0.0));
    assert_eq!(sphericity(&m).unwrap().sphericity, 0.0);
    let (l, d) = (linear_tensor(&m).unwrap(), [[0.0; 3]; 2]);
    assert_eq!((l.c, l.d), (0.0, 0.0));
    assert_eq!(thrust_u(&m, &d).unwrap().1, 0.0);
    assert!((t.axis[2].abs() - 1.0).abs() < 1e-15);
}

#[test]
fn even_spread_is_round() {
    let n = 24;
    let golden = core::f64::consts::PI * (3.0 - 5.0_f64.sqrt());
    let m: Vec<[f64; 3]> = (0..n)
        .map(|i| {
            let z = 1.0 - (2.0 * f64::from(i) + 1.0) / f64::from(n);
            let r = (1.0 - z * z).sqrt();
            let a = golden * f64::from(i);
            [r * a.cos(), r * a.sin(), z]
        })
        .collect();
    let t = thrust(&m).unwrap();
    assert!(t.thrust > 0.5 && t.thrust < 0.56, "{}", t.thrust);
    assert!(sphericity(&m).unwrap().sphericity > 0.97);
    assert!(linear_tensor(&m).unwrap().c > 0.95);
}

#[test]
fn rotation_changes_no_value() {
    let (c, s) = (0.6, 0.8);
    // A rotation about x, then about z, with the cosine 0.6 and the sine 0.8.
    let turn = |[x, y, z]: [f64; 3]| {
        let (y, z) = (c * y - s * z, s * y + c * z);
        [c * x - s * y, s * x + c * y, z]
    };
    for (args, _, _) in rows("thrust").into_iter().filter(|r| r.2.is_empty()) {
        let m = vectors::<f64>(args[0]);
        let r: Vec<[f64; 3]> = m.iter().map(|&p| turn(p)).collect();
        let (a, b) = (thrust(&m).unwrap(), thrust(&r).unwrap());
        assert!((a.thrust - b.thrust).abs() < 1e-12);
        assert!((a.major - b.major).abs() < 1e-12);
        assert!((a.minor - b.minor).abs() < 1e-12);
        let (a, b) = (sphericity(&m).unwrap(), sphericity(&r).unwrap());
        assert!((a.sphericity - b.sphericity).abs() < 1e-12);
        assert!((a.aplanarity - b.aplanarity).abs() < 1e-12);
        let (a, b) = (linear_tensor(&m).unwrap(), linear_tensor(&r).unwrap());
        assert!((a.c - b.c).abs() < 1e-12 && (a.d - b.d).abs() < 1e-12);
    }
}

#[test]
fn isotropy_rotates_with_the_ring() {
    let m = [[10.0, 0.0, 0.0], [-10.0, 0.0, 0.0]];
    let mut work = [0.0; 4];
    let d = event_isotropy(&m, 4, RingMetric::Arc, &mut work).unwrap();
    assert!((d - core::f64::consts::PI / 4.0).abs() < 1e-12, "{d}");
    // Eight particles on the ring points: distance 0. The z part is not used.
    let even: Vec<[f64; 3]> = (0..8)
        .map(|k| {
            let a = core::f64::consts::TAU * f64::from(k) / 8.0;
            [3.0 * a.cos(), 3.0 * a.sin(), 100.0]
        })
        .collect();
    let mut work = [0.0; 16];
    let d = event_isotropy(&even, 8, RingMetric::Arc, &mut work).unwrap();
    assert!(d < 1e-12, "{d}");
}

/// The standard uncertainty of a shape by a central difference of one component at a time.
#[cfg(test)]
fn numeric(m: &[[f64; 3]], sd: &[[f64; 3]], f: impl Fn(&[[f64; 3]]) -> f64) -> f64 {
    let mut variance = 0.0;
    for i in 0..m.len() {
        for k in 0..3 {
            let h = 1e-6;
            let (mut up, mut down) = (m.to_vec(), m.to_vec());
            up[i][k] += h;
            down[i][k] -= h;
            let slope = (f(&up) - f(&down)) / (2.0 * h);
            variance += (slope * sd[i][k]).powi(2);
        }
    }
    variance.sqrt()
}

#[test]
fn uncertainties_follow_the_first_derivative() {
    let m = vectors::<f64>("-18.9375,13.5,13.5,-4.0,7.25,-3.5,6.0,-9.0,11.5,2.5,1.25,-8.0");
    let sd: Vec<[f64; 3]> = m.iter().map(|p| p.map(|x| 0.01 * x.abs() + 0.02)).collect();
    let (t, st) = thrust_u(&m, &sd).unwrap();
    assert_eq!(t, thrust(&m).unwrap());
    let want = numeric(&m, &sd, |p| thrust(p).unwrap().thrust);
    assert!((st - want).abs() < 1e-7 * want.max(1.0), "{st} {want}");
    let (s, ss) = sphericity_u(&m, &sd).unwrap();
    assert_eq!(s, sphericity(&m).unwrap());
    let w0 = numeric(&m, &sd, |p| sphericity(p).unwrap().sphericity);
    let w1 = numeric(&m, &sd, |p| sphericity(p).unwrap().aplanarity);
    assert!(
        (ss[0] - w0).abs() < 1e-7 && (ss[1] - w1).abs() < 1e-7,
        "{ss:?} {w0} {w1}"
    );
    let (l, sl) = linear_tensor_u(&m, &sd).unwrap();
    assert_eq!(l, linear_tensor(&m).unwrap());
    let w0 = numeric(&m, &sd, |p| linear_tensor(p).unwrap().c);
    let w1 = numeric(&m, &sd, |p| linear_tensor(p).unwrap().d);
    assert!(
        (sl[0] - w0).abs() < 1e-7 && (sl[1] - w1).abs() < 1e-7,
        "{sl:?} {w0} {w1}"
    );
    let zero = vec![[0.0; 3]; m.len()];
    assert_eq!(sphericity_u(&m, &zero).unwrap().1, [0.0, 0.0]);
    assert_eq!(linear_tensor_u(&m, &zero).unwrap().1, [0.0, 0.0]);
}

#[test]
fn input_rules() {
    let some = [[1.0, 2.0, 3.0], [-1.0, 0.5, 0.0]];
    let zero = [[0.0; 3]; 2];
    let nan = [[f64::NAN, 0.0, 0.0]];
    let none: [[f64; 3]; 0] = [];
    let mut work = [0.0; 8];
    for bad in [&none[..], &zero[..], &nan[..]] {
        assert!(thrust(bad).is_err());
        assert!(thrust_u(bad, &vec![[0.0; 3]; bad.len()]).is_err());
        assert!(sphericity(bad).is_err());
        assert!(linear_tensor(bad).is_err());
        assert!(event_isotropy(bad, 4, RingMetric::Arc, &mut work).is_err());
    }
    // More than 24 particles for the exact thrust search.
    let many = vec![[1.0, 2.0, 3.0]; 25];
    assert!(thrust(&many).is_err());
    assert!(thrust(&many[..24]).is_ok());
    // std_dev: wrong length, negative, not finite.
    assert!(matches!(
        thrust_u(&some, &[[0.0; 3]]),
        Err(Error::Length { .. })
    ));
    let negative = [[0.0, -1.0, 0.0], [0.0; 3]];
    assert!(sphericity_u(&some, &negative).is_err());
    let infinite = [[f64::INFINITY, 0.0, 0.0], [0.0; 3]];
    assert!(linear_tensor_u(&some, &infinite).is_err());
    // ring_points and work.
    for ring in [0, 65537] {
        assert!(event_isotropy(&some, ring, RingMetric::Arc, &mut work).is_err());
    }
    assert!(event_isotropy(&some, 65536, RingMetric::Arc, &mut work).is_ok());
    let mut short = [0.0; 3];
    assert!(matches!(
        event_isotropy(&some, 4, RingMetric::Arc, &mut short),
        Err(Error::Length { .. })
    ));
    // Only longitudinal momentum: no transverse momentum.
    let beam = [[0.0, 0.0, 5.0]];
    assert!(event_isotropy(&beam, 4, RingMetric::Arc, &mut work).is_err());
}
