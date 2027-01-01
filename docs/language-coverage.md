# Language coverage

Each language folder has each function of the C header `capi/include/ricemath_hep_spectral.h`, under its own spelling of the name. The table below lists the functions that a language does not have under the name of the C function, with the reason. A language that has no 32-bit numbers has no `_f32` function. Ada puts the Langaus functions in the package `Energy_Loss`. The list `tools/language_gaps.txt` has the functions that are not written yet; it only becomes shorter. `tools/check_language_functions.py` checks all this, and the gate runs it.

| language | function | reason |
|---|---|---|
| python | density_at_f32 | The ctypes callback adapter carries f64 pairs only. The table has no f32 form. |
| python | distribution_at_f32 | The ctypes callback adapter carries f64 pairs only. The table has no f32 form. |
| python | compound_poisson_scratch_len_f32 | This count-only function has no real input and uses the plain name. |
| python | smear_kernel_scratch_len_f32 | This count-only function has no real input and uses the plain name. |
| python | event_isotropy_work_len_f32 | This count-only function has no real input and uses the plain name. |
| r | *_f32 | R has no 32-bit number type: all numbers are double. |
| excel | *_f32 | Excel has no 32-bit number type: all numbers are double. |
| excel-xll | *_f32 | Excel has no 32-bit number type: all numbers are double. |
| fortran | *_f32 | The wrapper uses double precision only (`hs_dp`, fortran/README.md). |
| excel | density_at | The add-in has no entry for this function (excel/generated/functions.json). |
| excel | distribution_at | The add-in has no entry for this function (excel/generated/functions.json). |
| excel | transverse_momentum | The add-in has no entry for this function (excel/generated/functions.json). |
| excel-xll | density_at | The XLL has no entry for this function (excel-xll/src/udf_list.h). |
| excel-xll | distribution_at | The XLL has no entry for this function (excel-xll/src/udf_list.h). |
| excel-xll | transverse_momentum | The XLL has no entry for this function (excel-xll/src/udf_list.h). |
| ada | langaus_cdf | the name is `Energy_Loss.Cdf` |
| ada | langaus_cdf_u | the name is `Energy_Loss.Cdf_U` |
| ada | langaus_pdf_u | the name is `Energy_Loss.Pdf_U` |
| ada | langaus_cdf_f32 | the name is `Energy_Loss.Cdf` (generic over the real type) |
| ada | langaus_cdf_u_f32 | the name is `Energy_Loss.Cdf_U` (generic over the real type) |
| ada | langaus_pdf_u_f32 | the name is `Energy_Loss.Pdf_U` (generic over the real type) |
<<<<<<< HEAD
| ada | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| cobol | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| csharp | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| excel | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| excel-xll | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| fortran | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| go | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| java | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| matlab | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| perl | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| r | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| wasm | *_batch | The batch call is for Python and C callers that loop over a table; this wrapper calls the plain function for each row (docs/benchmarks.md). |
| wasm | *_ratio | The forms of this language come with its own task. |
| wasm | *_i64 | The forms of this language come with its own task. |
| python | *_ratio | The forms of this language come with its own task. |
| python | *_i64 | The forms of this language come with its own task. |
=======
| wasm | *_len_f32 | The function takes counts and gives a count: it has no real number (docs/number-forms.tsv). |
| wasm | density_at_f32 | The list of number forms has no f32 form for a callback function; the module imports one f64 callback (`host_phi`). |
| wasm | distribution_at_f32 | The list of number forms has no f32 form for a callback function; the module imports one f64 callback (`host_phi`). |
>>>>>>> 2fb009249c50969cc6062ce1e53d66f61cae097a
| go | *_ratio | The forms of this language come with its own task. |
| go | *_i64 | The forms of this language come with its own task. |
| ada | *_ratio | The forms of this language come with its own task. |
| ada | *_i64 | The forms of this language come with its own task. |
| r | *_ratio | The forms of this language come with its own task. |
| r | *_i64 | The forms of this language come with its own task. |
| java | *_ratio | The forms of this language come with its own task. |
| java | *_i64 | The forms of this language come with its own task. |
| csharp | *_ratio | The forms of this language come with its own task. |
| csharp | *_i64 | The forms of this language come with its own task. |
| fortran | *_ratio | The forms of this language come with its own task. |
| fortran | *_i64 | The forms of this language come with its own task. |
| cobol | *_ratio | The forms of this language come with its own task. |
| cobol | *_i64 | The forms of this language come with its own task. |
| perl | *_ratio | The forms of this language come with its own task. |
| perl | *_i64 | The forms of this language come with its own task. |
| matlab | *_ratio | The forms of this language come with its own task. |
| matlab | *_i64 | The forms of this language come with its own task. |
| excel | *_ratio | The forms of this language come with its own task. |
| excel | *_i64 | The forms of this language come with its own task. |
| excel-xll | *_ratio | The forms of this language come with its own task. |
| excel-xll | *_i64 | The forms of this language come with its own task. |

Rules of the names: the prefix `rm_hepspectral_` is removed; case and `_` do not count. A function that can have the ending `_u` (with an uncertainty), `_propagate` or `_f32` can have a short form of it. The functions `*_scratch_len` and `*_work_len` are not called by a user and need no entry.
