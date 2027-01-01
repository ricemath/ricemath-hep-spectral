Read the repository plan and rules before changing the batch implementation.
Reproduce the retained C# failure with its focused tests.
Check batch bit parity and the benchmark decisions with the existing Rust tests.
Run only relevant gate steps; the factory runs the full gate.
The Rust batch implementation and parity tests are present. The C# suite checks every C export; inspect its explicit exclusions to reproduce the retained failure.
