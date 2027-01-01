Read the repository plan and rules before changing the batch implementation.
Reproduce the retained C# failure with its focused tests.
Check batch bit parity and the benchmark decisions with the existing Rust tests.
Run only relevant gate steps; the factory runs the full gate.
The Rust batch implementation and parity tests are present. The C# suite checks every C export; inspect its explicit exclusions to reproduce the retained failure.
Rust batch tests passed (7 tests). Added the two C# README exclusions required by its existing coverage test; the shared coverage policy already records both exclusions. Run the C# replay to verify the retained failure is resolved.
C# replay now passes all 19 tests. The mw-test wrapper failed because it passed pytest collection flags to Cargo; direct cargo test --offline --test batch passed. Check the C ABI batch test and Python buffer tests next.
C ABI parity test, C# formatting, generated declarations, and language coverage checks pass. A direct Python source test needs the packaged native library; run the existing installed-wheel batch scenario instead.
