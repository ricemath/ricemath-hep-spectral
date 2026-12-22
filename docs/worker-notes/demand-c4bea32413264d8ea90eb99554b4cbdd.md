Read the project plan and source rules before changes.
Resolve the review finding for the shared filter helper path.
Keep the waveform and pulse behavior and all acceptance criteria.
Run the focused Rust tests and the project gate.
The path check failed because the standalone helper file exists. Moved its checks, slice access, dot product and overflow helper into src/pulse.rs; waveform now imports that module.
All 16 focused tests pass after the move. The helper path check and diff check pass. The full project gate is running.
Finished: tools/gate.sh exited 0 with GATE GREEN. All focused tests, workspace tests, no_std tests, doc tests, lints and the microcontroller build passed. The standalone helper is removed; its implementation is in src/pulse.rs.
