Read the repository rules and the existing gate selector.
Add failing coverage for language paths, Rust tests, shared text, and unknown paths.
Change only review scope selection and keep the merge gate whole.
Run the selector self-test and focused repository checks.
Added regression cases first. The current selector fails Rust-test, text-only, and language-owned tool cases; next change path and step classification.
