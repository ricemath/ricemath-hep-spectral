I will check the retained verification findings and package-test failures.
I will keep the authorized plan sentence correction and its regression test.
I will repair tests that require files absent from the packaged crate.
I will run focused checks with mw-test; merge tests own the full gate.
The checkout verification tests pass. Three retained tests require files omitted from the crate package; I will move them to the excluded repository suite and preserve their assertions.
A package-layout replay reproduced all three NotFound failures before repair. The checks are now in shared_workflows.rs. The first focused compile exposed redundant fs qualifications; I changed the moved checks to use that suite's existing read helper.
The repaired checkout sverif suite passes 61 tests. I am checking the moved repository contracts and energy-loss regression separately. The actual unpacked crate needs workspace isolation in this checkout; its temporary harness now has the same dependency patch as the gate.
Validation passed: checkout sverif 61, shared_workflows 10, energy_loss 9; the unpacked crate sverif replay passed 61. Focused Clippy, formatting, and diff checks passed. The authorized PLAN.md sentence correction and all three active repository assertions remain. Full gate belongs to merge tests. Work is complete.
