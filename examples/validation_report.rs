//! The validation report: the crate against every fixture row, in `f64` and in `f32`.
//!
//! Run: `cargo run --example validation_report -- target/validation-report.json`. The first
//! argument is the path of the JSON file; without one the list goes to standard output.
//!
//! One record: `{"name":"<fixture function>","type":"f64|f32","rows":N,"error_rows":N,"worst":W}`.
//! `W` is the largest `abs(result - expected) / (eps * scale)` over the rows and the values,
//! where `eps` is the epsilon of the type and `scale` is the column `scale` of the row (1 when
//! it is empty). A row whose column `error` is not empty is counted in `error_rows` and not
//! replayed. The fixture replay tests check the error kind.

use ricemath_hep_spectral::{
    Float, InversionLimits, Langaus, RingMetric, beam_tune, compound_poisson,
    compound_poisson_panjer, compound_poisson_scratch_len, density_at, distribution_at,
    event_isotropy, event_isotropy_work_len, fox_wolfram, jet_image_filter, langaus_cdf,
    langaus_pdf, linear_tensor, optimal_filter, smear, smear_scratch_len, sphericity, thrust,
    transverse_momentum, wiener_deconvolve,
};
use std::io::Write;

type Res<V> = Result<V, Box<dyn core::error::Error>>;

/// The columns used from a row of `values.tsv`.
struct Row {
    args: Vec<&'static str>,
    error: &'static str,
    value: &'static str,
    scale: &'static str,
}

fn parse_row(line: &'static str, function: &str) -> Res<Option<Row>> {
    let mut columns = line.split('\t');
    if columns.next() != Some(function) {
        return Ok(None);
    }
    let mut column = || columns.next().ok_or("a short line in values.tsv");
    let row = Row {
        args: column()?.split(';').collect(),
        error: column()?,
        value: column()?,
        scale: column()?,
    };
    if (!row.error.is_empty() && !row.value.is_empty()) || row.scale.contains(';') {
        return Err("invalid columns in values.tsv".into());
    }
    Ok(Some(row))
}

fn rows(function: &str) -> Res<Vec<Row>> {
    let mut found = Vec::new();
    for line in include_str!("../tests/fixtures/values.tsv").lines().skip(2) {
        if let Some(row) = parse_row(line, function)? {
            found.push(row);
        }
    }
    if found.is_empty() {
        return Err(format!("no fixture rows for {function}").into());
    }
    Ok(found)
}

fn list<T: core::str::FromStr>(text: &str) -> Res<Vec<T>>
where
    T::Err: core::error::Error + 'static,
{
    Ok(text
        .split(',')
        .filter(|t| !t.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()?)
}

/// The count and the worst error of one fixture function in one type.
struct Acc {
    name: &'static str,
    rows: usize,
    error_rows: usize,
    worst: f64,
}

impl Acc {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            rows: 0,
            error_rows: 0,
            worst: 0.0,
        }
    }

    /// Compares the values of one row with the expected ones.
    fn check(&mut self, got: &[f64], want: &[f64], eps: f64, scale: f64) -> Res<()> {
        if got.len() != want.len() {
            return Err(format!(
                "{}: {} values, {} expected",
                self.name,
                got.len(),
                want.len()
            )
            .into());
        }
        for (g, w) in got.iter().zip(want) {
            let e = (g - w).abs() / (eps * scale);
            if !e.is_finite() {
                return Err(format!("{}: the error is not finite", self.name).into());
            }
            self.worst = self.worst.max(e);
        }
        Ok(())
    }

    fn json(&self, kind: &str) -> String {
        format!(
            "{{\"name\":\"{}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"worst\":{}}}",
            self.name, self.rows, self.error_rows, self.worst
        )
    }
}

fn arg(r: &Row, k: usize) -> Res<&'static str> {
    Ok(r.args
        .get(k)
        .copied()
        .ok_or("a fixture row has too few arguments")?)
}

fn num(r: &Row, k: usize) -> Res<f64> {
    Ok(arg(r, k)?.parse()?)
}

fn scale_of(r: &Row) -> Res<f64> {
    if r.scale.is_empty() {
        Ok(1.0)
    } else {
        Ok(r.scale.parse()?)
    }
}

fn floats<T: Float>(text: &str) -> Res<Vec<T>> {
    Ok(list::<f64>(text)?.into_iter().map(T::from_f64).collect())
}

