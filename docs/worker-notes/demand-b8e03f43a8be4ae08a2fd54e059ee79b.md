Read the plan and the repository source rules first.
Check the retained fixture coverage test before edits.
Generate error rows with the oracle and keep language replay checks aligned.
Run the focused checks and the project gate. Record any failure and its cause.
The base has four error rows and an active coverage test. The exact ignored-test command fails on two other findings. Check all fixture families and replay paths next.
The expanded test failed on fox_wolfram as expected. Added six value-family cases and three shape-family cases in the generators. Rust and Go replays now check error kinds before values.
