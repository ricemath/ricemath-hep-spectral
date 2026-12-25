# Language coverage: exceptions

`tools/check_language_functions.py` compares each language folder with the C header `capi/include/ricemath_hep_spectral.h`. This table lists each function that a language does not have under its own name, and the reason. The check fails when a reason is "not written yet" and when an entry is not necessary.

| language | function | other name or reason |
|---|---|---|
| python | *_f32 | Python numbers are 64-bit floats: the module has no 32-bit entry point. |
| wasm | *_f32 | JavaScript numbers are 64-bit floats: the module has no 32-bit entry point. |
| r | *_f32 | R has no 32-bit number type: all numbers are double. |
| excel | *_f32 | Excel has no 32-bit number type: all numbers are double. |
| excel-xll | *_f32 | Excel has no 32-bit number type: all numbers are double. |
| fortran | *_f32 | The wrapper uses double precision only (`hs_dp`, fortran/README.md). |
| excel-xll | apply_filter | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | apply_filter_u | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | beam_tune | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | beam_tune_u | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | compound_poisson | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | compound_poisson_panjer | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | compound_poisson_u | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | density_at | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | distribution_at | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | event_isotropy | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | fox_wolfram | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | fox_wolfram_u | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | jet_image_filter | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | jet_image_filter_u | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | langaus_mode | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | linear_tensor | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | linear_tensor_u | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | optimal_filter | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | smear | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | smear_kernel | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | smear_kernel_u | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | smear_u | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | sphericity | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | sphericity_u | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | thrust | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | thrust_u | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | transverse_momentum | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | wiener_deconvolve | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel-xll | wiener_deconvolve_u | The XLL lists the four Langaus value functions only (excel-xll/src/udf_list.h). |
| excel | density_at | The add-in has no entry for this function (excel/generated/functions.json). |
| excel | distribution_at | The add-in has no entry for this function (excel/generated/functions.json). |
| excel | transverse_momentum | The add-in has no entry for this function (excel/generated/functions.json). |
| fortran | apply_filter_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | beam_tune_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | compound_poisson_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | fox_wolfram_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | jet_image_filter_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | langaus_cdf_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | langaus_pdf_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | linear_tensor_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | smear_kernel_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | smear_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | sphericity_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | thrust_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |
| fortran | wiener_deconvolve_u | The routine of the base name has an optional std_dev argument; it gives the uncertainty form (fortran/README.md). |

Rules of the names: the prefix `rm_hepspectral_` is removed; case and `_` do not count; the `_u` form (with an uncertainty) is its own function. The functions `*_scratch_len` and `*_work_len` are not called by a user and need no entry. Go also accepts the prefix `Compute`, Cobol and Fortran the prefix `hs_`, Ada the package `Energy_Loss` for `langaus_*`.
