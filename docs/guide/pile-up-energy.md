# Add up the energy of overlapping collisions

When several collisions overlap in one bunch crossing, the total energy is random. `compound_poisson` gives the chance of each total, for a Poisson number of collisions that each leave a random energy. You give the mean number of collisions and the chance of each single deposit.

The example has a mean of 2 collisions. Each one leaves exactly 1 GeV. The bins are 1 GeV wide.

```rust
use ricemath_hep_spectral::{compound_poisson, compound_poisson_scratch_len};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut stdout = std::io::stdout().lock();
    let mut totals = [0.0_f64; 4];
    let mut scratch = vec![0.0; compound_poisson_scratch_len(4, 2)?];
    // One collision leaves 1 GeV for sure: no chance of 0 GeV.
    compound_poisson(2.0, &[0.0, 1.0], &mut totals, &mut scratch)?;
    for (gev, chance) in totals.iter().enumerate() {
        writeln!(stdout, "{gev} GeV: {chance:.4}")?;
    }
    Ok(())
}
```

```text
0 GeV: 0.1353
1 GeV: 0.2707
2 GeV: 0.2707
3 GeV: 0.1804
```

The same call in Python. The argument `n` is the number of output bins.

```python
import pyrmathhepspectral as hs

totals = hs.compound_poisson(2.0, [0.0, 1.0], n=4)
for gev, chance in enumerate(totals):
    print(f"{gev} GeV: {chance:.4f}")
```

```text
0 GeV: 0.1353
1 GeV: 0.2707
2 GeV: 0.2707
3 GeV: 0.1804
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `mean` | collisions | finite, 0 or more | `InvalidInput` |
| `single` | chance of each bin | not empty, finite, 0 or more | `InvalidInput` or `Length` |
| `out` | chance of each total bin | not empty | `Length` |
| `scratch` | same as `out` | at least `compound_poisson_scratch_len` | `Length` |

## Errors

- `InvalidInput`: `mean` or `single` is out of range. Fix the named input.
- `Length`: a buffer is empty or too short. Use `compound_poisson_scratch_len`.
- `Overflow`: a result does not fit in the number type. In `compound_poisson_panjer`, a very large `mean` also gives it.

## Pitfalls

- Bin k means k times the bin width. Choose one bin width for `single` and for `out`.
- Totals above the last bin are not in `out`. The FFT method wraps at most exp(-8) of the chance above the padded length (spec/compound_poisson.yaml).
- `compound_poisson_panjer` needs no scratch. Use `compound_poisson` when the start `exp(mean * (p_0 - 1))` rounds to zero.

## Related

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): `compound_poisson_u`.
- [Blur a curve with a detector resolution](blur-a-curve.md)
- [Function guide](../pages/functions.md)
