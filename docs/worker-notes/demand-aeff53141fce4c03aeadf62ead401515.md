# Worker notes: HEPSPECTRAL-PAGE-SAYS-HOW-TO-SWITCH-STD-OFF

- Plan: add a "no standard library" Cargo.toml line (version 0.1.0, default-features = false) to README.md Install section and the crate doc of src/lib.rs.
- Feature facts: Cargo.toml has `default = ["std"]` and `std = []`; src/ has no cfg(feature = "std"). No other features exist, so no other feature sentence is needed.
- Proof: build a small path-dependency crate in /tmp for thumbv7em-none-eabihf (installed) with default-features = false.
- Then run tools/gate.sh and record GATE GREEN.
- 10:28 edits done (README, lib.rs doc, CHANGELOG); probe crate built for thumbv7em. Running gate next.
- 2026-12-28T16:30:03Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:31:04Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:32:05Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:33:06Z launcher: no commit for 60 s; 304 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:34:07Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:35:08Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:36:09Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:37:09Z launcher: no commit for 60 s; 547 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:38:10Z launcher: no commit for 60 s; 608 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:39:11Z launcher: no commit for 60 s; 669 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:40:12Z launcher: no commit for 60 s; 729 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:41:13Z launcher: no commit for 60 s; 790 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
- 2026-12-28T16:42:13Z launcher: no commit for 60 s; 851 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-aeff53141fce4c03aeadf62ead401515.md, src/lib.rs.
