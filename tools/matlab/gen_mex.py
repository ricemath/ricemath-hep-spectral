"""Generate the MATLAB/Octave MEX gateway table and wrappers from the C header.

Usage: gen_mex.py [--check | --list | --list-skipped]
With no option the files under matlab/generated/ are written.
"""

import difflib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_hep_spectral.h"
OUT = ROOT / "matlab" / "generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
SCALARS = {"double": "d", "float": "d", "size_t": "s"}
STRUCT_RE = re.compile(r"typedef struct (\w+) \{(.*?)\} \1;", re.DOTALL)
FUNC_RE = re.compile(
    r"^int32_t (rm_hepspectral_\w+)\((\w+) args, Detail \*detail\);$", re.MULTILINE
)
UNITS = {
    "n": "element count",
    "kernel_len": "element count",
    "single_len": "element count",
    "step": "grid units",
    "resolution": "grid units",
}


def parse_structs(text: str) -> dict:
    """Return {name: [(type, field)]} for every struct of the header."""
    structs = {}
    for name, body in STRUCT_RE.findall(text):
        fields = []
        for raw in body.split(";"):
            line = raw.strip()
            if line:
                ftype, fname = line.rsplit(None, 1)
                fields.append((ftype.strip(), fname.strip()))
        structs[name] = fields
    return structs


def flatten(structs: dict, name: str, prefix: str = "") -> list | None:
    """Flatten the input scalars of an argument struct; None if not scalar-only."""
    leaves = []
    for ftype, fname in structs[name]:
        if fname == "result":
            continue
        if ftype in SCALARS:
            leaves.append((prefix + fname, ftype, [fname]))
        elif ftype in structs and not prefix:
            sub = flatten(structs, ftype, "" if fname == "parameters" else fname + "_")
            if sub is None:
                return None
            leaves.extend((n, t, [fname, *p]) for n, t, p in sub)
        else:
            return None
    return leaves


def result_info(structs: dict, name: str) -> object:
    """Return (C type, field names) of the result pointer, or None."""
    for ftype, fname in structs[name]:
        if fname == "result":
            base = ftype.rstrip("* ").strip()
            if base in ("double", "float", "size_t"):
                return base, []
            if base.startswith("Pair"):
                return base, ["first", "second"]
    return None


def bind(text: str) -> tuple[list, list]:
    """Return (bound, skipped) lists of function descriptions."""
    structs = parse_structs(text)
    bound, skipped = [], []
    for cname, stype in FUNC_RE.findall(text):
        short = cname[len("rm_hepspectral_") :]
        leaves = flatten(structs, stype)
        res = result_info(structs, stype)
        if leaves is None or res is None:
            skipped.append(short)
        else:
            bound.append(
                {
                    "name": short,
                    "cname": cname,
                    "stype": stype,
                    "leaves": leaves,
                    "result": res,
                    "single": short.endswith("_f32"),
                }
            )
    return bound, skipped


def bind_all(text: str) -> tuple[list, list, list]:
    """Return (scalar bound, vector bound, skipped) function descriptions."""
    structs = parse_structs(text)
    bound, skipped = bind(text)
    vectors, rest = [], []
    for name in skipped:
        # The other languages get the batch calls with a later task.
        # These result pointers hold one value per input, not one scalar.
        if name in {"langaus_pdf_batch", "langaus_cdf_batch"}:
            rest.append(name)
            continue
        layout = vector_layout(structs, name, text)
        if layout is None:
            rest.append(name)
        else:
            vectors.append(layout)
    return bound, vectors, rest


def initializer(structs: dict, f: dict) -> str:
    """Build the C braced initializer of an argument struct."""
    index = {tuple(p): i for i, (_, _, p) in enumerate(f["leaves"])}

    def expr(i: int, ftype: str) -> str:
        if ftype == "size_t":
            return f"(size_t)in[{i}]"
        return f"(float)in[{i}]" if f["single"] else f"in[{i}]"

    def build(name: str, path: list[str]) -> str:
        items = []
        for ftype, fname in structs[name]:
            if fname == "result":
                items.append("&result")
            elif ftype in SCALARS:
                items.append(expr(index[(*path, fname)], ftype))
            else:
                items.append(build(ftype, [*path, fname]))
        return "{ " + ", ".join(items) + " }"

    return build(f["stype"], [])


