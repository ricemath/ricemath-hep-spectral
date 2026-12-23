Plan: add Float_Ops (generic, Ada.Numerics.Generic_Elementary_Functions) in ada/src, Fixture_Reader and Replay in ada/tests, AUnit tests Replay_Tests.
Why: row ADA-2; Go port in go/ is the guide (go/float.go, go/internal/fixture, go/replay_test.go).
Fixture: one file tests/fixtures/values.tsv, 78 rows, no nan/inf in it.
- read AGENTS/PLAN/Go sources; now writing files.
- 2026-12-23T20:48:20Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: ada/src/ricemath_hep_spectral-float_ops.adb, ada/src/ricemath_hep_spectral-float_ops.ads, ada/tests/fixture_reader.adb, ada/tests/fixture_reader.ads, ada/tests/replay.adb, ada/tests/replay.ads, ada/tests/replay_tests.adb, ada/tests/replay_tests.ads, ada/tests/ricemath_hep_spectral_suite.adb, docs/worker-notes/demand-12ad1582bfb1411ea5b9fadb1867f10e.md.
