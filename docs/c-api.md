# C API

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-hep-spectral/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-hep-spectral/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-hep-spectral/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-hep-spectral/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-hep-spectral/blob/main/blood/README.md)

The C API provides static and shared libraries.

## Install

Build the static and shared libraries with:

```sh
cargo build --offline --release -p ricemath-hep-spectral-capi
cc -std=c99 -I capi/include capi/examples/basic.c \
  target/release/libricemath_hep_spectral_capi.a -ldl -lpthread -lm -o example
./example
```

The shared library has the same symbols. Use `-L target/release
-lricemath_hep_spectral_capi`. Set the loader search path for your application.
The library records its own short name (`libricemath_hep_spectral_capi.so` on Linux, `@rpath/libricemath_hep_spectral_capi.dylib` on macOS), so a program finds it in a folder on the search path, or through an rpath that you set, not in the build folder.
The C99 header also works with C++11.

## Types and buffers

Each function has the prefix `rm_hepspectral_`. The name without a suffix uses
`double`. The suffix `_f32` uses `float`. The argument structure ends in `64` or
`32`. For example, `SmearU64` holds the arguments of `rm_hepspectral_smear_u`.
All functions return `int32_t`. All lengths and counts use `size_t`, the C type
of Rust `usize`. No exported function uses a 128-bit integer or returns text.
The sealed Rust `Float` trait maps to `double` and `float`. It has no C export.

`Input64` is a pointer to `len` initialized doubles. `Triples64` is a pointer
to `len` arrays of three doubles. `Output64` has `data`, `staging`, and `len`.
Both pointers must refer to `len` initialized doubles. Use zero to initialize
each output buffer. The `32` types use floats with the same layout.
A null slice pointer is valid only when its length is zero. A scalar result
pointer is required. A null callback is an error.

All ranges must be live and aligned for the call. Each writable range must be
disjoint from every other range. Read-only input ranges can overlap each other.
These rules apply to staging, scalar results, and error detail too. A pointer
check cannot establish whether memory is live. The caller must ensure this.

The boundary copies each output into its staging buffer. It calls Rust with the
staging buffers. It copies them back only on success. Thus an error leaves all
`data` buffers, scalar results, and Rust scratch buffers unchanged. Staging
contents are unspecified after a call. Each staging buffer has the same length
as its output. No allocation is needed. The library has no thread-local state.
Calls with separate writable buffers can run on separate threads.

Callbacks get the coordinate and a `void *context`. `Phi64` returns `Pair64`
with real and imaginary parts in `first` and `second`. `Integrand64` returns a
double. Their `32` forms use floats. Callbacks must return normally. They must
not unwind, use `longjmp`, or access writable buffers during the call.
The boundary catches an unexpected Rust unwind and returns status 5. It uses
no allocation on a normal call. A process abort cannot be caught.

`Langaus64` has `location`, `width`, and `sigma`. `Limits64` has `tolerance`,
`t_max`, and `max_panels`. `Inverted64` has `value` and an absolute `error`
estimate. `Pair64` has `first` and `second`. `Quad64` has `value` and `std_dev`,
each a pair. The `32` structures have the same fields.

## Functions

The table gives the name after the prefix. Each row has both float forms.
The generated header lists the exact fields of each argument structure.
The Rust function documents give the mathematical rules and input limits.

