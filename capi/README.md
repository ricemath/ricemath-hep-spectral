# C library

The C header is `include/ricemath_hep_spectral.h`. The page `docs/c-api.md` has the full reference.

## Number types

Each function has the form `NAME_f32`: it takes and gives `float`. A function with a real number as input also has `NAME_ratio` and `NAME_i64`.

`NAME_ratio` takes the struct `rm_ratio { int64_t num; int64_t den; }` for each real number. `NAME_i64` takes an `int64_t`. Use `_i64` when a whole number can be large: C changes an `int64_t` to `double` with no message, also above 2^53, and the value changes. The `_i64` form gives an error for such a value. An `int32_t` goes into `_i64` with no loss.

Each form rounds a ratio one time to `double`. A ratio with the denominator 0 is an error. A result is what the plain function gives: it is `double` or `size_t`, not an `rm_ratio`. The `Langaus` fields keep `double`.

See `docs/c-api.md` for a complete program with its output.

The forms `_ratio` and `_i64` are written by `tools/gen_c_forms.py` into `src/forms.rs`.

These functions have no such form, because the form needs a copy of a list and the library does not allocate:

- `apply_filter`: no `_ratio`
- `apply_filter`: no `_i64`
