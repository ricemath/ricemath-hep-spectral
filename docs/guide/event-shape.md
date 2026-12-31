# Describe the shape of an event

To tell a pencil-like event from a round one, call `fox_wolfram`. It takes the momenta of the particles of one event and gives the Fox-Wolfram moments H0, H1, H2 and so on. The moments have no unit.

The example has two particles of 45 GeV that fly in opposite directions. H0 is always 1. H1 is 0 when the momenta sum to 0. H2 is 1 for a line.

```rust
use ricemath_hep_spectral::fox_wolfram;
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut stdout = std::io::stdout().lock();
    // Momenta [px, py, pz] in GeV.
    let momenta = [[0.0_f64, 0.0, 45.0], [0.0, 0.0, -45.0]];
    let mut h_values = [0.0_f64; 4];
    fox_wolfram(&momenta, &mut h_values)?;
    for (l, h) in h_values.iter().enumerate() {
        writeln!(stdout, "H{l}: {h:.4}")?;
    }
    Ok(())
}
```

```text
H0: 1.0000
H1: 0.0000
H2: 1.0000
H3: 0.0000
```

The same call in Python. The argument `moments` is the number of moments.

```python
import pyrmathhepspectral as hs

moments = hs.fox_wolfram([[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]], moments=4)
for l, h in enumerate(moments):
    print(f"H{l}: {h:.4f}")
```

```text
H0: 1.0000
H1: 0.0000
H2: 1.0000
H3: 0.0000
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `momenta` | one unit for all, `[px, py, pz]` | not empty, finite, not all 0 | `Length` or `InvalidInput` |
| `out` | none | not empty, at most 65535 items | `Length` |

## Errors

- `Length`: `momenta` or `out` is empty, or `out` is too long. `out` stays unchanged.
- `InvalidInput`: a momentum is not finite, or all momenta are 0. Remove the bad particle.

## Pitfalls

- Use one unit for all momenta. The result does not depend on it.
- Put momenta, not energies, in the list. Each item is a 3-vector.
- The call sums over all pairs, so the time grows with the square of the particle count.
- H1 is 0 only when the momenta sum to 0. A missing particle makes it larger.

## Related

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): `fox_wolfram_u`.
- [Function guide](../pages/functions.md)
