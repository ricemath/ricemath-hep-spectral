I will inspect the retained Blood implementation and reproduce the package failures.
I will preserve the package scope and keep compiler checks offline and resource limited.
I will correct the smallest cause and run focused Rust, Blood and document checks.
The full gate is reserved for the factory, as required by this task.
The review failures occur in the unpacked Rust crate, which does not contain blood/. I will use the existing repository-test requirement flag and make missing-file reads fail clearly.
The checkout tests passed before the fix. The test now distinguishes a Cargo archive from an incomplete checkout and reports unreadable files. Native Blood tests are running from a clean target copy.
Focused Cargo tests pass with repository checks required. The mw-test wrapper uses an unsupported Cargo option; I use Cargo directly. User-page checks pass; basics reports an unrelated existing bibliography link.
