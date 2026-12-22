Read the plan and permitted source rules before implementation.
Add failing Rust tests for waveform and pulse filters.
Implement circular Wiener filtering and constrained pulse weights from the stated mathematics.
Check uncertainty propagation, input errors, fixture replay, and the project gate.
- 2026-12-22T19:19:55Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-08adaede55cf45058e3a5ed602330fcc.md.
- 2026-12-22T19:21:25Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-08adaede55cf45058e3a5ed602330fcc.md, tests/pulse.rs, tests/waveform.rs.
The focused tests fail on the missing public functions. Fixture argument order is confirmed. Next add the implementations and shared input checks.
Both implementations pass the eight focused tests, including all f32 and f64 fixture rows. The FFT uncertainty path agrees with basis-vector sums. Next check strict lints and broaden invalid-input coverage.
Split long test functions without lint exceptions. Added actual pulse shifts, truncated inputs, non-finite spectra, and asymmetric spectral uncertainty checks. Correcting two test type annotations before the full gate.
Final: tools/gate.sh exited 0 with GATE GREEN. All 16 filter tests pass in standard and no-default-features modes. Tested examples, strict lints, fixture checks, docs, and the microcontroller build pass. No fixture values changed.
