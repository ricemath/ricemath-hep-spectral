# Blood performance notes

This page is for the developers of the Blood library. It is not a state file of the factory.
It records how to measure the library and what was measured.

## How to measure

The package `blood/bench/` has one function `bench_NAME` for each public function that computes a result.
The inputs are fixed in the source. The gate only compiles the package with `blood check`.
It runs no benchmark and compares no time, because time differs between computers.

Run by hand, in a work copy made by `python3 -I tools/check_blood.py --prepare`:

```text
cd target/blood/work
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 blood bench --save before
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 blood bench --compare before
```

Keep the files that the tool saves out of git.

## Coverage

There are 34 benchmarks: the `f64` and `f32` forms of beam_tune, optimal_filter, apply_filter,
wiener_deconvolve, wiener_deconvolve_u, jet_image_filter, jet_image_filter_u, compound_poisson,
compound_poisson_panjer, compound_poisson_u, smear, smear_kernel, smear_u, smear_kernel_u,
linear_tensor, linear_tensor_u and event_isotropy. This is fewer than 40, so no computing
function is left out by the limit. The functions `compound_poisson_scratch_len`,
`smear_scratch_len`, `smear_kernel_scratch_len` and `event_isotropy_work_len` only give a buffer
length. They have no benchmark. The `math_*` functions are private to the package.

## Measurements

One run of `blood bench --samples 3` (-O3), median ns per iteration:

| Function | f64 | f32 |
|---|---|---|
| beam_tune | 8141 | 5335 |
| compound_poisson | 2642 | 2974 |
| compound_poisson_panjer | 73 | 49 |
| event_isotropy | 2457 | 5702 |
| jet_image_filter | 388 | 376 |
| linear_tensor | 279 | 257 |
| smear | 2298 | 2268 |
| smear_kernel | 2928 | 1023 |
| smear_u | 8431 | 6285 |
| wiener_deconvolve | 1166 | 1534 |

The functions `apply_filter` and `optimal_filter` take about 3 ns. The compiler probably folds
their fixed inputs, so read those two numbers with care.

## Line samples

Line samples were not available: the kernel setting perf_event_paranoid is 4, so
`blood profile --lines` cannot run. No library change was made in this task, so there is no
before and after pair yet.