fn all_floats<T: Float>(r: &Row) -> Res<Vec<Vec<T>>> {
    r.args.iter().map(|s| floats::<T>(s)).collect()
}

fn to_f64<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|x| x.to_f64()).collect()
}

/// The rows of one function of `values.tsv`, with the row count and the rows with an error.
fn each(name: &'static str, f: impl FnMut(&mut Acc, &Row) -> Res<()>) -> Res<Acc> {
    each_of(name, name, f)
}

/// Like `each`, for a report entry `name` that replays the rows of the fixture function `fixture`.
fn each_of(
    fixture: &str,
    name: &'static str,
    mut f: impl FnMut(&mut Acc, &Row) -> Res<()>,
) -> Res<Acc> {
    let mut acc = Acc::new(name);
    for r in rows(fixture)? {
        acc.rows += 1;
        if r.error.is_empty() {
            f(&mut acc, &r)?;
        } else {
            acc.error_rows += 1;
        }
    }
    Ok(acc)
}

fn langaus<T: Float>() -> Res<Acc> {
    each("langaus", |acc, r| {
        let x = T::from_f64(num(r, 0)?);
        let p = Langaus {
            location: T::ZERO,
            width: T::ONE,
            sigma: T::from_f64(num(r, 1)?),
        };
        let got = [langaus_pdf(x, p)?.to_f64(), langaus_cdf(x, p)?.to_f64()];
        acc.check(
            &got,
            &list::<f64>(r.value)?,
            T::EPSILON.to_f64(),
            scale_of(r)?,
        )
    })
}

fn phi<T: Float>(name: &str, t: T) -> (T, T) {
    let t = t.to_f64();
    let (re, im) = match name {
        "normal" => (libm::exp(-0.5 * t * t), 0.0),
        "cauchy" => (libm::exp(-t), 0.0),
        "laplace" => (1.0 / (1.0 + t * t), 0.0),
        _ => {
            let d = (1.0 + t * t).powi(3);
            ((1.0 - 3.0 * t * t) / d, (3.0 * t - t * t * t) / d)
        }
    };
    (T::from_f64(re), T::from_f64(im))
}

fn inversion<T: Float>() -> Res<Acc> {
    each("characteristic_inversion", |acc, r| {
        let name = arg(r, 0)?;
        let x = T::from_f64(num(r, 1)?);
        let tolerance = if name == "normal" || name == "cauchy" {
            1e-10
        } else {
            1e-7
        };
        let lim = InversionLimits {
            tolerance: T::from_f64(f64::max(tolerance, 16.0 * T::EPSILON.to_f64())),
            t_max: T::from_f64(1e8),
            max_panels: 200_000,
        };
        let d = density_at(|t| phi(name, t), x, &lim)?;
        let c = distribution_at(|t| phi(name, t), x, &lim)?;
        let got = [d.value.to_f64(), c.value.to_f64()];
        acc.check(
            &got,
            &list::<f64>(r.value)?,
            T::EPSILON.to_f64(),
            scale_of(r)?,
        )
    })
}

fn poisson<T: Float>() -> Res<Acc> {
    each("compound_poisson", |acc, r| {
        let mean = T::from_f64(num(r, 0)?);
        let single = floats::<T>(arg(r, 1)?)?;
        let want = list::<f64>(r.value)?;
        let mut out = vec![T::ZERO; want.len()];
        let mut scratch = vec![T::ZERO; compound_poisson_scratch_len(out.len(), single.len())?];
        compound_poisson(mean, &single, &mut out, &mut scratch)?;
        acc.check(&to_f64(&out), &want, T::EPSILON.to_f64(), scale_of(r)?)?;
        compound_poisson_panjer(mean, &single, &mut out)?;
        acc.check(&to_f64(&out), &want, T::EPSILON.to_f64(), scale_of(r)?)
    })
}

/// One value of `langaus` rows: `part` 0 is the density, 1 is the distribution function.
fn langaus_part<T: Float>(name: &'static str, part: usize) -> Res<Acc> {
    each_of("langaus", name, |acc, r| {
        let x = T::from_f64(num(r, 0)?);
        let p = Langaus {
            location: T::ZERO,
            width: T::ONE,
            sigma: T::from_f64(num(r, 1)?),
        };
        let got = if part == 0 {
            langaus_pdf(x, p)?
        } else {
            langaus_cdf(x, p)?
        };
        let want = list::<f64>(r.value)?;
        acc.check(
            &[got.to_f64()],
            want.get(part..=part).ok_or("a short langaus row")?,
            T::EPSILON.to_f64(),
            scale_of(r)?,
        )
    })
}

