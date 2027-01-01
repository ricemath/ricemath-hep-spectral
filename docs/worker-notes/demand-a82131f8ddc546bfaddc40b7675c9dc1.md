Implement the fourteen private Blood elementary math ports from locked libm sources.
Inspect existing kernels, source licences and Blood tests first.
Preserve exact bits and record any compiler limitation or necessary omission.
Run focused Blood, Rust and source/list checks; do not run the whole gate.
Source checks fail first as expected. Wrote elementary translations and explicit hypot omissions; next compile and repair syntax.
Local syntax fixes complete; generated exact-bit special-value, threshold, quadrant and domain probes from locked libm. Running native tests.
Thirty of 32 Blood tests passed. Corrected abs placement in atan2 translations; prefixed private elementary names to preserve the existing refusal checker.
Native source boundaries pass. Started full offline Rust workspace tests and the isolated Blood gate step. Checking generation and test counts.
Corrected generator hook so all twelve new tests are present; running the 32-test native suite. Focused source/list/generator checks are in progress.
All generator, page, coverage, source-list, provenance, exact-number, notice and lint checks pass. Added elementary constant comparisons; next fresh Blood gate and notice-copy tests.
Fresh Blood run includes all 32 tests. Strengthened source constant check; fixed its multiline-array parser. No compiler fault found.
Fresh isolated Blood gate: 32/32 executed and passed, zero lint findings, replay and all corruptions pass. Rust workspace: 742 passed, 1 ignored. Compact generated rows to keep the shared line budget.
Go licence test itself passed; broad ./... also selected cgo, whose release archive is absent. Building that archive before retry. Source test now excludes upstream test-only tolerance constants.
Source and constant checks now pass. All requested ports are written except documented hypot/hypotf omissions for unavailable sqrt kernels. Running final fresh gate step and provenance checks.
