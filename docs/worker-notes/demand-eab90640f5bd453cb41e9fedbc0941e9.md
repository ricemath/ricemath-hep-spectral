I will add the exact-number checker and its in-memory self-tests.
I will derive the scope from tracked hand-written Rust files without changing library code.
I will add the gate part and documents, then run the focused checks and Ruff.
The full gate belongs to merge tests and will not run in this session.
The required self-tests pass after the initial failing test. The lexer skips nested comments and Rust literals; exactness uses rational arithmetic. I am verifying the scope counts and edge cases before adding the documents.