/// One value of `characteristic_inversion` rows: `part` 0 is the density, 1 the distribution.
fn inversion_part<T: Float>(name: &'static str, part: usize) -> Res<Acc> {
    each_of("characteristic_inversion", name, |acc, r| {
        let law = arg(r, 0)?;
        let x = T::from_f64(num(r, 1)?);
        let tolerance = if law == "normal" || law == "cauchy" {
            1e-10
        } else {
            1e-7
        };
        let lim = InversionLimits {
            tolerance: T::from_f64(f64::max(tolerance, 16.0 * T::EPSILON.to_f64())),
            t_max: T::from_f64(1e8),
            max_panels: 200_000,
        };
        let got = if part == 0 {
            density_at(|t| phi(law, t), x, &lim)?.value
        } else {
            distribution_at(|t| phi(law, t), x, &lim)?.value
        };
        let want = list::<f64>(r.value)?;
        acc.check(
            &[got.to_f64()],
            want.get(part..=part).ok_or("a short inversion row")?,
            T::EPSILON.to_f64(),
            scale_of(r)?,
        )
    })
}

fn panjer<T: Float>() -> Res<Acc> {
    each_of("compound_poisson", "compound_poisson_panjer", |acc, r| {
        let mean = T::from_f64(num(r, 0)?);
        let single = floats::<T>(arg(r, 1)?)?;
        let want = list::<f64>(r.value)?;
        let mut out = vec![T::ZERO; want.len()];
        compound_poisson_panjer(mean, &single, &mut out)?;
        acc.check(&to_f64(&out), &want, T::EPSILON.to_f64(), scale_of(r)?)
    })
}

fn fox<T: Float>() -> Res<Acc> {
    each("fox_wolfram", |acc, r| {
        let parts = list::<f64>(arg(r, 0)?)?;
        let momenta: Vec<[T; 3]> = parts
            .chunks_exact(3)
            .map(|p| [0, 1, 2].map(|i| T::from_f64(p.get(i).copied().unwrap_or(0.0))))
            .collect();
        let mut out = [T::ZERO; 7];
        fox_wolfram(&momenta, &mut out)?;
        acc.check(
            &to_f64(&out),
            &list::<f64>(r.value)?,
            T::EPSILON.to_f64(),
            scale_of(r)?,
        )
    })
}

fn jet_image<T: Float>() -> Res<Acc> {
    each("jet_image_filter", |acc, r| {
        let n = |k: usize| -> Res<usize> { Ok(arg(r, k)?.parse()?) };
        let (shape, ks) = ([n(0)?, n(1)?], [n(3)?, n(4)?]);
        let (image, kernel) = (floats::<T>(arg(r, 2)?)?, floats::<T>(arg(r, 5)?)?);
        let mut out = vec![T::ZERO; shape[0] * shape[1]];
        let mut scratch = vec![T::ZERO; shape[1]];
        jet_image_filter(&image, shape, &kernel, ks, &mut out, &mut scratch)?;
        acc.check(
            &to_f64(&out),
            &list::<f64>(r.value)?,
            T::EPSILON.to_f64(),
            scale_of(r)?,
        )
    })
}

fn optimal<T: Float>() -> Res<Acc> {
    each("optimal_filter", |acc, r| {
        let args = all_floats::<T>(r)?;
        let [pulse, derivative, cov] = args.as_slice() else {
            return Err("optimal_filter needs three arguments".into());
        };
        let n = pulse.len();
        let (mut a, mut b) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        optimal_filter(
            pulse,
            derivative,
            cov,
            &mut a,
            &mut b,
            &mut vec![T::ZERO; n * n + 2 * n],
        )?;
        a.extend(b);
        acc.check(
            &to_f64(&a),
            &list::<f64>(r.value)?,
            T::EPSILON.to_f64(),
            scale_of(r)?,
        )
    })
}

fn smearing<T: Float>() -> Res<Acc> {
    each("smear", |acc, r| {
        let (step, res) = (T::from_f64(num(r, 0)?), T::from_f64(num(r, 1)?));
        let density = floats::<T>(arg(r, 2)?)?;
        let mut out = vec![T::ZERO; density.len()];
        let mut scratch = vec![T::ZERO; smear_scratch_len(density.len(), step, res)?];
        smear(&density, step, res, &mut out, &mut scratch)?;
        acc.check(
            &to_f64(&out),
            &list::<f64>(r.value)?,
            T::EPSILON.to_f64(),
            scale_of(r)?,
        )
    })
}

