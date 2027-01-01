# Methods: batch

## langaus_pdf_batch

Definition: for each index `i`, call `langaus_pdf(x[i], parameters)` and copy
its result to `out[i]`. The scalar call defines the value and its bits.
The batch wrapper adds no formula for the density.

Steps: check that `x` and `out` have equal lengths. Visit each element in order.
Copy each successful result. Write NaN for each error. Keep the first error
and its index, then return it after all elements have been visited.

Range and errors: the scalar function sets the valid range. A length error
has index zero and leaves the output unchanged. Empty slices succeed.
The parameter set is shared by all rows. The wrapper takes f64 values only.
It uses no allocation and does not change the arithmetic of the scalar call.

Source: the batch rule is defined by this library. The scalar density method
and its source status are in `docs/methods/energy_loss.md#langaus_pdf`.

## langaus_cdf_batch

Definition: for each index `i`, call `langaus_cdf(x[i], parameters)` and copy
its result to `out[i]`. The scalar call defines the value and its bits.
The batch wrapper adds no formula for the distribution.

Steps: check the output length, then visit each element in order. Write the
scalar result or NaN. Return the first scalar error and its index after all
rows have been written.

Range and errors: the scalar function sets the valid range. A length error
has index zero and writes nothing. Empty slices succeed. All rows share one
parameter set. The wrapper uses f64 values, no allocation and the arithmetic
of the scalar call.

Source: the batch rule is defined by this library. The scalar distribution
method and its source status are in `docs/methods/energy_loss.md#langaus_cdf`.
