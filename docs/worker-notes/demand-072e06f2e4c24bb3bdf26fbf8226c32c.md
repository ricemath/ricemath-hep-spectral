Start: read AGENTS.md, check blood/hep_spectral state, port float/fox_wolfram/transverse.
Decision: hypot/hypotf are Not ported upstream -> fox_wolfram header-only file; transverse needs Inverted (later task) -> no file (option b); float.rs generic-only -> no file. Next: run tests.
Ran math_sources_test.mjs and blood_package: pass. blood check fails same with/without my file (pre-existing, private math_ names unbound in check package). Done.
