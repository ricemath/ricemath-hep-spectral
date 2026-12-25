# Methods: image

## jet_image_filter

What it calculates: a jet image after a filter with a kernel.

Equation: `out[i, j] = sum over p, q of kernel[p, q] * image[i - (p - a/2), j - (q - b/2)]`, with `[a, b] = kernel_shape` and pixels outside the image counted as 0.

Steps: for each output pixel add the products of the kernel with the pixels that it reads, row by row; `scratch` holds one row.

Range and errors: shape sizes not 0; kernel sizes odd; `image` and `kernel` finite with the length of the product of their shape; `scratch` has at least `shape[1]` items.

Definition: the function is the direct sum above (a correlation with a centred kernel).
