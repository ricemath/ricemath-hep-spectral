I will check the existing batch implementation and the retained review failures.
I will preserve the scalar contract and use focused tests for each repair.
I will check benchmark decisions and the Python lint report failure.
The full gate is reserved for the factory under the task instructions.
The Rust batch and benchmark checks are running. I found existing C# batch exclusions and will replay that package to identify the retained failure.
Rust batch (7), benchmark/language checks (3), C batch (1), and Python wheel tests (18) pass. Refurb now returns normal diagnostics; I am checking them against the declared base before any change.
C# replay passes all 19 tests, including header coverage. Both generators and the 82-function language coverage check pass. I am comparing base lint diagnostics to avoid changing unrelated code.
The declared base Python module has a syntax error at line 369, which prevents the base Refurb report. The current module parses and the wheel tests pass. mw-test passed Rust options to a pytest collector and failed; direct Cargo runs passed. I will retain the existing implementation and record the verification result.
Verification is complete: Rust, C, Python, C# and generator checks pass. No further source change is needed. The full gate remains for the factory; this run changes only the required work notes.
