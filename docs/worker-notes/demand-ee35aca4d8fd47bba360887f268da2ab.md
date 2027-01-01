I will continue the existing uncertainty forms and resolve the retained integration failures.
I will read the project rules and inspect the focused Excel and Python checks first.
I will preserve the task criteria and run the relevant gate steps without the whole gate.
The Excel test reproduced the stale count (35 versus 34); I updated the count and documented the existing mode uncertainty function in the function section.
The Python wheel check passes all 16 tests and prints PYTHON GREEN; no Python change is needed. Number-form and bibliography checks pass. The mw-test wrapper passed pytest collection flags to cargo, so I will use the project-native focused cargo commands.
The focused Rust energy-loss tests pass, including mode uncertainty value bits and slopes. The Excel metadata count now passes. The wasm module builds; the complete Excel test files and lint checks are running next.
All 19 Excel tests pass, including documentation and wrapper coverage. All 80 selected Rust tests pass, and C/wasm API coverage passes. ESLint, Prettier, TypeScript, metadata, manifest, Rust formatting, Clippy and lint standard v1 pass.
Final: the retained Excel failures are fixed and the Python wheel check is green. The full gate was not run, as required by this session; the factory must confirm GATE GREEN.
