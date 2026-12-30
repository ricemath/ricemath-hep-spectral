# Changelog

- The test and wheel workflows call `platform-tests.yml` and `platform-wheels.yml` of this repository, not workflows of another repository.
- WebAssembly package `@ricemath/hep-spectral` in `wasm/` (not published).

## Unreleased

<<<<<<< HEAD:CHANGELOG.md
- A review (`SKYBUILD_REVIEW_BASE` set to the base commit) runs only the gate steps of the languages that changed (`tools/gate_scope.py`); the merge gate runs every step.
=======
<!-- parts -->
>>>>>>> 144a2a4c9a90eadc14e066ffd3cbd120fa476b8d:CHANGELOG.d/_frame.md
- The README and the crate text of `src/lib.rs` show the Cargo.toml line for a build without the standard library: `default-features = false`. The feature `std` is on by default and enables no code yet. The crate has no other feature.
- Proof run: a small crate outside the repository, with this crate as a path dependency and `default-features = false`, built for `thumbv7em-none-eabihf` with `cargo build --offline` (it built).
- The NuGet package `RiceMath.HepSpectral` is built and tested by `csharp/pack.sh` (run by the gate and by `nuget.yml`). It is not uploaded from this repository.
- Pages and gate steps for the Kotlin, PHP, Swift and Visual Basic packages (in preparation): `kotlin/`, `php/`, `swift/` and `vb/` each have a page; each gate step runs the `gate.sh` of its folder when it exists.
- The shared C library names itself by its file name (SONAME on Linux, `@rpath` install name on macOS), so a program finds it in its installed folder and not in the build folder.
- The compiled packages (wheel, npm package, C archive) carry NOTICE with the licence texts of the crates they contain; `tools/third_party_notices.py --write` writes the last section of NOTICE, and the gate runs it with `--check`. libm is MIT only.
- The library builds with Rust 1.85.0 (`rust-version` in `Cargo.toml`): `smear` uses a nested `if` instead of a let chain; `tools/gate.sh` runs `cargo check --lib` with that toolchain when it is installed (a fault when `CI=true`).
- User pages (`README.md`, the function guide and each language page) have a language line, a footer, the user-page mark and release notes; `docs/pages/under-construction.md` lists the languages with no folder; `tools/check_pages.py` checks them in the gate and `tools/user_pages.py` writes the line and the footer.
- The C smoke program (`capi/tests/smoke.c`) keeps its checks out of `assert` calls, so they run under NDEBUG too; the Windows build uses CreateThread.
- The platform workflow test follows the binfmt version step, which now runs `tools/binfmt_version.sh`.
- The gate and the platform workflow test the crate package as a user gets it: ten repository tests (and `tests/bibliography/`) are left out of `include`, and the unpacked package runs `cargo test` with no python3, node or git.
- The platform workflow's Alpine job finds the one `.crate` file with globbing on (`set +f` before the star, `set -f` only around the split of the optional flags), and the emulated job registers QEMU with `tonistiigi/binfmt --install all` before its tests and checks that s390x and powerpc64le have binfmt version 8 or later. `tests/platform_workflow.rs` checks both.

- The Python type check passes (`langaus_mode` narrows its result), and `tools/gate.sh` fails and names mypy when it is missing.
- Bibliography register in `docs/bibliography/`, method sections in `docs/methods/`, `tools/bibliography.py` and its gate step; the rustdoc of each public function has a `# References` part (doc comments only, no result changes).
- `tools/check_language_functions.py` compares each language folder with the functions of the C header, `docs/language-coverage.md` lists the exceptions, and `tools/gate.sh` runs the check and its self-test.
- When the Ada `gnatcheck` step fails, `tools/gate.sh` prints each finding of `gnatcheck.out` (file, line, column and rule text), or the gnatcheck output and the path it looked for; it deletes an old `gnatcheck.out` first.
- The Linux wheel jobs hand `target/` and `python/` back to the job user, the test command makes the reference data on its own line under `set -euo pipefail`, and `test_uncertainties` fails at once when the reference data is empty or a function has no line in it.
- A spec file in `spec/` for each public function, `tools/check_specs.py` to check them, and `docs/validation-report.json` that the gate makes again with `examples/validation_report.rs`.
- COBOL binding in `cobol/` for GnuCOBOL 3 or later: copybooks, a C shim over the C library, tests that replay the fixtures, and a user page (not published).
- Add `thrust`, `sphericity`, `linear_tensor` (C and D), `event_isotropy` of the transverse momenta, their `_u` forms where a first-order rule exists, and `event_isotropy_work_len` (Rust).
- Bindings for these event shape functions in C, C#, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and the Excel XLL.

## 0.1.0 - 2026-12-24

- Add `thrust`, `sphericity`, `linear_tensor` (C and D), `event_isotropy` of the transverse momenta, their `_u` forms where a first-order rule exists, and `event_isotropy_work_len` (Rust, Go, Ada, WebAssembly and Excel; see `docs/expansion/event-shapes-rs.md`).

- `smear`, `smear_kernel`, `compound_poisson` and their `_u` forms compute the sine and cosine of up to 64 twiddle factors once per stage instead of once per butterfly. The output bits are unchanged; a 1,024-point transform is about 2.4 times faster (see `docs/benchmarks.md`).

- The FFT of `smear` and `compound_poisson` computes the sine and cosine once per stage. The output bits do not change; see docs/benchmarks.md.
- Add prebuilt C library archives for Linux, macOS and Windows (x86_64 and aarch64) with checksums.
- Fortran binding in `fortran/` (iso_c_binding module, fpm package, fixture replay; not published).

- Add the typed ctypes Python package, offline wheel builder, and fixture replay.
- Check Python uncertainty results against direct Rust calls bit for bit.

- Add the Ogata transverse momentum integral with an error estimate.
- Add the Hann-windowed beam tune and its first-order sample uncertainty.

- Add circular Wiener waveform deconvolution and exact sample uncertainties.
- Add Cholesky pulse filters, full covariance variances, and fixed-weight sample uncertainties.

- Add Landau density and distribution with Gaussian resolution.
- Add independent parameter uncertainties and the most probable value.

- Add `smear` and `smear_kernel` for resolution smearing on a grid.
- Add `smear_u` and `smear_kernel_u` for independent sample uncertainties.
- Add `smear_scratch_len` and `smear_kernel_scratch_len` for buffer lengths.
- Add `compound_poisson`, `compound_poisson_panjer`, `compound_poisson_u` and `compound_poisson_scratch_len` for pileup energy.
- Add `density_at`, `distribution_at`, `Inverted` and `InversionLimits` for the inversion of characteristic functions.
- Add `jet_image_filter`, `jet_image_filter_u` and `fox_wolfram_u` for jet images and the uncertainty of the Fox-Wolfram moments.
- Seed: `fox_wolfram`, the error type, the fixtures and the gate.

- Add the C library, generated C99 header, fixture replay, thread checks, and C API guide.
