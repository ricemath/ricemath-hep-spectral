# Blur a curve with a detector resolution

A detector blurs each measured value. To model this, call `smear`. It takes a density on a regular grid and gives the density after a Gaussian blur. The call needs a work buffer: ask `smear_scratch_len` for its length.

The example puts all weight in bin 32 of 64 bins of 1 GeV. The resolution is 2 GeV. The result keeps its total of 1.0, because the line is far from both ends of the grid.

```rust
use ricemath_hep_spectral::{smear, smear_scratch_len};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut stdout = std::io::stdout().lock();
    // 64 bins of 1 GeV. All the weight is in bin 32.
    let mut density = [0.0_f64; 64];
    density[32] = 1.0;
    let mut blurred = [0.0_f64; 64];
    // The resolution is 2 GeV (one standard deviation).
    let mut scratch = vec![0.0; smear_scratch_len(64, 1.0, 2.0)?];
    smear(&density, 1.0, 2.0, &mut blurred, &mut scratch)?;
    writeln!(stdout, "bin 32: {:.4}", blurred[32])?;
    writeln!(stdout, "bin 34: {:.4}", blurred[34])?;
    writeln!(stdout, "total: {:.4}", blurred.iter().sum::<f64>())?;
    Ok(())
}
```

```text
bin 32: 0.1995
bin 34: 0.1210
total: 1.0000
```

The same call in Python. The work buffer is internal.

```python
import pyrmathhepspectral as hs

density = [0.0] * 64
density[32] = 1.0
blurred = hs.smear(density, 1.0, 2.0)
print(f"bin 32: {blurred[32]:.4f}")
print(f"bin 34: {blurred[34]:.4f}")
print(f"total: {sum(blurred):.4f}")
```

```text
bin 32: 0.1995
bin 34: 0.1210
total: 1.0000
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `density` | any, one value per bin | finite | `InvalidInput` |
| `step` | width of one bin, in the unit of the x axis | finite, above 0 | `InvalidInput` |
| `resolution` | one standard deviation, in the unit of `step` | finite, 0 or more | `InvalidInput` |
| `scratch` | same as `density` | at least `smear_scratch_len` | `Length` |

## Errors

- `InvalidInput`: a value is out of range. Fix the named input. The output stays unchanged.
- `Length`: `out` or `scratch` is too short. Allocate the length that `smear_scratch_len` gives.
- `Overflow`: the padded grid has more than 2^30 points. Use a coarser grid.

In Python the errors are `HepSpectralError` and `HepSpectralOverflow`.

## Pitfalls

- Use the same unit for `step` and `resolution`.
- Weight that leaves the grid is lost. Leave empty bins at both ends.
- Use a resolution of at least 2 steps. A smaller one leaves a small ripple.
- For `f32`, call `smear::<f32>`. The numbers have a smaller range of exact digits.
- For your own blur shape, use `smear_kernel` with an odd-length kernel.

## Related

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): `smear_u` gives the spread of each output.
- [Add up the energy of overlapping collisions](pile-up-energy.md)
- [Function guide](../pages/functions.md)