fn transverse<T: Float>() -> Res<Acc> {
    each("transverse_momentum", |acc, r| {
        let q = T::from_f64(num(r, 1)?);
        let gauss = arg(r, 0)? == "gauss";
        let got = transverse_momentum(
            |b: T| {
                let b = b.to_f64();
                T::from_f64(if gauss {
                    libm::exp(-b * b / 2.0)
                } else {
                    1.0 / ((1.0 + b * b) * libm::sqrt(1.0 + b * b))
                })
            },
            q,
            T::from_f64(0.001),
            4096,
        )?;
        acc.check(
            &[got.value.to_f64()],
            &[r.value.parse()?],
            T::EPSILON.to_f64(),
            scale_of(r)?,
        )
    })
}

fn tune<T: Float>() -> Res<Acc> {
    each("beam_tune", |acc, r| {
        let n: u32 = arg(r, 0)?.parse()?;
        let (phase, want) = (num(r, 1)?, r.value.parse::<f64>()?);
        let x: Vec<T> = (0..n)
            .map(|j| {
                T::from_f64(libm::cos(
                    core::f64::consts::TAU * (want * f64::from(j) + phase),
                ))
            })
            .collect();
        let got = beam_tune(&x, &mut vec![T::ZERO; x.len()])?;
        acc.check(&[got.to_f64()], &[want], T::EPSILON.to_f64(), scale_of(r)?)
    })
}

fn wiener<T: Float>() -> Res<Acc> {
    each("wiener_deconvolve", |acc, r| {
        let args = all_floats::<T>(r)?;
        let [a, b, c, d] = args.as_slice() else {
            return Err("wiener_deconvolve needs four arguments".into());
        };
        let want = list::<f64>(r.value)?;
        let mut out = vec![T::ZERO; want.len()];
        wiener_deconvolve(a, b, c, d, &mut out, &mut vec![T::ZERO; 6 * want.len()])?;
        acc.check(&to_f64(&out), &want, T::EPSILON.to_f64(), scale_of(r)?)
    })
}

/// A row of `event_shapes.tsv`: the argument texts, the values and the scale.
type ShapeRow = (Vec<&'static str>, Vec<f64>, f64, &'static str);

fn shape_rows(function: &str) -> Res<Vec<ShapeRow>> {
    let mut found = Vec::new();
    for line in include_str!("../tests/fixtures/event_shapes.tsv")
        .lines()
        .skip(2)
    {
        let c: Vec<&'static str> = line.split('\t').collect();
        if c.first() == Some(&function) {
            let col = |k: usize| c.get(k).copied().ok_or("a short line in event_shapes.tsv");
            let value = col(3)?
                .split(',')
                .filter(|v| !v.is_empty())
                .map(str::parse)
                .collect::<Result<_, _>>()?;
            let scale = if col(4)?.is_empty() {
                1.0
            } else {
                col(4)?.parse()?
            };
            found.push((col(1)?.split(';').collect(), value, scale, col(2)?));
        }
    }
    Ok(found)
}

fn vectors<T: Float>(text: &str) -> Res<Vec<[T; 3]>> {
    let v = list::<f64>(text)?;
    Ok(v.chunks_exact(3)
        .map(|p| [0, 1, 2].map(|i| T::from_f64(p.get(i).copied().unwrap_or(0.0))))
        .collect())
}

