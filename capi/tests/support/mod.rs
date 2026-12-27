//! Fixture inputs shared by the C boundary tests.
use ricemath_hep_spectral::Float;

#[derive(Debug)]
pub(super) struct Case<T> {
    pub(super) data: Vec<T>,
    pub(super) second: Vec<T>,
    pub(super) third: Vec<T>,
    pub(super) fourth: Vec<T>,
    pub(super) momenta: Vec<[T; 3]>,
    pub(super) shape: [usize; 2],
    pub(super) kernel_shape: [usize; 2],
    pub(super) a: T,
    pub(super) b: T,
    pub(super) n: usize,
    pub(super) context: *mut core::ffi::c_void,
}

#[cfg(test)]
fn list<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .filter(|s| !s.is_empty())
        .map(|s| T::from_f64(s.parse().unwrap()))
        .collect()
}

#[cfg(test)]
pub(super) fn cases<T: Float>(family: &str) -> Vec<Case<T>> {
    include_str!("../../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
        .filter_map(|line| {
            let columns: Vec<_> = line.split('\t').collect();
            if columns[0] != family || !columns[2].is_empty() {
                return None;
            }
            let args: Vec<_> = columns[1].split(';').collect();
            let mut case = Case {
                data: vec![],
                second: vec![],
                third: vec![],
                fourth: vec![],
                momenta: vec![],
                shape: [0; 2],
                kernel_shape: [0; 2],
                a: T::ZERO,
                b: T::ZERO,
                n: 0,
                context: core::ptr::null_mut(),
            };
            fill(&mut case, family, &args, &columns);
            Some(case)
        })
        .collect()
}

#[cfg(test)]
pub(super) fn phi<T: Float>(t: T, context: *mut core::ffi::c_void) -> (T, T) {
    let t = t.to_f64();
    let (re, im) = match context.addr() {
        0 => (Float::exp(-0.5 * t * t), 0.0),
        1 => (Float::exp(-t), 0.0),
        2 => (1.0 / (1.0 + t * t), 0.0),
        _ => {
            let d = (1.0 + t * t).powi(3);
            ((1.0 - 3.0 * t * t) / d, (3.0 * t - t * t * t) / d)
        }
    };
    (T::from_f64(re), T::from_f64(im))
}

#[cfg(test)]
pub(super) fn integrand<T: Float>(t: T, context: *mut core::ffi::c_void) -> T {
    let t = t.to_f64();
    T::from_f64(if context.is_null() {
        Float::exp(-t * t / 2.0)
    } else {
        Float::exp(-t)
    })
}

#[cfg(test)]
fn fill<T: Float>(case: &mut Case<T>, family: &str, args: &[&str], columns: &[&str]) {
    let number = |i: usize| T::from_f64(args[i].parse().unwrap());
    match family {
        "fox_wolfram" => {
            let flat = list::<T>(args[0]);
            case.momenta = flat.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
            case.n = columns[3].split(',').count();
        }
        "smear" => {
            case.a = number(0);
            case.b = number(1);
            case.data = list(args[2]);
            case.n = case.data.len();
        }
        "langaus" => {
            case.a = number(0);
            case.b = number(1);
        }
        "compound_poisson" => {
            case.a = number(0);
            case.data = list(args[1]);
            case.n = columns[3].split(',').count();
        }
        "characteristic_inversion" | "transverse_momentum" => {
            case.a = number(1);
            let code = match args[0] {
                "normal" | "gauss" => 0,
                "cauchy" | "exp" => 1,
                "laplace" => 2,
                _ => 3,
            };
            case.context = core::ptr::without_provenance_mut(code);
        }
        "wiener_deconvolve" => {
            case.data = list(args[0]);
            case.second = list(args[1]);
            case.third = list(args[2]);
            case.fourth = list(args[3]);
            case.n = case.data.len();
        }
        "optimal_filter" => {
            case.data = list(args[0]);
            case.second = list(args[1]);
            case.third = list(args[2]);
            case.n = case.data.len();
        }
        "jet_image_filter" => {
            case.shape = [args[0].parse().unwrap(), args[1].parse().unwrap()];
            case.data = list(args[2]);
            case.kernel_shape = [args[3].parse().unwrap(), args[4].parse().unwrap()];
            case.second = list(args[5]);
            case.n = case.data.len();
        }
        "beam_tune" => {
            let n: u32 = args[0].parse().unwrap();
            let phase: f64 = args[1].parse().unwrap();
            let tune: f64 = columns[3].parse().unwrap();
            case.data = (0..n)
                .map(|j| {
                    T::from_f64(Float::cos(
                        core::f64::consts::TAU * (tune * f64::from(j) + phase),
                    ))
                })
                .collect();
            case.n = case.data.len();
        }
        _ => panic!("unknown family"),
    }
}

use ricemath_hep_spectral_capi::*;
#[cfg(test)]
pub(super) fn input64(data: &[f64]) -> Input64 {
    Input64 {
        data: data.as_ptr(),
        len: data.len(),
    }
}
#[cfg(test)]
pub(super) fn triples64(data: &[[f64; 3]]) -> Triples64 {
    Triples64 {
        data: data.as_ptr(),
        len: data.len(),
    }
}
#[cfg(test)]
pub(super) fn output64(data: &mut [f64], staging: &mut [f64]) -> Output64 {
    assert_eq!(data.len(), staging.len());
    Output64 {
        data: data.as_mut_ptr(),
        staging: staging.as_mut_ptr(),
        len: data.len(),
    }
}
#[cfg(test)]
pub(super) fn bits64(actual: &[f64], expected: &[f64]) {
    assert_eq!(
        actual.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        expected.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
    );
}
#[cfg(test)]
pub(super) fn input32(data: &[f32]) -> Input32 {
    Input32 {
        data: data.as_ptr(),
        len: data.len(),
    }
}
#[cfg(test)]
pub(super) fn triples32(data: &[[f32; 3]]) -> Triples32 {
    Triples32 {
        data: data.as_ptr(),
        len: data.len(),
    }
}
#[cfg(test)]
pub(super) fn output32(data: &mut [f32], staging: &mut [f32]) -> Output32 {
    assert_eq!(data.len(), staging.len());
    Output32 {
        data: data.as_mut_ptr(),
        staging: staging.as_mut_ptr(),
        len: data.len(),
    }
}
#[cfg(test)]
pub(super) fn bits32(actual: &[f32], expected: &[f32]) {
    assert_eq!(
        actual.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        expected.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
    );
}
#[cfg(test)]
pub(super) fn detail() -> Detail {
    Detail {
        kind: 0,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    }
}
