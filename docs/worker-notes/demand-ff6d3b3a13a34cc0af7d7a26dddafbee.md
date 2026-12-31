I will complete the number forms for the ten assigned modules.
I will read each function before choosing exact arithmetic and fill complete examples.
I will update readers only to exclude generated forms and keep handwritten checks intact.
I will run focused tests and lint checks. The whole gate is reserved for merge tests.
The lists are generated and examples are filled. The test wrapper selected no Rust files and passed a pytest option to cargo; I will disable that selection for explicitly named Rust tests.
The transverse ratio wrapper imports a nonexistent module item Fn. I disabled that generated form as the task directs and recorded its reason. Citation scanning now skips only src/generated, with a regression for handwritten ratio names.
Generated tests passed, but strict clippy rejected unused f32 buffers for eight ratio forms. I disabled those forms with reasons, kept four supported ratios, and updated the Go reader to discover generated declarations.
The generator check, citation check, fixture hashes and lint self-test pass. I added exact-input and short-work regressions, corrected a test type annotation, and started the existing recipe and bit-preservation tests.
The citation regression passes and the Go coverage test passes for its package. A broader Go invocation also tried cgo, whose static C library is not built here; the focused package test avoids that unrelated build. One new short-work assertion needs the actual shared helper error type.
All fifteen focused existing Rust test targets passed in 45 seconds, including old-bit checks. The new short-work test now checks InvalidInput naming work, as the shared number helper specifies. The repository-only check skips when tools are absent from a packaged crate.
Final: all task edits are written. Number-form, bibliography, fixture, specification, language, Rust format, strict clippy, lint and ruff checks pass. New tests, focused recipe tests, C export coverage and Go coverage pass. The whole gate remains reserved for merge tests. Nine generator-failing ratio forms are disabled with reasons in their lists.
The optional Go staticcheck first failed because its default cache is read-only. I retried with XDG_CACHE_HOME in writable temporary storage. The focused Go test and go vet already passed.
Final verification: Go staticcheck passed with the temporary cache. Parts and diff checks pass. Work is complete; the merge tests must run the whole gate.
