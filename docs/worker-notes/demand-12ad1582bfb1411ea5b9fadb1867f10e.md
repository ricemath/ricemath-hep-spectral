Plan: add Float_Ops (generic, Ada.Numerics.Generic_Elementary_Functions) in ada/src, Fixture_Reader and Replay in ada/tests, AUnit tests Replay_Tests.
Why: row ADA-2; Go port in go/ is the guide (go/float.go, go/internal/fixture, go/replay_test.go).
Fixture: one file tests/fixtures/values.tsv, 78 rows, no nan/inf in it.
- read AGENTS/PLAN/Go sources; now writing files.
