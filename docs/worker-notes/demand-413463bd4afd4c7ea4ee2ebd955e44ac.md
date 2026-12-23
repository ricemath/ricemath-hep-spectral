# Worker notes demand-413463bd4afd4c7ea4ee2ebd955e44ac
- Plan: resolve merge conflicts (keep head deletions of python/build artifacts, keep both CHANGELOG sides), then move sin/cos out of butterfly loop in src/smear.rs and src/pileup.rs with bit-exact tests vs old copy, record benchmark in docs/benchmarks.md.
- Conflict CHANGELOG resolved (both lines kept). FFT change already in HEAD; running fft_twiddles test.
- Gate exit 101: python_native_wheel test 'build output is tracked' fails because python/build artifacts (13 UD conflicts) still exist; deletion needs owner/launcher (rm forbidden for me). Stopping.
