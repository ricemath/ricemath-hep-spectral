Read the plan and source rules before changes.
Resolve the review finding by keeping the uncertainty additions in allowed files.
Preserve the existing acceptance tests and fixture data.
Run focused tests and the project gate to check the result.
The scope check failed: the seed module held the new uncertainty function. Moved it and its private helpers to image.rs and restored the seed bytes. The 11 focused tests passed before the move; run them again and run the gate next.
The restored module matches the seed byte for byte. All 11 focused tests passed after the move. Gate lint, workspace tests and doc tests passed; the remaining build checks are running.
Complete: fox_wolfram_u, gradient and Legendre helpers now live in image.rs with local vector helpers. The export is updated. The seed module is restored. Focused tests passed and tools/gate.sh exited 0 with GATE GREEN.
