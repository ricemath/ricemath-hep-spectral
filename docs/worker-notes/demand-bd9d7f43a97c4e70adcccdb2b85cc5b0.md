Plan: port src/pulse.rs to blood/hep_spectral/pulse.blood, tests, table, check. Start by reading AGENTS.md and existing blood files.
Reading done; hypot is Not ported so apply_filter_u is Not ported; port optimal_filter, apply_filter (+_f32).
pulse.blood written from template (/tmp/gen); checking compile; blood check reports check.blood unbound math_atan (pre-existing?)
pulse.blood compiles+committed; next pulse_tests.blood, example rows, check.blood rows, variants fix
pulse_tests pass; next example rows + check.blood
check.blood + example + variants patched; running gate blood step by hand
