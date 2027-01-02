# ricemath-hep-spectral: examples from daily work

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

## In plain words

Each example below is a complete program. The gate runs it and compares its output with the text on this page. Run one yourself with `cargo run --example daily_smear`.

## Blur a line with the resolution of a detector

A detector measures an energy of 32 GeV with a resolution of 2 GeV. A sharp line becomes a bell curve. The bin width is 1 GeV. The result keeps the total weight of 1. The peak bin drops to about 0.2.

```rust
//! A sharp line at 32 `GeV` is blurred by a detector with a resolution of 2 `GeV`.
use std::io::Write;

use ricemath_hep_spectral::{smear, smear_scratch_len};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out_io = std::io::stdout().lock();
    // 64 bins of 1 GeV. All the weight is in bin 32 (a line at 32 GeV).
    let mut density = [0.0_f64; 64];
    density[32] = 1.0;
    let mut out = [0.0_f64; 64];
    let mut scratch = vec![0.0; smear_scratch_len(64, 1.0, 2.0)?];
    smear(&density, 1.0, 2.0, &mut out, &mut scratch)?;
    let total: f64 = out.iter().sum();
    writeln!(out_io, "bin 32: {:.4}", out[32])?;
    writeln!(out_io, "bin 34: {:.4}", out[34])?;
    writeln!(out_io, "total: {total:.4}")?;
    Ok(())
}
```

Output:

<!-- example-output: daily_smear -->
```text
bin 32: 0.1995
bin 34: 0.1210
total: 1.0000
```

## Add the energy of overlapping collisions

On average 2 collisions overlap in one bunch crossing. Each one leaves 1 GeV. The result is the chance of each total energy in GeV. The chance of 0 GeV is e^-2, about 0.1353.

```rust
//! On average 2 collisions overlap in one bunch crossing. Each one leaves 1 `GeV`.
use std::io::Write;

use ricemath_hep_spectral::{compound_poisson, compound_poisson_scratch_len};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out_io = std::io::stdout().lock();
    let mut out = [0.0_f64; 4];
    let mut scratch = vec![0.0; compound_poisson_scratch_len(4, 2)?];
    // The deposit sizes: no chance of 0 GeV, certain 1 GeV.
    compound_poisson(2.0, &[0.0, 1.0], &mut out, &mut scratch)?;
    for (gev, p) in out.iter().enumerate() {
        writeln!(out_io, "{gev} GeV: {p:.4}")?;
    }
    Ok(())
}
```

Output:

<!-- example-output: daily_pileup -->
```text
0 GeV: 0.1353
1 GeV: 0.2707
2 GeV: 0.2707
3 GeV: 0.1804
```

## Find the tune of a beam

A beam position monitor reads 64 turns. The beam oscillates 0.31 times in each turn. The function finds this number from the readings. The unit is oscillations per turn.

```rust
//! A beam position monitor reads 64 turns. The beam oscillates 0.31 times per turn.
use std::io::Write;

use ricemath_hep_spectral::beam_tune;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out_io = std::io::stdout().lock();
    let turns: [f64; 64] = core::array::from_fn(|j| {
        let n = f64::from(u32::try_from(j).unwrap_or(0));
        (core::f64::consts::TAU * 0.31 * n).cos()
    });
    let mut work = [0.0_f64; 64];
    let tune = beam_tune(&turns, &mut work)?;
    writeln!(out_io, "tune: {tune:.3} oscillations per turn")?;
    Ok(())
}
```

Output:

<!-- example-output: daily_tune -->
```text
tune: 0.310 oscillations per turn
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