# Rules of the caller buffers (docs/c-api.md and the Rust function documents). A text between
# two @ signs is a name: L_x is the length of slice x, S_x the value of count x, D_x the value
# of real x; B is 64 or 32; sfx is the export suffix. A buffer that no rule names has length 0.
SCRATCH_SMEAR = (
    "status = rm_hepspectral_smear_scratch_len@sfx@((SmearScratchLen@B@){ @L_density@, "
    "@D_step@, @D_resolution@, &tmp }, detail);"
)
SCRATCH_KERNEL = (
    "status = rm_hepspectral_smear_kernel_scratch_len@sfx@((SmearKernelScratchLen@B@){ "
    "@L_density@, @L_kernel@, &tmp }, detail);"
)
SCRATCH_POISSON = (
    "status = rm_hepspectral_compound_poisson_scratch_len@sfx@((CompoundPoissonScratchLen@B@){ "
    "@S_n@, @L_single@, &tmp }, detail);"
)
RULES = {
    "fox_wolfram": {"extra": ["orders"], "sizes": {"out": "@S_orders@"}},
    "fox_wolfram_u": {
        "extra": ["orders"],
        "sizes": {"out": "@S_orders@", "out_std_dev": "@S_orders@"},
    },
    "thrust": {"sizes": {"out": "12U"}},
    "thrust_u": {"sizes": {"out": "12U", "out_std_dev": "1U"}},
    "sphericity": {"sizes": {"out": "5U"}},
    "sphericity_u": {"sizes": {"out": "5U", "out_std_dev": "2U"}},
    "linear_tensor": {"sizes": {"out": "5U"}},
    "linear_tensor_u": {"sizes": {"out": "5U", "out_std_dev": "2U"}},
    "event_isotropy": {"sizes": {"out": "1U", "work": "2U * (@L_momenta@ / 3U)"}},
    "jet_image_filter": {"sizes": {"out": "@L_image@", "scratch": "@S_shape_2@"}},
    "jet_image_filter_u": {
        "sizes": {"out": "@L_image@", "out_std_dev": "@L_image@", "scratch": "@S_shape_2@"}
    },
    "compound_poisson": {
        "extra": ["n"],
        "pre": SCRATCH_POISSON,
        "sizes": {"out": "@S_n@", "scratch": "tmp"},
    },
    "compound_poisson_panjer": {"extra": ["n"], "sizes": {"out": "@S_n@"}},
    "compound_poisson_u": {
        "extra": ["n"],
        "pre": SCRATCH_POISSON,
        "sizes": {"out": "@S_n@", "out_std_dev": "@S_n@", "scratch": "tmp"},
    },
    "optimal_filter": {
        "sizes": {
            "amplitude_weights": "@L_pulse@",
            "time_weights": "@L_pulse@",
            "work": "@L_pulse@ * @L_pulse@ + 2U * @L_pulse@",
        }
    },
    "smear": {"pre": SCRATCH_SMEAR, "sizes": {"out": "@L_density@", "scratch": "tmp"}},
    "smear_u": {
        "pre": SCRATCH_SMEAR,
        "sizes": {"out": "@L_density@", "out_std_dev": "@L_density@", "scratch": "tmp"},
    },
    "smear_kernel": {"pre": SCRATCH_KERNEL, "sizes": {"out": "@L_density@", "scratch": "tmp"}},
    "smear_kernel_u": {
        "pre": SCRATCH_KERNEL,
        "sizes": {"out": "@L_density@", "out_std_dev": "@L_density@", "scratch": "tmp"},
    },
    "beam_tune": {"sizes": {"work": "@L_turns@"}},
    "beam_tune_u": {"sizes": {"work": "@L_turns@"}},
    "wiener_deconvolve": {"sizes": {"out": "@L_data@", "scratch": "6U * @L_data@"}},
    "wiener_deconvolve_u": {
        "sizes": {"out": "@L_data@", "out_std_dev": "@L_data@", "scratch": "6U * @L_data@"}
    },
}
WORK_BUFFERS = ("scratch", "work")
RESULT_KINDS = {"Pair": "p", "Quad": "q", "Inverted": "i"}
CALLBACKS = {"Phi": "phi", "Integrand": "real"}
ARRAY_RE = re.compile(r"(\w+)\[(\d)\]")


