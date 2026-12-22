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