| Function | Inputs and units | Result |
|---|---|---|
| `fox_wolfram` | `momenta`: three momentum components per particle | `out`: dimensionless normalized moments, starting at order zero |
| `fox_wolfram_u` | `momenta`, `std_dev`: triples in momentum units | `out`, `out_std_dev`: moments and standard uncertainties |
| `smear_scratch_len` | `n`, `step`, `resolution`: count and grid units | `result`: scratch element count |
| `smear_kernel_scratch_len` | `n`, `kernel_len`: element counts | `result`: scratch element count |
| `smear` | `density`, `step`, `resolution`: density and coordinate units | `out`: density on the same grid; `scratch`: work |
| `smear_u` | Same inputs and `std_dev` in density units | `out`, `out_std_dev`, `scratch` |
| `smear_kernel` | `density`, odd centered `kernel`: samples and dimensionless weights | `out`: weighted samples; `scratch`: work |
| `smear_kernel_u` | Same inputs and `std_dev` in sample units | `out`, `out_std_dev`, `scratch` |
| `langaus_pdf` | `x`, `parameters`: coordinate units | `result`: density in inverse coordinate units |
| `langaus_cdf` | `x`, `parameters`: coordinate units | `result`: dimensionless distribution |
| `langaus_mode` | `parameters`: coordinate units | `result`: coordinate of the density maximum |
| `langaus_pdf_u` | `x`, `parameters`, `std_dev`: exact coordinate and parameter uncertainties | `result`: pair of density and its standard uncertainty |
| `langaus_cdf_u` | Same inputs as `langaus_pdf_u` | `result`: pair of distribution and its standard uncertainty |
| `compound_poisson_scratch_len` | `n`, `single_len`: element counts | `result`: scratch element count |
| `compound_poisson` | `mean`: dimensionless Poisson mean; `single`: deposit probabilities | `out`: sum probabilities; `scratch`: work |
| `compound_poisson_panjer` | `mean`, `single` as above | `out`: sum probabilities by recursion |
| `compound_poisson_u` | `mean`, `single`, `std_mean`, `std_single` in their input units | `out`, `out_std_dev`, `scratch` |
| `density_at` | `phi`, `context`, `x`, `limits`: characteristic function, coordinate, and integration limits | `result`: density and absolute error estimate |
| `distribution_at` | Same inputs as `density_at` | `result`: distribution and absolute error estimate |
| `wiener_deconvolve` | `data`, `response`, `noise_power`, `signal_power`: samples, response, and power spectra | `out`: deconvolved samples; `scratch`: work |
| `wiener_deconvolve_u` | Same inputs and `std_dev` in sample units | `out`, `out_std_dev`, `scratch` |
| `optimal_filter` | `pulse`, `slope`, `covariance`: pulse template, time derivative, and sample covariance | `amplitude_weights`, `time_weights`, `work`; `result`: pair of variances |
| `apply_filter` | `samples`, `amplitude_weights`, `time_weights` | `result`: pair of amplitude and amplitude times time |
| `apply_filter_u` | Same inputs and `std_dev` in sample units | `result`: `Quad` with value pair and standard uncertainty pair |
| `jet_image_filter` | `image`, `shape`, `kernel`, `kernel_shape`: row-major pixels, dimensions, weights, and kernel dimensions | `out`: filtered pixels; `scratch`: work |
| `jet_image_filter_u` | Same inputs and `std_dev` in pixel units | `out`, `out_std_dev`, `scratch` |
| `transverse_momentum` | `f`, `context`, `q`, `step`, `terms`: radial integrand, positive inverse radius, quadrature step, and count | `result`: Bessel integral and absolute error estimate |
| `beam_tune` | `turns`, `work`: equally spaced real samples and workspace | `result`: cycles per turn, between zero and one half |
| `beam_tune_u` | Same inputs and `std_dev` in sample units | `result`: pair of tune and its standard uncertainty |
| `thrust` | `momenta`: triples in one momentum unit (at most 24) | `out`: 12 numbers: thrust, axis, major, major axis, minor, minor axis |
| `thrust_u` | `momenta`, `std_dev`: triples | `out` as `thrust`; `out_std_dev`: 1 number |
| `sphericity` | `momenta`: triples | `out`: sphericity, aplanarity, 3 eigenvalues |
| `sphericity_u` | `momenta`, `std_dev`: triples | `out` as `sphericity`; `out_std_dev`: 2 numbers |
| `linear_tensor` | `momenta`: triples | `out`: C, D, 3 eigenvalues |
| `linear_tensor_u` | `momenta`, `std_dev`: triples | `out` as `linear_tensor`; `out_std_dev`: 2 numbers |
| `event_isotropy_work_len` | `particles`: count | `result`: `2 * particles` |
| `event_isotropy` | `momenta`, `ring_points` (1 to 65536), `work` of `work_len` numbers | `out`: one number, radians |

For `optimal_filter`, `time_weights` estimates amplitude times time. Its variance
has the square of those units. The amplitude variance has squared amplitude units.
For image filters, rows have zero padding and columns wrap. For smearing, weights
outside the grid are lost. The input grid step and resolution use the same unit.

## Number types

Each function has the form `NAME_f32`: it takes and gives `float`. A function with a real number as input also has `NAME_ratio` and `NAME_i64`.