def type_kind(ftype: str) -> str:
    """Return the type name of a header type without pointer and precision suffix."""
    return re.sub(r"\d+$", "", ftype.rstrip("* ").strip())


def scalar_leaves(structs: dict, sname: str, prefix: str, path: tuple) -> list | None:
    """Return the scalar arguments of a nested struct, or None if it holds anything else."""
    leaves = []
    for ftype, fname in structs[sname]:
        if ftype in SCALARS:
            leaves.append((SCALARS[ftype], prefix + fname, (*path, fname)))
        elif ftype in structs:
            sub = scalar_leaves(structs, ftype, prefix + fname + "_", (*path, fname))
            if sub is None:
                return None
            leaves.extend(sub)
        else:
            return None
    return leaves


def layout_field(structs: dict, ftype: str, fname: str) -> tuple | None:
    """Classify one field of an argument struct as (what, value); None if unsupported."""
    kind = type_kind(ftype)
    count = ARRAY_RE.fullmatch(fname)
    plain = {"Input": "v", "Triples": "t"}
    if fname == "result":
        res = RESULT_KINDS.get(kind, "d" if kind in ("double", "float") else "")
        return ("result", res) if res else None
    if kind in plain:
        return ("args", [(plain[kind], fname, (fname,))])
    if ftype in ("double *", "float *"):
        return ("buf", fname)
    if fname == "work_len":
        return ("len", None)
    if kind in CALLBACKS:
        return ("callback", CALLBACKS[kind])
    simple = {"Output": ("buf", fname), "void *": ("skip", None)}
    if kind == "Output" or ftype == "void *":
        return simple[kind if kind == "Output" else ftype]
    return _layout_scalar(structs, ftype, fname, count)


def _layout_scalar(structs: dict, ftype: str, fname: str, count: re.Match | None) -> tuple | None:
    """Classify an array-count, scalar or nested-struct field; None if unsupported."""
    if count and ftype == "size_t":
        return ("args", _array_args(count))
    if ftype in SCALARS:
        return ("args", [(SCALARS[ftype], fname, (fname,))])
    if ftype not in structs:
        return None
    prefix = "" if fname == "parameters" else fname + "_"
    leaves = scalar_leaves(structs, ftype, prefix, (fname,))
    return None if leaves is None else ("args", leaves)


def _array_args(count: re.Match) -> list:
    """Return the size_t arguments of an array field such as name[3]."""
    name = count.group(1)
    return [("s", f"{name}_{i + 1}", (name, i)) for i in range(int(count.group(2)))]


def vector_layout(structs: dict, short: str, text: str) -> dict | None:
    """Describe a function with slice, buffer or callback arguments; None if unsupported."""
    base = short.removesuffix("_f32")
    stype = dict(FUNC_RE.findall(text))["rm_hepspectral_" + short]
    args, bufs, res_kind, callback = [], [], "", ""
    for ftype, fname in structs[stype]:
        got = layout_field(structs, ftype, fname)
        if got is None:
            return None
        what, value = got
        if what == "args":
            args.extend(value)
        elif what == "buf":
            bufs.append(value)
        elif what == "len":
            continue
        elif what == "result":
            res_kind = value
        elif what == "callback":
            callback = value
            args.append(("f", "f", (fname,)))
    rules = RULES.get(base, {})
    args.extend(("s", extra, (extra,)) for extra in rules.get("extra", []))
    return {
        "name": short,
        "cname": "rm_hepspectral_" + short,
        "stype": stype,
        "args": args,
        "bufs": bufs,
        "rets": [b for b in bufs if b not in WORK_BUFFERS],
        "res_kind": res_kind,
        "callback": callback,
        "single": short.endswith("_f32"),
        "rules": rules,
    }


def sub_names(template: str, f: dict) -> str:
    """Replace the @name@ marks of a buffer rule by C expressions."""
    names = {"B": "32" if f["single"] else "64", "sfx": "_f32" if f["single"] else ""}
    isc = isl = 0
    for kind, name, _ in f["args"]:
        if kind in "ds":
            names[f"S_{name}"] = f"(size_t)c->sc[{isc}]"
            names[f"D_{name}"] = f"(float)c->sc[{isc}]" if f["single"] else f"c->sc[{isc}]"
            isc += 1
        elif kind in "vt":
            names[f"L_{name}"] = f"c->sn[{isl}]"
            isl += 1
    return re.sub(r"@(\w+)@", lambda m: names[m.group(1)], template)


