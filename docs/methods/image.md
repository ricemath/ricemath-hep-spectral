# Methods: image

## jet_image_filter

What it calculates: a jet image after a filter with a kernel.

Equation: `out[i, j] = sum over p, q of kernel[p, q] * image[i - (p - a/2), j - (q - b/2)]`, with `[a, b] = kernel_shape`. A row outside the image counts as 0. The column index wraps round (circular in the column direction), as the azimuth of a jet image does.

Steps: for each output row and column add the products of the kernel with the pixels that it reads (skipping rows outside the image, wrapping the column index); `scratch` holds one row of results, copied to `out` after each row.

Range and errors: shape sizes not 0; kernel sizes odd; `image` and `kernel` finite with the length of the product of their shape; `scratch` has at least `shape[1]` items.

Definition: the function is the direct sum above (a convolution with a centred kernel, zero rows outside and wrapped columns).
