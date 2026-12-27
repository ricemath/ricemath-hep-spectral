Read the plan and the repository source rules first.
Check the retained fixture coverage test before edits.
Generate error rows with the oracle and keep language replay checks aligned.
Run the focused checks and the project gate. Record any failure and its cause.
The base has four error rows and an active coverage test. The exact ignored-test command fails on two other findings. Check all fixture families and replay paths next.
The expanded test failed on fox_wolfram as expected. Added six value-family cases and three shape-family cases in the generators. Rust and Go replays now check error kinds before values.
Focused Rust replays pass. Go found a fixed row-count assertion and a missing C build prerequisite. Changed the waveform error case to equal-length arrays with invalid signal power so all bindings can replay it.
Coverage now passes for all 13 fixture families. The first gate check raced the generator run; the completed generator output passes the manifest check. The full gate is running after regeneration.
The gate reached lint checks. Fixed a long generator line and loop-bound closures in the Python shape replay without changing the lint baseline. Restarted the gate.
Manifest, formatting, Clippy and repository lint checks pass. The gate has built the C library and is checking bindings. The focused coverage test passes with no ignore marker.
Wasm, Python and R replays pass. Fortran tried to parse the empty scale of an error row. Added a rejection branch before value parsing. Updated Ada reader counts and its value-only replay selection.
Fortran now passes 264 checks. Wasm, Python and R pass again. C# formatting completed. The gate is checking COBOL and the later language suites.
COBOL also expected only numeric shape rows. Added an explicit invalid-status check for the generated error rows. Formatted Perl and Go replay changes before the later gate stages.
COBOL passes all 298 checks. The restarted gate has passed the early checks and wasm and Python again. Waiting for the full result before making further changes.
The gate reached Java. Its error assertion helper declares a checked exception. Updated the two shape replay methods to declare it as well. Restarted the gate with no change to the assertions.
Java passes all 19 test groups, including shape error rows. Fortran and COBOL pass in the full run. The gate has reached C# build, format and replay checks.
C# passes 19 local groups and 18 package groups. The gate has reached the minimum Rust version and workspace tests. No source-library changes were needed.
The workspace tests found stale row-number exceptions in the native bit-reference example. Replaced them with error-column selection and aligned its coverage test. The validation report now counts shape error rows and is regenerated from the example.
- 2026-12-27T09:32:49Z launcher: no commit for 60 s; 818 s elapsed. Files changed so far: ada/tests/port_tests.adb, ada/tests/replay_tests.adb, ada/tests/shape_tests.adb, capi/include/ricemath_hep_spectral.h, capi/tests/event_shapes.rs, cobol/tests/check.cob, csharp/tests/Program.cs, docs/sverif/followups.md, docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-b8e03f43a8be4ae08a2fd54e059ee79b.md, examples/validation_report.rs.
The native bit-reference checks and report coverage pass. The regenerated report is in place. The full gate is back at C#; checking the changed Perl and Ada tests while it runs.
- 2026-12-27T09:34:19Z launcher: no commit for 60 s; 909 s elapsed. Files changed so far: ada/tests/port_tests.adb, ada/tests/replay_tests.adb, ada/tests/shape_tests.adb, capi/include/ricemath_hep_spectral.h, capi/tests/event_shapes.rs, cobol/tests/check.cob, csharp/tests/Program.cs, docs/sverif/followups.md, docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-b8e03f43a8be4ae08a2fd54e059ee79b.md, examples/validation_report.rs.
The changed Perl test passes perlcritic. All 35 Ada test groups pass. The full gate is running the Rust workspace and package checks with the new native bit-reference selection.
Workspace and doctests pass. The unpacked crate passes 170 tests. The generated validation report matches its saved copy. The gate is running no_std tests and the later binding checks.
Perl passes all 381 tests. Excel exposed one more value-only shape replay. Added explicit mapped-error checks and will run the remaining gate sections before the final full run.
- 2026-12-27T09:37:52Z launcher: no commit for 60 s; 1121 s elapsed. Files changed so far: ada/tests/port_tests.adb, ada/tests/replay_tests.adb, ada/tests/shape_tests.adb, capi/include/ricemath_hep_spectral.h, capi/tests/event_shapes.rs, cobol/tests/check.cob, csharp/tests/Program.cs, docs/sverif/followups.md, docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-b8e03f43a8be4ae08a2fd54e059ee79b.md, examples/validation_report.rs.
XLL compilation passed, but lint found too many branches in its shape dispatcher. Moved scalar result checks to a helper. The first direct Excel command lacked its wasm path; reran with the gate's environment.
The Excel error branch also treated the column header as an error row. Restricted replay to data lines and reran it. XLL lint is checking the smaller dispatcher.
The focused Excel replay now passes all five tests, including error rows. No lint exception was added for XLL; its scalar check is a separate helper. The remaining sections are still running.
XLL complexity lint passes. Cppcheck requested const pointees for three result pointers; fixed those declarations. Started the final full gate and separate Go, MATLAB and Ada checks on their own build outputs.