def init_item(f: dict, tables: tuple, ftype: str, fname: str, path: tuple) -> str | None:
    """Return the C initializer of one field; None for a nested struct."""
    ctype = "float" if f["single"] else "double"
    bits = "32" if f["single"] else "64"
    scalar_at, slice_at, buf_at = tables
    kind = type_kind(ftype)
    count = ARRAY_RE.fullmatch(fname)

    def scalar(where: tuple) -> str:
        i, how = scalar_at[where]
        if how == "s":
            return f"(size_t)c->sc[{i}]"
        return f"({ctype})c->sc[{i}]" if f["single"] else f"c->sc[{i}]"

    if fname == "result":
        return "&result"
    if fname == "work_len":
        return f"c->bn[{buf_at.get('work')}]"
    if ftype in ("double *", "float *"):
        return f"({ctype} *)c->buf[{buf_at.get(fname)}]"
    if count:
        parts = [scalar((*path, count.group(1), i)) for i in range(int(count.group(2)))]
        return "{ " + ", ".join(parts) + " }"
    fixed = {
        "Input": lambda: (
            f"{{ (const {ctype} *)c->sl[{slice_at.get(fname)}], c->sn[{slice_at.get(fname)}] }}"
        ),
        "Triples": lambda: f"{{ triples{slice_at.get(fname)}, c->sn[{slice_at.get(fname)}] / 3U }}",
        "Output": lambda: (
            f"{{ ({ctype} *)c->buf[{buf_at.get(fname)}], "
            f"({ctype} *)c->stage[{buf_at.get(fname)}], c->bn[{buf_at.get(fname)}] }}"
        ),
        "Phi": lambda: f"rm_cb_phi{bits}",
        "Integrand": lambda: f"rm_cb_real{bits}",
    }
    if kind in fixed:
        return fixed[kind]()
    if ftype == "void *":
        return "c->cb"
    return scalar((*path, fname)) if ftype in SCALARS else None


def vector_initializer(structs: dict, f: dict) -> str:
    """Build the C braced initializer of an argument struct with slices and buffers."""
    scalar_at, slice_at = {}, {}
    isc = isl = 0
    for kind, name, path in f["args"]:
        if kind in "ds":
            scalar_at[path] = (isc, kind)
            isc += 1
        elif kind in "vt":
            slice_at[name] = isl
            isl += 1
    tables = (scalar_at, slice_at, {name: i for i, name in enumerate(f["bufs"])})

    def build(sname: str, path: tuple) -> str:
        items = []
        for ftype, fname in structs[sname]:
            item = init_item(f, tables, ftype, fname, path)
            items.append(build(ftype, (*path, fname)) if item is None else item)
        return "{ " + ", ".join(items) + " }"

    return build(f["stype"], ())


