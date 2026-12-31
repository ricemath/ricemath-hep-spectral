# Worker notes
- Plan: choose langaus_pdf and langaus_cdf as the per-row functions (x over a table, shared parameters). Others take arrays or closures.
- Write src/batch.rs (langaus_pdf_batch, langaus_cdf_batch, BatchError), tests/batch.rs, docs/benchmarks.md section, changelog part, register entries.
- C and Python bindings: capi is a big macro with header parity tests; checked after the Rust part if turns remain.
- Done: Rust batch calls, tests, docs, changelog; C and Python bindings not written.
