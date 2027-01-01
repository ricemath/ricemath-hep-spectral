I will inspect the retained Blood implementation and reproduce the package failures.
I will preserve the package scope and keep compiler checks offline and resource limited.
I will correct the smallest cause and run focused Rust, Blood and document checks.
The full gate is reserved for the factory, as required by this task.
The review failures occur in the unpacked Rust crate, which does not contain blood/. I will use the existing repository-test requirement flag and make missing-file reads fail clearly.
The checkout tests passed before the fix. The test now distinguishes a Cargo archive from an incomplete checkout and reports unreadable files. Native Blood tests are running from a clean target copy.
Focused Cargo tests pass with repository checks required. The mw-test wrapper uses an unsupported Cargo option; I use Cargo directly. User-page checks pass; basics reports an unrelated existing bibliography link.
All six native Blood error tests pass in 1–2 ms each. After the prescribed bibliography generation, basics and lint standard v1 pass. Archive regression and missing-source guard checks are running.
Blood check and lint pass. Nine focused Rust tests and Clippy pass. The supplied base object is unavailable locally, so the archive regression will recreate the retained missing-file behavior in the disposable copy.
Correction: the supplied base object exists, but has no tests/blood_package.rs. The archive copy also needs an empty workspace table to prevent parent-workspace discovery; only the disposable manifest changes.
The archive regression reproduced all three failures. The corrected archive tests pass without Python, Node or Git; the required-repository flag rejects missing Blood sources. All work is complete; the full gate remains for the factory.