def vector_text(structs: dict, f: dict) -> list[str]:
    """Return the C size function and call function of one vector export."""
    ctype = "float" if f["single"] else "double"
    bits = "32" if f["single"] else "64"
    rules = f["rules"]
    out = [
        f"static int32_t rv_size_{f['name']}(rv_ctx *c, Detail *detail)",
        "{",
        "    int32_t status = RM_HEPSPECTRAL_OK;",
        "    size_t tmp = 0;",
    ]
    if "pre" in rules:
        out.append("    " + sub_names(rules["pre"], f))
    else:
        out.append("    (void)detail;")
    for i, name in enumerate(f["bufs"]):
        expr = rules.get("sizes", {}).get(name, "0U")
        out.append(f"    c->bn[{i}] = {sub_names(expr, f)};")
    out += ["    (void)tmp;", "    (void)c;", "    return status;", "}", ""]
    kind = f["res_kind"]
    rtype = {"d": ctype, "p": f"Pair{bits}", "q": f"Quad{bits}", "i": f"Inverted{bits}"}.get(kind)
    out += [f"static int32_t rv_call_{f['name']}(rv_ctx *c, Detail *detail)", "{"]
    if rtype:
        zero = {"d": "0", "p": "{ 0, 0 }", "q": "{ { 0, 0 }, { 0, 0 } }", "i": "{ 0, 0 }"}[kind]
        out.append(f"    {rtype} result = {zero};")
    isl = 0
    for kind_arg, _, _ in f["args"]:
        if kind_arg == "t":
            out += [
                f"    const {ctype} (*triples{isl})[3] = NULL;",
                f"    (void)memcpy(&triples{isl}, &c->sl[{isl}], sizeof triples{isl});",
            ]
        isl += kind_arg in "vt"
    out += [
        f"    {f['stype']} args = {vector_initializer(structs, f)};",
        f"    const int32_t status = {f['cname']}(args, detail);",
    ]
    cast = "(double)" if f["single"] else ""
    leaves = {
        "d": ["result"],
        "p": ["result.first", "result.second"],
        "i": ["result.value", "result.error"],
        "q": [
            "result.value.first",
            "result.value.second",
            "result.std_dev.first",
            "result.std_dev.second",
        ],
    }.get(kind, [])
    out += [f"    c->res[{i}] = {cast}{leaf};" for i, leaf in enumerate(leaves)]
    return [*out, "    return status;", "}", ""]


def vector_table_text(structs: dict, vectors: list) -> list[str]:
    """Return the C text of the vector types, functions and table."""
    out = [
        f"#define RV_MAX_SC {max(sum(a[0] in 'ds' for a in v['args']) for v in vectors)}",
        f"#define RV_MAX_SL {max(sum(a[0] in 'vt' for a in v['args']) for v in vectors)}",
        f"#define RV_MAX_BUF {max(len(v['bufs']) for v in vectors)}",
        "#define RV_MAX_RES 4",
        "",
        "typedef struct rv_ctx {",
        "    double sc[RV_MAX_SC];",
        "    const void *sl[RV_MAX_SL];",
        "    size_t sn[RV_MAX_SL];",
        "    void *buf[RV_MAX_BUF];",
        "    void *stage[RV_MAX_BUF];",
        "    size_t bn[RV_MAX_BUF];",
        "    double res[RV_MAX_RES];",
        "    void *cb;",
        "} rv_ctx;",
        "",
        "typedef int32_t (*rv_fn)(rv_ctx *c, Detail *detail);",
        "typedef struct rv_entry {",
        "    const char *name;",
        "    int single;",
        "    const char *args;",
        "    const char *rets;",
        "    char res_kind;",
        "    char callback;",
        "    int nbuf;",
        "    rv_fn size;",
        "    rv_fn call;",
        "} rv_entry;",
        "",
        "Pair64 rm_cb_phi64(double x, void *context);",
        "Pair32 rm_cb_phi32(float x, void *context);",
        "double rm_cb_real64(double x, void *context);",
        "float rm_cb_real32(float x, void *context);",
        "",
    ]
    for v in vectors:
        out += vector_text(structs, v)
    out.append("static const rv_entry rv_table[] = {")
    for v in vectors:
        args = "".join(a[0] for a in v["args"])
        rets = "".join("1" if b in v["rets"] else "0" for b in v["bufs"])
        out.append(
            f'    {{ "{v["name"]}", {int(v["single"])}, "{args}", "{rets}", '
            f"'{v['res_kind'] or '0'}', '{(v['callback'] or '0')[0]}', "
            f"{len(v['bufs'])}, rv_size_{v['name']}, rv_call_{v['name']} }},"
        )
    return [*out, "};", f"#define RV_TABLE_LEN {len(vectors)}", ""]


def zero_of(f: dict) -> str:
    """Return the C zero initializer of the result variable."""
    ctype, fields = f["result"]
    if fields:
        return "{ 0.0F, 0.0F }" if f["single"] else "{ 0.0, 0.0 }"
    return {"float": "0.0F", "double": "0.0", "size_t": "0"}[ctype]


