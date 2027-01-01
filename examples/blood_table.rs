//! Offline reference rows for the native Blood error port.

use ricemath_hep_spectral::Error;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    // This port has no numerical functions. Inputs are literal source values;
    // each result comes from the Rust error formatter on this run.
    let mut out = io::BufWriter::new(io::stdout().lock());
    let name = "x";
    let reason = "must be finite";
    let error = Error::InvalidInput { name, reason };
    writeln!(out, "InvalidInput\t{name}\t{reason}\t{error}")?;
    let name = "out";
    let expected = 4;
    let found = 3;
    let error = Error::Length {
        name,
        expected,
        found,
    };
    writeln!(out, "Length\t{name}\t{expected}\t{found}\t{error}")?;
    let function = "f";
    let error = Error::Overflow { function };
    writeln!(out, "Overflow\t{function}\t{error}")?;
    writeln!(out, "Write\t{}", Error::Write)?;
    out.flush()
}