fn shapes<T: Float>(name: &'static str) -> Res<Acc> {
    let mut acc = Acc::new(name);
    let eps = T::EPSILON.to_f64();
    let fixture = if name == "sphericity" || name == "linear_tensor" {
        "tensors"
    } else {
        name
    };
    for (args, mut want, scale, error) in shape_rows(fixture)? {
        acc.rows += 1;
        if !error.is_empty() {
            acc.error_rows += 1;
            continue;
        }
        let m = vectors::<T>(args.first().copied().ok_or("no momenta")?)?;
        let got: Vec<f64> = match name {
            "thrust" => {
                let t = thrust(&m)?;
                vec![t.thrust.to_f64(), t.major.to_f64(), t.minor.to_f64()]
            }
            "tensors" => {
                let (s, l) = (sphericity(&m)?, linear_tensor(&m)?);
                let mut v = vec![
                    s.sphericity.to_f64(),
                    s.aplanarity.to_f64(),
                    l.c.to_f64(),
                    l.d.to_f64(),
                ];
                v.extend(s.eigenvalues.iter().map(|e| e.to_f64()));
                v.extend(l.eigenvalues.iter().map(|e| e.to_f64()));
                v
            }
            "sphericity" => {
                let s = sphericity(&m)?;
                let mut v = vec![s.sphericity.to_f64(), s.aplanarity.to_f64()];
                v.extend(s.eigenvalues.iter().map(|e| e.to_f64()));
                want = [0, 1, 4, 5, 6]
                    .iter()
                    .map(|&k| want.get(k).copied().ok_or("a short tensors row"))
                    .collect::<Result<_, _>>()?;
                v
            }
            "linear_tensor" => {
                let l = linear_tensor(&m)?;
                let mut v = vec![l.c.to_f64(), l.d.to_f64()];
                v.extend(l.eigenvalues.iter().map(|e| e.to_f64()));
                want = [2, 3, 7, 8, 9]
                    .iter()
                    .map(|&k| want.get(k).copied().ok_or("a short tensors row"))
                    .collect::<Result<_, _>>()?;
                v
            }
            _ => {
                let ring = args.get(1).ok_or("no ring")?.parse()?;
                let mut work = vec![T::ZERO; event_isotropy_work_len(m.len())];
                vec![event_isotropy(&m, ring, RingMetric::default(), &mut work)?.to_f64()]
            }
        };
        acc.check(&got, &want, eps, scale)?;
    }
    Ok(acc)
}

fn records<T: Float>(kind: &str) -> Res<Vec<String>> {
    let all = [
        tune::<T>()?,
        inversion::<T>()?,
        poisson::<T>()?,
        fox::<T>()?,
        jet_image::<T>()?,
        langaus::<T>()?,
        optimal::<T>()?,
        smearing::<T>()?,
        transverse::<T>()?,
        wiener::<T>()?,
        shapes::<T>("thrust")?,
        shapes::<T>("tensors")?,
        shapes::<T>("event_isotropy")?,
        langaus_part::<T>("langaus_pdf", 0)?,
        langaus_part::<T>("langaus_cdf", 1)?,
        inversion_part::<T>("density_at", 0)?,
        inversion_part::<T>("distribution_at", 1)?,
        panjer::<T>()?,
        shapes::<T>("sphericity")?,
        shapes::<T>("linear_tensor")?,
    ];
    Ok(all.iter().map(|a| a.json(kind)).collect())
}

fn main() -> Res<()> {
    let mut list = records::<f64>("f64")?;
    list.extend(records::<f32>("f32")?);
    let text = format!("[\n{}\n]\n", list.join(",\n"));
    match std::env::args().nth(1) {
        Some(path) => std::fs::write(path, text)?,
        None => std::io::stdout().lock().write_all(text.as_bytes())?,
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_columns_are_checked() -> Res<()> {
        let row =
            parse_row("sample\tx;y\t\tvalue\tscale", "sample")?.ok_or("missing sample row")?;
        assert_eq!(row.args, ["x", "y"]);
        assert_eq!((row.error, row.value, row.scale), ("", "value", "scale"));
        assert!(parse_row("sample\tx", "sample").is_err());
        assert!(parse_row("sample\tx\terror\tvalue\t", "sample").is_err());
        assert!(parse_row("sample\tx\t\tvalue\tbad;scale", "sample").is_err());
        assert!(parse_row("other\tx", "sample")?.is_none());
        Ok(())
    }

    #[test]
    fn lists_preserve_bits_and_return_parse_errors() -> Res<()> {
        let got: Vec<u64> = list::<f64>("1.5,,-0,2")?
            .into_iter()
            .map(f64::to_bits)
            .collect();
        assert_eq!(got, [1.5_f64, -0.0, 2.0].map(f64::to_bits));
        assert!(list::<f64>("")?.is_empty());
        assert!(list::<f64>("not a number").is_err());
        Ok(())
    }

    #[test]
    fn fixture_selection_requires_a_known_function() -> Res<()> {
        assert!(!rows("langaus")?.is_empty());
        assert!(rows("unknown fixture function").is_err());
        Ok(())
    }
}