def call_text(structs: dict, f: dict) -> list[str]:
    """Return the C function that unpacks the arguments and calls one export."""
    ctype, fields = f["result"]
    if fields:
        cast = "(double)" if f["single"] else ""
        store = [
            f"    out[0] = {cast}result.first;",
            f"    out[1] = {cast}result.second;",
        ]
    else:
        cast = "" if ctype == "double" else "(double)"
        store = [f"    out[0] = {cast}result;"]
    return [
        f"static int32_t rm_call_{f['name']}(const double *in, double *out, Detail *detail)",
        "{",
        f"    {ctype} result = {zero_of(f)};",
        f"    {f['stype']} args = {initializer(structs, f)};",
        f"    int32_t status = {f['cname']}(args, detail);",
        *store,
        "    return status;",
        "}",
        "",
    ]


def table_text(text: str, version: str) -> str:
    """Return the text of the gateway table header."""
    structs = parse_structs(text)
    bound, vectors, _ = bind_all(text)
    out = [
        "/* Generated by tools/matlab/gen_mex.py. Do not edit. */",
        "#ifndef RICEMATH_HEPSPECTRAL_MEX_TABLE_H",
        "#define RICEMATH_HEPSPECTRAL_MEX_TABLE_H",
        '#include "ricemath_hep_spectral.h"',
        "",
        f'#define RM_VERSION "{version}"',
        f"#define RM_MAX_ARGS {max(len(f['leaves']) for f in bound)}",
        "#define RM_MAX_OUT 2",
        "",
        "typedef int32_t (*rm_call_fn)(const double *in, double *out, Detail *detail);",
        "typedef struct rm_entry {",
        "    const char *name;",
        "    int nin;",
        "    int nout;",
        "    int single;",
        "    const char *kinds;",
        "    const char **fields;",
        "    rm_call_fn call;",
        "} rm_entry;",
        "",
        'static const char *rm_fields_pair[] = {"first", "second"};',
        "",
    ]
    for f in bound:
        out += call_text(structs, f)
    out.append("static rm_entry rm_table[] = {")
    for f in bound:
        kinds = "".join(SCALARS[t] for _, t, _ in f["leaves"])
        nout = len(f["result"][1]) or 1
        fields = "rm_fields_pair" if f["result"][1] else "NULL"
        out.append(
            f'    {{ "{f["name"]}", {len(f["leaves"])}, {nout}, {int(f["single"])}, '
            f'"{kinds}", {fields}, rm_call_{f["name"]} }},'
        )
    out += ["};", f"#define RM_TABLE_LEN {len(bound)}", ""]
    out += vector_table_text(structs, vectors)
    out += ["#endif", ""]
    return "\n".join(out)


def wrapper_text(f: dict) -> str:
    """Return the text of one wrapper file."""
    names = [n for n, _, _ in f["leaves"]]
    args = ", ".join(names)
    what = (
        "a struct with fields first and second" if f["result"][1] else "an array of the input shape"
    )
    doc = [
        f"function varargout = {f['name']}({args})",
        f"%{f['name'].upper()} Call C export {f['cname']} for each element.",
        f"%   result = ricemath.hepspectral.{f['name']}({args})",
        f"%   [result, err] = ricemath.hepspectral.{f['name']}({args})",
        "%",
        "%   Inputs: real arrays; scalars broadcast; the input shape is kept.",
    ]
    for n, t, _ in f["leaves"]:
        unit = UNITS.get(n, "count" if t == "size_t" else "coordinate units, see docs/c-api.md")
        doc.append(f"%     {n}: {unit}")
    doc += [
        "%   A single input calls the _f32 export and gives single.",
        f"%   Output: {what}.",
        "%   Errors: ricemath:hepspectral:<kind> with the error detail text. With the",
        "%   second output err, a C status does not throw: result is [] and err has the",
        "%   fields status, kind_name, message, name and reason; err is [] on success.",
        "%",
        f"%   {COPYRIGHT}",
        f"[varargout{{1:max(nargout, 1)}}] = ricemath_hepspectral_call('{f['name']}', {args});",
        "end",
        "",
    ]
    return "\n".join(doc)


