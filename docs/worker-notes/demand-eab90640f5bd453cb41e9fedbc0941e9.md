I will add the exact-number checker and its in-memory self-tests.
I will derive the scope from tracked hand-written Rust files without changing library code.
I will add the gate part and documents, then run the focused checks and Ruff.
The full gate belongs to merge tests and will not run in this session.
The required self-tests pass after the initial failing test. The lexer skips nested comments and Rust literals; exactness uses rational arithmetic. I am verifying the scope counts and edge cases before adding the documents.
The scan found the expected 12 passing hand-written files and four refused literals in three excluded files. The scope, gate part, two repository rules, and arithmetic guide are now written; library sources are unchanged.
Expanded lexer edge cases pass. Isolated CLI checks reject the rounded fraction with the exact line diagnostic, accept its integer fraction, and reject missing files and directories. The focused gate part passes; the full gate remains for merge tests.
