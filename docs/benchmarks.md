# Benchmarks

This page gives the speed of the library before and after one change.

## The change

The fast Fourier transform used by `smear`, `smear_kernel`, `smear_u`, `smear_kernel_u`,
`compound_poisson` and `compound_poisson_u` computed sine and cosine for each butterfly. Now it
computes up to 64 twiddle factors of a stage once, on the stack, and uses them for every block of
that stage. The arithmetic of each butterfly is the same, so the output bits are the same.

## Method

- Build: release (`cargo test --release`).
- Input: a density of 1,000 samples, `step` 1, `resolution` 1. The padded grid has 1,024 points.
- One run is one call of `smear`. Each side is run 2,000 times in a row. Five such series are
  timed and the best total is kept.
- The old code is a copy of the earlier transform, kept in the test file. Both sides give the same
  output bits, which the test checks first.
- Run it by hand:
  `cargo test --release --test fft_twiddles -- --ignored --nocapture`

## Results

| Size (padded points) | Before (old code) | After (new code) | Ratio |
|---|---|---|---|
| 1,024 | 475.7 ms for 2,000 runs | 194.8 ms for 2,000 runs | 2.44 |

The old code allocates its own buffers for each run. The new code uses the caller's scratch buffer.
The timing shows the work of the transform and the allocation together.
