//! Prints the result bits of the Rust core for every row of `tests/fixtures/values.tsv`.
//!
//! Run from the repository root:
//! `cargo run --offline --locked --quiet -p ricemath-hep-spectral-wasm --example fixture_results`
//!
//! Format. Each line has fields that a tab separates.
//!
//! ```text
//! R <type> <function number> <name>:<case> <arguments> <results> <status> <detail>
//! END <number of R lines>
//! ```
//!
//! - type: `f64`, `f32`, or `text` (a function with text or integers only). The fixtures use `f64`.
//! - function number: the position of the function name in the sorted list of the names in the
//!   fixture file, from 0.
//! - name and case: the function name, a colon, and the line number of the fixture row (1 is the
//!   first line of the file). The fixture file has no case names.
//! - arguments and results: lists that commas separate. A floating-point number is its bits as 16
//!   (f64) or 8 (f32) hexadecimal digits. An integer is `i` and its decimal digits. A text is `t`
//!   and its UTF-8 bytes as hexadecimal digits. A complex number is two numbers. A slice argument
//!   is `n` and its length, then its elements. An empty list is `-`.
//! - status: the C status number. 0 is success.
//! - detail: the content of the argument-name field of the C error detail, or `-` when the
//!   status is 0.
//!
//! The program checks each result against the fixture value at the tolerance of the Rust tests.
//! It ends with a failure status when one result does not agree.

use ricemath_hep_spectral::{
    Error, InversionLimits, Langaus, beam_tune, compound_poisson, compound_poisson_panjer,
    compound_poisson_scratch_len, density_at, distribution_at, fox_wolfram, jet_image_filter,
    langaus_cdf, langaus_pdf, optimal_filter, smear, smear_scratch_len, transverse_momentum,
    wiener_deconvolve,
};
use std::io::Write;
use std::process::ExitCode;

const FIXTURES: &str = include_str!("../../tests/fixtures/values.tsv");

/// Fixture rows that no public Rust function can run: the exact name and the reason.
pub(crate) const EXCEPTIONS: [(&str, &str); 4] = [
    ("langaus:81", "error row: it has no value to run"),
    ("compound_poisson:82", "error row: it has no value to run"),
    ("smear:83", "error row: it has no value to run"),
    ("wiener_deconvolve:84", "error row: it has no value to run"),
];

const EPS: f64 = f64::EPSILON;

/// The text of the results file and the rows that did not agree.
#[derive(Debug)]
pub(crate) struct Report {
    pub(crate) text: String,
    pub(crate) failures: Vec<String>,
}

/// A problem of one row.
#[derive(Debug)]
enum Fail {
    Fixture(String),
    Core(Error),
}

impl From<Error> for Fail {
    fn from(error: Error) -> Self {
        Self::Core(error)
    }
}

impl From<core::num::ParseFloatError> for Fail {
    fn from(error: core::num::ParseFloatError) -> Self {
        Self::Fixture(error.to_string())
    }
}

impl From<core::num::ParseIntError> for Fail {
    fn from(error: core::num::ParseIntError) -> Self {
        Self::Fixture(error.to_string())
    }
}

/// What a function gave for one row.
struct Done {
    args: Vec<String>,
    got: Vec<f64>,
    limit: f64,
}

fn missing(what: &str) -> Fail {
    Fail::Fixture(format!("missing {what}"))
}

fn arg<'a>(args: &[&'a str], k: usize) -> Result<&'a str, Fail> {
    args.get(k).copied().ok_or_else(|| missing("argument"))
}

fn num(args: &[&str], k: usize) -> Result<f64, Fail> {
    Ok(arg(args, k)?.parse::<f64>()?)
}

fn count(args: &[&str], k: usize) -> Result<usize, Fail> {
    Ok(arg(args, k)?.parse::<usize>()?)
}

fn floats(text: &str) -> Result<Vec<f64>, Fail> {
    let mut out = Vec::new();
    for item in text.split(',').filter(|t| !t.is_empty()) {
        out.push(item.parse::<f64>()?);
    }
    Ok(out)
}

fn list(args: &[&str], k: usize) -> Result<Vec<f64>, Fail> {
    floats(arg(args, k)?)
}