`NAME_ratio` takes the struct `rm_ratio { int64_t num; int64_t den; }` for each real number. `NAME_i64` takes an `int64_t`. Use `_i64` when a whole number can be large: C changes an `int64_t` to `double` with no message, also above 2^53, and the value changes. The `_i64` form gives an error for such a value. An `int32_t` goes into `_i64` with no loss.

Each form rounds a ratio one time to `double`. A ratio with the denominator 0 is an error. A result is what the plain function gives: it is `double` or `size_t`, not an `rm_ratio`. The `Langaus` fields keep `double`.

```c
#include "ricemath_hep_spectral.h"
#include <stdio.h>

int main(void)
{
    size_t out = 0;
    Detail detail = {0};
    SmearScratchLen32 f = {4, 1.0f, 0.0f, &out};
    SmearScratchLenRatio r = {4, {3, 3}, {0, 5}, &out};
    SmearScratchLenI64 i = {4, 9007199254740993LL, 0, &out};
    int32_t status = rm_hepspectral_smear_scratch_len_f32(f, &detail);
    printf("f32: status %d, length %zu\n", (int)status, out);
    status = rm_hepspectral_smear_scratch_len_ratio(r, &detail);
    printf("ratio: status %d, length %zu\n", (int)status, out);
    i.step = 9007199254740992LL;
    status = rm_hepspectral_smear_scratch_len_i64(i, &detail);
    printf("i64: status %d, length %zu\n", (int)status, out);
    i.step = 9007199254740993LL;
    status = rm_hepspectral_smear_scratch_len_i64(i, &detail);
    printf("i64 above 2^53: status %d\n", (int)status);
    return 0;
}
```

```text
f32: status 0, length 16
ratio: status 0, length 16
i64: status 0, length 16
i64 above 2^53: status 1
```

These functions have no such form, because the form needs a copy of a list and the library does not allocate:

- `apply_filter`: no `_ratio`
- `apply_filter`: no `_i64`

The functions that the list `docs/number-forms.tsv` marks with `-` have no form in any language.

## Uncertainties

The errors of distinct samples are independent. `std_dev` contains one finite,
nonnegative standard uncertainty for every sample, or one value for all samples.
Fox-Wolfram uses one triple per particle, or one triple for all particles.
The kernel, response, weights, and grid are exact. Linear propagation gives exact
variances. Nonlinear propagation uses first derivatives. This applies to Landau
parameters, Poisson parameters, event shapes, and beam tune. The value part has
the same bits as the Rust result. Zero input uncertainties give zero output
uncertainties. Each C export uses the matching Rust uncertainty function.
For compound Poisson, use `std_mean` and `std_single`; invalid values name
`std_dev` in the error detail.

## Errors

| Status | Meaning |
|---|---|
| 0 | Success |
| 1 | Invalid input, unaligned pointer, or buffer overlap |
| 2 | Wrong length or a pointer range that is too large |
| 3 | Numeric overflow |
| 4 | Required null pointer or null callback |
| 5 | Internal error or caught Rust panic |

The optional final argument is `Detail *detail`. On a reported error, `kind`
has the status, `name` has the argument name, and `reason` has the rule. The
`name_len` and `reason_len` fields give the needed UTF-8 byte lengths. The inline
arrays have room for all current messages. They are padded with zero bytes.
On success the detail has kind zero and empty text.
If the detail pointer is invalid, or writable ranges overlap, only the status
is returned. The detail is not written, so an aliased output stays unchanged.
Length errors use the reason `incorrect length`. The Rust error's expected and
found counts are not part of this ABI.

## Prebuilt archives

You do not need a Rust toolchain. Each tag that starts with `v` or `c-v` makes a
release with one archive for each platform and a `SHA256SUMS` file.

Platforms:

- Linux x86_64 and aarch64 (`tar.gz`)
- macOS x86_64 and aarch64 (`tar.gz`)
- Windows x86_64 and aarch64 (`zip`)

Archives, normal one first:

| Archive name ends with | Processor | Use |
| --- | --- | --- |
| the target name (no suffix) | any processor of the platform (baseline) | Recommended |
| `-x86-64-v3` | x86-64 with AVX2, BMI2 and FMA (x86-64-v3) | Linux and Windows x86_64 only |
| `-x86-64-v4` | x86-64 with AVX-512 (x86-64-v4) | Linux and Windows x86_64 only |

The level builds use `-C target-cpu=<level> -C target-feature=-fma`, so no fused
multiply-add can change a result bit. Before packing, the workflow replays the
fixtures on each build; the bits equal the baseline. A runner without AVX-512
builds the v4 archive but does not run it; the release text says so.

