Implement the transverse momentum integral and beam tune functions.
Read the plan and permitted mathematical sources first.
Start with failing Rust tests, then add the numerical methods and uncertainty checks.
Run focused tests and the project gate. Preserve generated fixtures.
- 2026-12-22T22:35:13Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-704393626eef4d7091cc94f3cbdecec8.md, tests/transverse.rs, tests/tune.rs.
The new tests fail on missing exports. Added Ogata sums, Bessel series and asymptotics, a Hann peak search and its sample derivative. Next run the focused tests.
All eight focused tests pass in 1.42 seconds. The largest f64 fixture tune errors are 2.31e-8 at 256 turns and 2.02e-11 at 1024 turns. Next check lints and edge cases.
Clippy found three documentation and midpoint issues; fixed them without exceptions. Added finite-difference derivative checks and boundary and competing-line tests. Documented measured errors and method limits.