fn hex(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn int(n: usize) -> String {
    format!("i{n}")
}

fn text(s: &str) -> String {
    let digits: Vec<String> = s.bytes().map(|b| format!("{b:02x}")).collect();
    format!("t{}", digits.concat())
}

fn slice(out: &mut Vec<String>, values: &[f64]) {
    out.push(format!("n{}", values.len()));
    out.extend(values.iter().map(|v| hex(*v)));
}

fn slices(lists: &[Vec<f64>]) -> Vec<String> {
    let mut args = Vec::new();
    for l in lists {
        slice(&mut args, l);
    }
    args
}

fn triples(values: &[f64]) -> Result<Vec<[f64; 3]>, Fail> {
    values
        .chunks_exact(3)
        .map(|c| <[f64; 3]>::try_from(c).map_err(|_| missing("triple")))
        .collect()
}

/// The characteristic function of a law, as (real, imaginary).
fn phi(name: &str, t: f64) -> (f64, f64) {
    match name {
        "normal" => ((-0.5 * t * t).exp(), 0.0),
        "cauchy" => ((-t).exp(), 0.0),
        "laplace" => (1.0 / (1.0 + t * t), 0.0),
        _ => {
            let d = (1.0 + t * t).powi(3);
            ((1.0 - 3.0 * t * t) / d, (3.0 * t - t * t * t) / d)
        }
    }
}

fn run_fox_wolfram(a: &[&str]) -> Result<Done, Fail> {
    let p = list(a, 0)?;
    let mut out = [0.0_f64; 7];
    fox_wolfram(&triples(&p)?, &mut out)?;
    Ok(Done {
        args: slices(&[p]),
        got: out.to_vec(),
        limit: 64.0 * EPS,
    })
}

fn run_smear(a: &[&str], scale: f64) -> Result<Done, Fail> {
    let (step, res, density) = (num(a, 0)?, num(a, 1)?, list(a, 2)?);
    let mut out = vec![0.0; density.len()];
    let mut work = vec![0.0; smear_scratch_len(density.len(), step, res)?];
    smear(&density, step, res, &mut out, &mut work)?;
    let mut args = vec![hex(step), hex(res)];
    slice(&mut args, &density);
    Ok(Done {
        args,
        got: out,
        limit: 256.0 * EPS * scale,
    })
}

fn run_langaus(a: &[&str], scale: f64) -> Result<Done, Fail> {
    let (x, sigma) = (num(a, 0)?, num(a, 1)?);
    let p = Langaus {
        location: 0.0,
        width: 1.0,
        sigma,
    };
    let got = vec![langaus_pdf(x, p)?, langaus_cdf(x, p)?];
    Ok(Done {
        args: vec![hex(x), hex(sigma)],
        got,
        limit: 256.0 * EPS * scale,
    })
}

fn run_compound_poisson(a: &[&str], len: usize, scale: f64) -> Result<Done, Fail> {
    let (mean, single) = (num(a, 0)?, list(a, 1)?);
    let mut out = vec![0.0; len];
    let mut work = vec![0.0; compound_poisson_scratch_len(len, single.len())?];
    compound_poisson(mean, &single, &mut out, &mut work)?;
    // The recursion must agree too: the Rust tests check both.
    let mut other = vec![0.0; len];
    compound_poisson_panjer(mean, &single, &mut other)?;
    let limit = 256.0 * EPS * scale;
    if out
        .iter()
        .zip(&other)
        .any(|(g, w)| (g - w).abs() > 2.0 * limit)
    {
        return Err(Fail::Fixture("fft and recursion differ".to_owned()));
    }
    let mut args = vec![hex(mean)];
    slice(&mut args, &single);
    args.push(int(len));
    Ok(Done {
        args,
        got: out,
        limit,
    })
}

fn run_inversion(a: &[&str], scale: f64) -> Result<Done, Fail> {
    let (name, x) = (arg(a, 0)?, num(a, 1)?);
    let tolerance = if name == "normal" || name == "cauchy" {
        1e-10
    } else {
        1e-7
    };
    let limits = InversionLimits {
        tolerance,
        t_max: 1e8,
        max_panels: 200_000,
    };
    let d = density_at(|t| phi(name, t), x, &limits)?;
    let c = distribution_at(|t| phi(name, t), x, &limits)?;
    Ok(Done {
        args: vec![text(name), hex(x)],
        got: vec![d.value, c.value, d.error, c.error],
        limit: tolerance.max(256.0 * EPS) * scale,
    })
}

fn run_wiener(a: &[&str], scale: f64) -> Result<Done, Fail> {
    let lists = [list(a, 0)?, list(a, 1)?, list(a, 2)?, list(a, 3)?];
    let [data, response, noise, signal] = &lists;
    let mut out = vec![0.0; data.len()];
    let mut work = vec![0.0; 6 * data.len()];
    wiener_deconvolve(data, response, noise, signal, &mut out, &mut work)?;
    Ok(Done {
        args: slices(&lists),
        got: out,
        limit: 256.0 * EPS * scale,
    })
}

fn run_optimal_filter(a: &[&str], scale: f64) -> Result<Done, Fail> {
    let lists = [list(a, 0)?, list(a, 1)?, list(a, 2)?];
    let [pulse, slope, cov] = &lists;
    let n = pulse.len();
    let (mut wa, mut wt) = (vec![0.0; n], vec![0.0; n]);
    let mut work = vec![0.0; n * n + 2 * n];
    let (va, vt) = optimal_filter(pulse, slope, cov, &mut wa, &mut wt, &mut work)?;
    // The weights come first, then the two variances.
    wa.extend(wt);
    wa.extend([va, vt]);
    Ok(Done {
        args: slices(&lists),
        got: wa,
        limit: 512.0 * EPS * scale,
    })
}

fn run_jet(a: &[&str], scale: f64) -> Result<Done, Fail> {
    let shape = [count(a, 0)?, count(a, 1)?];
    let kshape = [count(a, 3)?, count(a, 4)?];
    let (image, kernel) = (list(a, 2)?, list(a, 5)?);
    let mut out = vec![0.0; shape[0] * shape[1]];
    let mut work = vec![0.0; shape[1]];
    jet_image_filter(&image, shape, &kernel, kshape, &mut out, &mut work)?;
    let mut args = vec![int(shape[0]), int(shape[1])];
    slice(&mut args, &image);
    args.extend([int(kshape[0]), int(kshape[1])]);
    slice(&mut args, &kernel);
    Ok(Done {
        args,
        got: out,
        limit: 64.0 * EPS * scale,
    })
}

fn run_transverse(a: &[&str], scale: f64) -> Result<Done, Fail> {
    let (kind, q) = (arg(a, 0)?, num(a, 1)?);
    let gauss = kind == "gauss";
    let f = |b: f64| {
        if gauss {
            (-b * b / 2.0).exp()
        } else {
            1.0 / ((1.0 + b * b) * (1.0 + b * b).sqrt())
        }
    };
    let r = transverse_momentum(f, q, 0.001, 4096)?;
    Ok(Done {
        args: vec![text(kind), hex(q)],
        got: vec![r.value, r.error],
        limit: (512.0 * EPS).max(1e-10) * scale,
    })
}

/// The tune of a cosine signal. The fixture value is the true tune.
fn run_beam_tune(a: &[&str], tune: f64, scale: f64) -> Result<Done, Fail> {
    let (n, phase) = (count(a, 0)?, num(a, 1)?);
    let turns: Vec<f64> = (0..n)
        .map(|j| {
            let j = u32::try_from(j).unwrap_or(u32::MAX);
            (core::f64::consts::TAU * (tune * f64::from(j) + phase)).cos()
        })
        .collect();
    let mut work = vec![0.0; n];
    let got = beam_tune(&turns, &mut work)?;
    Ok(Done {
        args: vec![int(n), hex(phase), hex(tune)],
        got: vec![got],
        limit: (32.0 * EPS).max(1e-6) * scale,
    })
}

/// Runs the public function of one row. `want` is the fixture value.
fn run(function: &str, a: &[&str], want: &[f64], scale: f64) -> Result<Done, Fail> {
    let first = want.first().copied().ok_or_else(|| missing("value"))?;
    match function {
        "fox_wolfram" => run_fox_wolfram(a),
        "smear" => run_smear(a, scale),
        "langaus" => run_langaus(a, scale),
        "compound_poisson" => run_compound_poisson(a, want.len(), scale),
        "characteristic_inversion" => run_inversion(a, scale),
        "wiener_deconvolve" => run_wiener(a, scale),
        "optimal_filter" => run_optimal_filter(a, scale),
        "jet_image_filter" => run_jet(a, scale),
        "transverse_momentum" => run_transverse(a, scale),
        "beam_tune" => run_beam_tune(a, first, scale),
        other => Err(Fail::Fixture(format!("no runner for {other}"))),
    }
}

/// The count of extra results that follow the fixture values (errors and variances).
fn extra(function: &str) -> usize {
    match function {
        "optimal_filter" | "characteristic_inversion" => 2,
        "transverse_momentum" => 1,
        _ => 0,
    }
}

/// The C status and the content of the argument-name field of the detail.
fn status_of(error: &Error) -> (i32, String) {
    match error {
        Error::InvalidInput { name, .. } => (1, (*name).to_owned()),
        Error::Length { name, .. } => (2, (*name).to_owned()),
        Error::Overflow { function } => (3, (*function).to_owned()),
        _ => (5, "internal".to_owned()),
    }
}

fn join(items: &[String]) -> String {
    if items.is_empty() {
        "-".to_owned()
    } else {
        items.join(",")
    }
}

/// The fields of one line after the name.
struct Cells {
    args: String,
    results: String,
    status: i32,
    detail: String,
}

fn dash(status: i32, detail: String) -> Cells {
    Cells {
        args: "-".to_owned(),
        results: "-".to_owned(),
        status,
        detail,
    }
}

/// Runs one row and checks it against the fixture. A problem goes to `failures`.
fn one_row(id: &str, name: &str, cols: &[&str], failures: &mut Vec<String>) -> Cells {
    let (Some(args), Some(value), Some(scale)) = (cols.get(1), cols.get(3), cols.get(4)) else {
        failures.push(format!("{id}: short row"));
        return dash(5, "-".to_owned());
    };
    let parts: Vec<&str> = args.split(';').collect();
    let parsed = floats(value).and_then(|w| Ok((w, scale.parse::<f64>()?)));
    let (want, scale) = match parsed {
        Ok(p) => p,
        Err(e) => {
            failures.push(format!("{id}: {e:?}"));
            return dash(5, "-".to_owned());
        }
    };
    match run(name, &parts, &want, scale) {
        Ok(done) => {
            let same_size = done.got.len() == want.len() + extra(name);
            let close = want
                .iter()
                .zip(&done.got)
                .all(|(w, g)| (g - w).abs() <= done.limit);
            if !(same_size && close) {
                failures.push(format!("{id}: result differs from the fixture"));
            }
            let results: Vec<String> = done.got.iter().map(|v| hex(*v)).collect();
            Cells {
                args: join(&done.args),
                results: join(&results),
                status: 0,
                detail: "-".to_owned(),
            }
        }
        Err(Fail::Core(error)) => {
            failures.push(format!("{id}: {error}"));
            let (status, detail) = status_of(&error);
            dash(status, detail)
        }
        Err(Fail::Fixture(message)) => {
            failures.push(format!("{id}: {message}"));
            dash(5, "-".to_owned())
        }
    }
}

/// Builds the whole results file. The same text comes from each call.
pub(crate) fn render() -> Report {
    let rows: Vec<(usize, Vec<&str>)> = FIXTURES
        .lines()
        .enumerate()
        .skip(2)
        .filter(|(_, line)| !line.is_empty())
        .map(|(k, line)| (k + 1, line.split('\t').collect()))
        .collect();
    let mut names: Vec<&str> = rows
        .iter()
        .filter_map(|(_, c)| c.first().copied())
        .collect();
    names.sort_unstable();
    names.dedup();
    let mut failures = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    for (number, cols) in &rows {
        let name = cols.first().copied().unwrap_or("");
        let id = format!("{name}:{number}");
        if EXCEPTIONS.iter().any(|(listed, _)| *listed == id) {
            continue;
        }
        let fn_number = names.iter().position(|n| *n == name).unwrap_or(0);
        let c = one_row(&id, name, cols, &mut failures);
        lines.push(format!(
            "R\tf64\t{fn_number}\t{id}\t{}\t{}\t{}\t{}",
            c.args, c.results, c.status, c.detail
        ));
    }
    lines.push(format!("END {}", lines.len()));
    Report {
        text: format!("{}\n", lines.join("\n")),
        failures,
    }
}

pub(crate) fn main() -> ExitCode {
    let report = render();
    let mut out = std::io::stdout().lock();
    if out.write_all(report.text.as_bytes()).is_err() {
        return ExitCode::FAILURE;
    }
    if report.failures.is_empty() {
        return ExitCode::SUCCESS;
    }
    let mut err = std::io::stderr().lock();
    for f in &report.failures {
        if writeln!(err, "{f}").is_err() {
            break;
        }
    }
    ExitCode::FAILURE
}
