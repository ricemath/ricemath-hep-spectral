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

## Measurements before and after (this task)

Compiler: blood 0.0.25 (store vintage #e480e909), -O3. Operating system: Linux 7.0 (Ubuntu kernel
build), architecture x86_64. Each version was run two times with `blood bench --samples 3`, with
`BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`, `ulimit -v 8388608` and `nice -n 10`, on the same computer.
Values are median ns per iteration. Where two runs differ by more than 10 %, the range is given.

The first table (two runs of the same code) was taken on a busy computer and shows the noise then.
It is kept as history. The section "Code changes" below has a quieter second measurement.

| Benchmark | run 1 ns | run 2 ns | Reported |
|---|---|---|---|
| bench_apply_filter | 2.61 | 5.17 | 2.61 to 5.17 (range) |
| bench_apply_filter_f32 | 2.87 | 3.36 | 2.87 to 3.36 (range) |
| bench_beam_tune | 5998 | 12535 | 5998 to 12535 (range) |
| bench_beam_tune_f32 | 5972.4 | 7869.4 | 5972.4 to 7869.4 (range) |
| bench_compound_poisson | 2970.4 | 3399 | 2970.4 to 3399 (range) |
| bench_compound_poisson_f32 | 2666.9 | 2552 | 2552 |
| bench_compound_poisson_panjer | 52.53 | 59.95 | 52.53 to 59.95 (range) |
| bench_compound_poisson_panjer_f32 | 49.01 | 47.85 | 47.85 |
| bench_compound_poisson_u | 3432.6 | 5085.1 | 3432.6 to 5085.1 (range) |
| bench_compound_poisson_u_f32 | 2575.8 | 2583.3 | 2575.8 |
| bench_event_isotropy | 3194 | 3713.3 | 3194 to 3713.3 (range) |
| bench_event_isotropy_f32 | 4571.1 | 3105.9 | 3105.9 to 4571.1 (range) |
| bench_jet_image_filter | 455.8 | 750.8 | 455.8 to 750.8 (range) |
| bench_jet_image_filter_f32 | 331.6 | 378.3 | 331.6 to 378.3 (range) |
| bench_jet_image_filter_u | 781.1 | 781.6 | 781.1 |
| bench_jet_image_filter_u_f32 | 1435.6 | 1147.1 | 1147.1 to 1435.6 (range) |
| bench_linear_tensor | 250.2 | 251.8 | 250.2 |
| bench_linear_tensor_f32 | 230.3 | 283 | 230.3 to 283 (range) |
| bench_linear_tensor_u | 376.9 | 374.9 | 374.9 |
| bench_linear_tensor_u_f32 | 722.3 | 398.4 | 398.4 to 722.3 (range) |
| bench_optimal_filter | 3.17 | 3.41 | 3.17 |
| bench_optimal_filter_f32 | 3 | 6.29 | 3 to 6.29 (range) |
| bench_smear | 2924.8 | 2920.8 | 2920.8 |
| bench_smear_f32 | 1996.9 | 4172.1 | 1996.9 to 4172.1 (range) |
| bench_smear_kernel | 1597.9 | 1595.6 | 1595.6 |
| bench_smear_kernel_f32 | 1572.1 | 1309.1 | 1309.1 to 1572.1 (range) |
| bench_smear_kernel_u | 4863.1 | 5318.1 | 4863.1 |
| bench_smear_kernel_u_f32 | 5683 | 3133.9 | 3133.9 to 5683 (range) |
| bench_smear_u | 7698 | 7658 | 7658 |
| bench_smear_u_f32 | 6341.2 | 6270.9 | 6270.9 |
| bench_wiener_deconvolve | 873.4 | 1693.6 | 873.4 to 1693.6 (range) |
| bench_wiener_deconvolve_f32 | 828.6 | 729 | 729 to 828.6 (range) |
| bench_wiener_deconvolve_u | 2234.2 | 2219.5 | 2219.5 |
| bench_wiener_deconvolve_u_f32 | 2224.3 | 1808.3 | 1808.3 to 2224.3 (range) |

### Findings

- Line samples were not available (perf_event_paranoid is 4), so `blood profile --lines` was not run.
- Many functions differ by more than 10 % between two runs of the same code (for example beam_tune,
  smear_f32, wiener_deconvolve, event_isotropy_f32). A change of smaller size cannot be seen here.
- The slowest functions are beam_tune, smear_u, smear_kernel_u, event_isotropy and compound_poisson_u.
- Changes: see "Code changes" below.
- Untouched modules: all modules of blood/hep_spectral/ except tune.blood.
- No compiler or tool fault was found, so blood/COMPILER-BUGS.md has no new section.

## Code changes

Measured later on a quieter computer with the same compiler, flags and benchmark inputs. Two runs of
the same code differed by less than 1 %, so no range is needed. Median ns per iteration, two runs
of each version (`blood bench --samples 3 -k NAME`, `--save`, then `--compare`).

| Benchmark | before run 1 | before run 2 | after run 1 | after run 2 |
|---|---|---|---|---|
| bench_beam_tune | 3823.9 | 3832.6 | 3806.2 | 3783.2 |
| bench_beam_tune_f32 | 3838.6 | 3870.3 | 3784.3 | 3796.9 |

- Kept: in `tune_peak` and `tune_peak_f32` (tune.blood), the power at the current peak `x` is
  computed one time before the end-point loop and updated only when `x` changes. Before, it was
  computed again for each end point. The function is pure, so the result bits are the same. Gain:
  about 1 % (f64) and about 1.5 % (f32). It is small, but larger than the 0.3 % spread of the same code.
- Tried, no gain, reverted: in `smear_fft` (smear.blood), the constant `sign * 2 pi` and the
  `smear_index(len)` were moved out of the twiddle loop. Same float order. Result: bench_smear 1509.6
  and 1508.9 before, 1507.5 and 1507.3 after; the other smear benchmarks also differ by less than
  0.5 %. This is below noise, so the change was not kept.
- The `CHECKSUM_MISMATCH` lines of `blood bench --compare` also appear when the same unchanged code is
  compared with its own baseline (bench_smear_kernel, bench_smear_kernel_u, bench_smear_f32). The bench
  checksum is not stable between runs for these functions. The bit-exact proof is the replay, not the checksum.
- Not done, for lack of time in this session: effects, borrowed views and buffer reuse in the other
  modules. They stay untouched.
- No function was made slower. No public signature changed.
- After the change: `blood test` passes 116 of 116 tests (same count as before), the replay compares
  93243 lines bit for bit, `blood lint` has 0 findings, and no new `Not ported` line appears.