def vector_wrapper_text(f: dict) -> str:
    """Return the text of one wrapper file of a function with slices, buffers or callbacks."""
    names = [n for _, n, _ in f["args"]]
    args = ", ".join(names)
    outs = (["result"] if f["res_kind"] else []) + f["rets"]
    doc = [
        f"function varargout = {f['name']}({args})",
        f"%{f['name'].upper()} Call C export {f['cname']}.",
        f"%   [{', '.join(outs)}] = ricemath.hepspectral.{f['name']}({args})",
        "%",
        "%   Inputs: real scalars; real vectors for the slice arguments (empty where Rust",
        "%   allows an empty slice); triples as one vector x1, y1, z1, x2, ...",
    ]
    for kind, n, _ in f["args"]:
        unit = {
            "f": "function handle, called with one real number",
            "v": "real vector",
            "t": "real vector of 3 numbers for each item",
            "s": "count",
        }.get(kind, UNITS.get(n, "coordinate units, see docs/c-api.md"))
        doc.append(f"%     {n}: {unit}")
    doc += [
        "%   A single input calls the _f32 export and gives single.",
        f"%   Output: {', '.join(outs)}. A buffer is a column vector; a result with",
        "%   several parts is a struct. The buffer length follows docs/c-api.md.",
        "%   Errors: ricemath:hepspectral:<kind> with the error detail text. An error in a",
        "%   callback reaches the caller unchanged after the C call. One output more than",
        "%   the listed outputs is err: a C status does not throw, the outputs are [] and",
        "%   err has the fields status, kind_name, message, name and reason.",
        "%",
        f"%   {COPYRIGHT}",
        f"[varargout{{1:max(nargout, 1)}}] = ricemath_hepspectral_call('{f['name']}', {args});",
        "end",
        "",
    ]
    return "\n".join(doc)


def simple_wrapper(name: str, summary: str) -> str:
    """Return a wrapper that calls the gateway command of the same name."""
    return "\n".join(
        [
            f"function result = {name}()",
            f"%{name.upper()} {summary}",
            f"%   result = ricemath.hepspectral.{name}()",
            "%",
            f"%   {COPYRIGHT}",
            f"result = ricemath_hepspectral_mex('{name}');",
            "end",
            "",
        ]
    )


def crate_version() -> str:
    """Read the package version of Cargo.toml."""
    match = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    if match is None:
        msg = "gen_mex.py: no version in Cargo.toml"
        raise SystemExit(msg)
    return match.group(1)


def wrappers(text: str) -> dict:
    """Return {relative path: text} of every generated file."""
    bound, vectors, _ = bind_all(text)
    files = {}
    for f in bound:
        if not f["single"]:
            files[f"+ricemath/+hepspectral/{f['name']}.m"] = wrapper_text(f)
    for f in vectors:
        if not f["single"]:
            files[f"+ricemath/+hepspectral/{f['name']}.m"] = vector_wrapper_text(f)
    pkg = "+ricemath/+hepspectral/"
    files[pkg + "version.m"] = simple_wrapper("version", "Version of the C library as text.")
    files[pkg + "functions.m"] = simple_wrapper("functions", "Names of the bound functions.")
    files["miss_hit.cfg"] = "enable: false\n"
    files["ricemath_hepspectral_mex_table.h"] = table_text(text, crate_version())
    return files


def check(files: dict[str, str]) -> int:
    """Print a diff for each changed or stale file; return the problem count."""
    bad = 0
    for rel, new in sorted(files.items()):
        path = OUT / rel
        old = path.read_text() if path.exists() else ""
        if old != new:
            bad += 1
            sys.stdout.writelines(
                difflib.unified_diff(
                    old.splitlines(keepends=True),
                    new.splitlines(keepends=True),
                    f"a/{rel}",
                    f"b/{rel}",
                )
            )
    for path in sorted((OUT / "+ricemath" / "+hepspectral").glob("*.m")):
        if path.relative_to(OUT).as_posix() not in files:
            bad += 1
            print(f"stale file: {path}")
    if bad:
        print(f"gen_mex.py: {bad} generated file(s) changed or stale")
    return bad


def main(argv: list[str]) -> int:
    """Entry point."""
    text = HEADER.read_text()
    bound, vectors, skipped = bind_all(text)
    if "--list" in argv:
        print("\n".join(f["name"] for f in (*bound, *vectors) if not f["single"]))
        return 0
    if "--list-skipped" in argv:
        print("\n".join(s for s in skipped if not s.endswith("_f32")))
        return 0
    files = wrappers(text)
    if "--check" in argv:
        return 1 if check(files) else 0
    for rel, new in files.items():
        path = OUT / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(new)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