To see the level of your processor: on Linux, run `grep -o -w -E 'avx2|bmi2|fma|avx512f' /proc/cpuinfo | sort -u`
(v3 needs `avx2`, `bmi2` and `fma`; v4 also needs `avx512f`). On Windows, run in PowerShell
`[System.Runtime.Intrinsics.X86.Avx512F]::IsSupported` (and `Avx2`). When in doubt, use the normal archive.

Each archive holds `include/ricemath_hep_spectral.h`, the shared and the static
library in `lib/`, and the licence files. On Windows, `lib/` also holds the import
library `ricemath_hep_spectral_capi.dll.lib`.

Steps:

1. Download the archive of your platform and `SHA256SUMS` from the release.
2. Check it: `sha256sum -c --ignore-missing SHA256SUMS`.
3. Unpack it: `tar -xzf <archive>.tar.gz` (on Windows, unpack the `zip`).
4. Compile and link on Linux or macOS:
   `cc -std=c99 -I <dir>/include prog.c -L <dir>/lib -lricemath_hep_spectral_capi -lm -o prog`.
   Add `-ldl -lpthread` on Linux. Pass the `.a` file instead of `-l` to link the static library.
5. On Windows, link `ricemath_hep_spectral_capi.dll.lib` and put the DLL next to the program.

A manual start of the workflow builds and tests the archives but publishes nothing.

## Complete example

This is `capi/examples/basic.c`.

```c
#include "ricemath_hep_spectral.h"
#include <stdio.h>

int main(void)
{
    const double samples[] = {2.0, -0.5};
    const double amplitude[] = {1.0, 0.0};
    const double time[] = {0.0, -1.0};
    Pair64 result = {0.0, 0.0};
    const ApplyFilter64 args = {{samples, 2}, {amplitude, 2}, {time, 2}, &result};
    if (rm_hepspectral_apply_filter(args, NULL) != RM_HEPSPECTRAL_OK) {
        return 1;
    }
    printf("%.1f %.1f\n", result.first, result.second);
    return 0;
}
```

Output:

```text
2.0 0.5
```

## Forms with uncertainty that are not in this language yet

| Function | Reason |
| --- | --- |
| `langaus_mode_u` | Not exported. The C form comes with its own task. |

## Release notes

- 0.1.0: first version. Not published yet. See [the changelog](https://github.com/ricemath/ricemath-hep-spectral/blob/main/CHANGELOG.md).

## Technical notes

The gate checks the source and its output.

Run `python3 tools/gen_capi.py` after an export changes. Run
`python3 tools/gen_capi.py --check` to check the committed header.
Run `tools/gate.sh` for fixture replay, C99 smoke, four-thread checks, the
example, both Rust precision variants, and the project checks.

### Fixture results file

The program `wasm/examples/fixture_results.rs` prints the results of the Rust core for every
row of `tests/fixtures/values.tsv`. Run it from the repository root:

```sh
cargo run --offline --locked --quiet -p ricemath-hep-spectral-wasm --example fixture_results
```

The replay rows of other languages compare their result bits with this file. The output has
no random numbers, no time and no paths.

Each `R` line has eight fields that tabs separate:
`R`, type, function number, `name:case`, arguments, results, status, detail.

- Type is `f64`, `f32`, or `text` (a function with text or integers only).
- Function number is the position of the function name in the sorted list of the names in the
  fixture file, from 0.
- `name:case` is the function name, a colon, and the fixture case. The fixture file has no case
  names, so the case is the line number of the fixture row.
- Arguments and results are lists that commas separate. A floating-point number is its bits
  as 16 (f64) or 8 (f32) hexadecimal digits. An integer is `i` and its decimal digits. A text
  is `t` and its UTF-8 bytes as hexadecimal digits. A complex number is two numbers. A slice
  argument is `n` and its length, then its elements. An empty list is `-`.
- Status is the C status number. 0 is success.
- Detail is the content of the `name` field of the C `Detail`, or `-` when the status is 0.

The last line is `END` and the number of `R` lines. The program also checks each result against
the fixture value at the tolerance of the Rust tests, and ends with a failure status when one
does not agree. A fixture row that no public Rust function can run goes in the constant
`EXCEPTIONS` with its reason. The list is empty now.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
