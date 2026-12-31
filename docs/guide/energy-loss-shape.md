# Find the energy a particle loses in a thin layer

A charged particle that crosses a thin layer loses a random amount of energy. `langaus_pdf` gives the density of that loss, after the detector blurs it. `langaus_cdf` gives the chance of a loss below a value. `langaus_mode` gives the peak.

The shape has three parameters: `location`, `width` (the Landau width) and `sigma` (the Gaussian blur). All three are in the unit of `x`. The example uses MeV.

```rust
use ricemath_hep_spectral::{Langaus, langaus_cdf, langaus_mode, langaus_pdf};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut stdout = std::io::stdout().lock();
    // Location 10 MeV, width 1 MeV, detector blur 0.5 MeV.
    let shape = Langaus {
        location: 10.0_f64,
        width: 1.0,
        sigma: 0.5,
    };
    writeln!(
        stdout,
        "density at 10 MeV: {:.4}",
        langaus_pdf(10.0, shape)?
    )?;
    writeln!(
        stdout,
        "chance below 10 MeV: {:.4}",
        langaus_cdf(10.0, shape)?
    )?;
    writeln!(stdout, "peak: {:.4} MeV", langaus_mode(shape)?)?;
    Ok(())
}
```

```text
density at 10 MeV: 0.1713
chance below 10 MeV: 0.2855
peak: 9.8972 MeV
```

The same call in Python. The parameters are the list `[location, width, sigma]`.

```python
import pyrmathhepspectral as hs

shape = [10.0, 1.0, 0.5]
print(f"density at 10 MeV: {hs.langaus_pdf(10.0, shape):.4f}")
print(f"chance below 10 MeV: {hs.langaus_cdf(10.0, shape):.4f}")
print(f"peak: {hs.langaus_mode(shape):.4f} MeV")
```

```text
density at 10 MeV: 0.1713
chance below 10 MeV: 0.2855
peak: 9.8972 MeV
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `x` | same as `location` | finite | `InvalidInput` naming `x` |
| `location` | unit of `x` | finite | `InvalidInput` |
| `width` | unit of `x` | finite, above 0 | `InvalidInput` |
| `sigma` | unit of `x` | finite, 0 or more | `InvalidInput` |

The density has the unit 1 / (unit of `x`).

## Errors

- `InvalidInput`: a parameter is out of range. The message names it. Fix it and call again.
- `Overflow`: a standardized value or the result does not fit in the number type. Use `f64` or smaller `x`.

## Pitfalls

- `location` is not the peak. Call `langaus_mode` for the peak.
- `sigma` of 0 is allowed. It gives the pure Landau shape.
- The measured relative density error is below 7e-14 in `f64` for standardized `x` up to 1000 (spec/langaus.yaml). In `f32` it is four machine epsilons.
- `f32` calls compute in `f64` and round once.

## Related

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): `langaus_pdf_u`, `langaus_cdf_u`.
- [Blur a curve with a detector resolution](blur-a-curve.md)
- [Function guide](../pages/functions.md)
