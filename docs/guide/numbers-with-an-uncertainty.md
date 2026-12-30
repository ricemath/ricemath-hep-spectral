# Numbers with an uncertainty

This library has a call with one standard deviation for each input. Each function that takes an uncertainty has a twin with the suffix `_u` (Rust, Go) that takes a `std_dev` and gives a second result: the standard deviation of each output. In Python the same function takes the optional argument `std_dev`.

## A plain call

A plain call takes numbers and gives numbers. Here `smear` blurs a flat curve of 8 samples with a Gaussian of width 1.0. The value at sample 4 is 0.9999, because the curve is cut at its two ends.

```rust
use ricemath_hep_spectral::{smear, smear_scratch_len, smear_u};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout().lock();
    // A flat curve of 8 samples, each 1.0 with a standard deviation of 0.5.
    let density = [1.0_f64; 8];
    let std_dev = [0.5_f64; 8];
    let mut scratch = vec![0.0; smear_scratch_len(8, 1.0, 1.0)?];

    let mut plain = [0.0_f64; 8];
    smear(&density, 1.0, 1.0, &mut plain, &mut scratch)?;
    writeln!(out, "plain     {:.4}", plain[4])?;

    let mut value = [0.0_f64; 8];
    let mut spread = [0.0_f64; 8];
    smear_u(
        &density,
        &std_dev,
        1.0,
        1.0,
        &mut value,
        &mut spread,
        &mut scratch,
    )?;
    writeln!(out, "uncertain {:.4} +- {:.4}", value[4], spread[4])?;

    // A std_dev of 0 is an exact number: the spread is 0.
    smear_u(
        &density,
        &[0.0],
        1.0,
        1.0,
        &mut value,
        &mut spread,
        &mut scratch,
    )?;
    writeln!(out, "exact     {:.4} +- {:.4}", value[4], spread[4])?;
    Ok(())
}
```

The gate runs this example (`examples/uncertainty_guide.rs`) and compares its output with this block:

```text
plain     0.9999
uncertain 0.9999 +- 0.2656
exact     0.9999 +- 0.0000
```

## Without uncertainty nothing changes

The plain call does not change. The value of the uncertain call is the same, bit for bit, as the value of the plain call. The uncertain call only adds the second result. Use the plain call when you have no errors on your data.

## What std_dev means

`std_dev` is one standard deviation: the size of the error of an input, in the unit of that input. You give one value for each input, or one value that is used for all inputs (an array of length 1). A value must be finite and not negative. A `std_dev` of 0 is an exact number: it adds no uncertainty to the output.

When to use it: when your data are measured and each sample has an error that you know. The result then has an error that you can quote. The errors of the inputs are independent of each other.

## The same call in Go and in Python

Go has `SmearU`. The gate runs this example (`go/example_uncertainty_test.go`).

```go
density := []float64{1, 1, 1, 1, 1, 1, 1, 1}
stdDev := []float64{0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5}
n, _ := hep.SmearScratchLen(8, 1.0, 1.0)
scratch := make([]float64, n)
value := make([]float64, 8)
spread := make([]float64, 8)
_ = hep.SmearU(density, stdDev, 1.0, 1.0, value, spread, scratch)
fmt.Printf("uncertain %.4f +- %.4f\n", value[4], spread[4])
```

```text
uncertain 0.9999 +- 0.2656
```

Python takes the optional argument `std_dev`. The call then gives two lists: the values and the standard deviations. The gate runs this example (`python/tests/test_guide.py`).

```python
import pyrmathhepspectral as hs

value, spread = hs.smear([1.0] * 8, 1.0, 1.0, std_dev=[0.5] * 8)
print(f"uncertain {value[4]:.4f} +- {spread[4]:.4f}")
```

```text
uncertain 0.9999 +- 0.2656
```

## Errors, not warnings

This library gives no warning. A call with a bad input, for example a negative `std_dev` or a `std_dev` of the wrong length, gives an error (`InvalidInput` or `Length`) and leaves the output buffers unchanged. A result that is not available is an error too, not a number such as NaN.

## Inputs that depend on each other

The `_u` calls take independent errors. When two inputs have a common error, the output spread from these calls is not right. Combine such inputs before the call, or propagate the covariance yourself.

## The method

`smear_u` and `smear_kernel_u` are linear transforms, so their output uncertainty is exact for independent errors. The other `_u` calls (`langaus_pdf_u`, `langaus_cdf_u`, `fox_wolfram_u`, `compound_poisson_u`, `beam_tune_u` and the others) use a first-order propagation: they use the first derivative of the result. For a large error on an input, a first-order value can be too small or too large.

## Which settings are exact and which are measured

Only `std_dev` and the data are measured. The settings of the call, such as `step`, `resolution` and the kernel, are taken as exact numbers. The library does not give an uncertainty for them.
