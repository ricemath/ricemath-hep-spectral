I will check the existing batch implementation and the retained review failures.
I will preserve the scalar contract and use focused tests for each repair.
I will check benchmark decisions and the Python lint report failure.
The full gate is reserved for the factory under the task instructions.
The Rust batch and benchmark checks are running. I found existing C# batch exclusions and will replay that package to identify the retained failure.
Rust batch (7), benchmark/language checks (3), C batch (1), and Python wheel tests (18) pass. Refurb now returns normal diagnostics; I am checking them against the declared base before any change.
