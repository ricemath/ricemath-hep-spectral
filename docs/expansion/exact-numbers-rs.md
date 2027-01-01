# Exact numbers in Rust

An exact number has no measurement in it. Integers, fractions of integers,
mathematical constants and numbers defined by a standard are exact.
Round an exact number to the float type once only.

## Arithmetic rules

- a. Write a fraction as two integers and one division in the float type.
  Use `1.0 / 3.0`, never `0.3333333333333333`.
- b. Combine exact factors before rounding. Write `(2/3) * (9/4)` as `3/2`.
- c. Use the fewest roundings. For `1/q`, divide by the integer: `x / 3.0`.
  For other fractions, multiply by one constant.
- d. Use a product or `powi` for an integer exponent. Use `sqrt` for `1/2`
  and `cbrt` for `1/3`. For another fixed `p/q`, use `pow` with one constant.
- e. Get mathematical constants from `core::f64::consts` or
  `core::f32::consts`. Otherwise, use one constant with 17 significant
  digits and a comment with its exact formula. A number defined by a
  standard has all its digits. These rules do not permit a new source
  that the repository source rules forbid.
- f. Write a power of ten as `1eN`, where N is zero or positive.
  Divide instead of using a negative power: `x / 1e7`.
- g. A measured, fitted or chosen number is not exact. Write it as the
  source prints it and add a `cited` mark with the documentation source.

## Check and marks

Run `python3 -I tools/check_exact_numbers.py` from the repository root.
The gate runs its in-memory self-test first, then checks the scope.
The check uses exact rational arithmetic. It accepts a decimal literal
whose reduced denominator is one or a power of two. It does not verify
algebraic rewrites, the use of `pow`, or the meaning of a citation.
Review must enforce the arithmetic rules and the purpose of each mark.

The check ignores comments, strings, raw strings and character literals.
It handles nested block comments and leaves Rust lifetimes as code.
It stops at a line whose code is `#[cfg(test)]`.
Integers, base-prefixed integers, tuple indices, ranges and integer method
calls are not decimal literals.

A mark must start the text of a `//` comment. Spaces before it are allowed.
Each opening mark needs text after the colon. A missing reason or source
is an error. Marks inside strings or block comments have no effect.

- `// cited: <source>` covers its line. Use it for a measured, fitted or
  chosen number. The source cites its documentation.
- `// cited-begin: <source>` starts a region for those numbers.
  `// cited-end` ends that region.
- `// exact-ok: <reason>` covers its line. Use it only for a tolerance or
  an algorithm limit. Never use it for a formula coefficient.
- `// exact-ok-begin: <reason>` starts a region only for a table of
  mathematical constants under rule e. Give the formula or generator
  in the reason. `// exact-ok-end` ends that region.

For an unmarked, inexact decimal literal the check exits 1 and prints:

```text
<file>:<line>: literal <literal> is not exact; use a fraction or mark
```

It also fails if a scope path is not a file. On success it prints
`check_exact_numbers: ok`.

## Initial scope

`tools/exact_scope.txt` lists 12 passing, hand-written Rust source files.
The list is sorted. This task changes no library source or result bit.
A task that adds a source file with new functions must add its path.

The other three hand-written source files have four refused literals:

| File | Refused literals |
| --- | ---: |
| `src/energy_loss.rs` | 1 |
| `src/inversion.rs` | 2 |
| `src/transverse.rs` | 1 |

Those files stay outside the scope for a later task. The three files in
`src/generated/` also stay outside the scope. They are
`energy_loss.rs`, `pulse.rs` and `smear.rs`. Their decimal literals are
not part of the hand-written source count and were not checked.
