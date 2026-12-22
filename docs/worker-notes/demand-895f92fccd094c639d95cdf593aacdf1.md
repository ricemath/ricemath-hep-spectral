Implement Landau density with Gaussian resolution and parameter uncertainties.
Read the plan and approved source rules before changing the implementation.
Start with fixture and property tests, then derive the numerical method from mathematics.
Run focused tests and the project gate; report accuracy and timing evidence.
- 2026-12-22T18:34:20Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-895f92fccd094c639d95cdf593aacdf1.md.
Fixture tests now cover both precisions. Added derivative, scale, mode, input-error and fixed-seed uncertainty checks; the initial test run must fail before exports exist.
- 2026-12-22T18:35:53Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-895f92fccd094c639d95cdf593aacdf1.md, tests/energy_loss.rs.
Implemented contour quadrature and analytic parameter derivatives. The upper contour handles the thin left tail; the lower ray handles the long right tail. Focused tests are running.
The first run passed mode and Monte Carlo tests but exposed Gaussian oscillation on the pi/4 ray. Changed the ray to pi/8, which gives Gaussian damping; kept the fixture tolerance unchanged.
- 2026-12-22T18:39:07Z launcher: no commit for 61 s; 407 s elapsed. Files changed so far: docs/worker-notes/demand-895f92fccd094c639d95cdf593aacdf1.md, src/energy_loss.rs, src/lib.rs, tests/energy_loss.rs.
All seven numerical tests passed. Independent Laplace-tail comparison measured maximum relative density error 6.8834e-14 through x=1000. Added separate parameter-derivative checks and extreme finite-input checks; documenting finite arithmetic overflow.
All nine focused tests pass in 4.61 seconds in the debug profile. The extreme-input check returns finite outputs or explicit overflow. The full gate is now running.
The gate passed lint and all integration tests. One doc example needed an explicit f64 type for generic inference; corrected it and rerun the examples before the gate.
The full project gate exited zero and ended with GATE GREEN. Default tests, no-default-features tests, all 12 doc examples, strict lint and the microcontroller build passed. Release measurements are running.
Release results: all nine tests passed in 1.17 seconds. Maximum relative density error was 6.88338275267597e-14 on x = 20, 50, 100, 300, 1000 and sigma/width = 0, 0.5, 2. The f32 bound was four machine epsilons. The independent Laplace integrals at 8192 and 16384 panels agreed within 1e-12 relative density.
Timing at standard x = 100 and sigma/width = 0.5: 30 density calls took 10.041649 ms; 30 independent 8192-panel Laplace integrations took 13.083903 ms. Both meet the tested relative error target of 1e-10. This is about 335 microseconds versus 436 microseconds per call, or 1.30 times faster. The requested 10-times target is not met; it is not a pass condition. Timing includes density and derivative evaluation in the contour method.
The API takes scalar x and a fixed three-field Langaus structure. No list or buffer length is accepted. Invalid uncertainty fields name std_dev. x is exact; its derivative equals the negative location derivative. The uncertainty is a first-order approximation for independent parameter errors.
Finished: implementation, examples, fixture replay, properties, parameter derivative checks, fixed-seed scatter, tail accuracy and timing are complete. The full gate is green. No fixture, source rule, task plan or gate setting was changed.
