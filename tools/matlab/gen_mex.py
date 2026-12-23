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


def flatten(structs: object, name: str, prefix: str = "") -> object:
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


def result_info(structs: object, name: str) -> object:
    """Return (C type, field names) of the result pointer, or None."""
    for ftype, fname in structs[name]:
        if fname == "result":
            base = ftype.rstrip("* ").strip()
            if base in ("double", "float", "size_t"):
                return base, []
            if base.startswith("Pair"):
                return base, ["first", "second"]
    return None


def bind(text: str) -> object:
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


def initializer(structs: object, f: object) -> str:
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


def zero_of(f: object) -> str:
    """Return the C zero initializer of the result variable."""
    ctype, fields = f["result"]
    if fields:
        return "{ 0.0F, 0.0F }" if f["single"] else "{ 0.0, 0.0 }"
    return {"float": "0.0F", "double": "0.0", "size_t": "0"}[ctype]


def call_text(structs: object, f: object) -> list[str]:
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
    bound, _ = bind(text)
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
    out += ["};", f"#define RM_TABLE_LEN {len(bound)}", "", "#endif", ""]
    return "\n".join(out)


def wrapper_text(f: object) -> str:
    """Return the text of one wrapper file."""
    names = [n for n, _, _ in f["leaves"]]
    args = ", ".join(names)
    what = (
        "a struct with fields first and second" if f["result"][1] else "an array of the input shape"
    )
    doc = [
        f"function result = {f['name']}({args})",
        f"%{f['name'].upper()} Call C export {f['cname']} for each element.",
        f"%   result = ricemath.hepspectral.{f['name']}({args})",
        "%",
        "%   Inputs: real arrays; scalars broadcast; the input shape is kept.",
    ]
    for n, t, _ in f["leaves"]:
        unit = UNITS.get(n, "count" if t == "size_t" else "coordinate units, see docs/c-api.md")
        doc.append(f"%     {n}: {unit}")
    doc += [
        "%   A single input calls the _f32 export and gives single.",
        f"%   Output: {what}.",
        "%   Errors: ricemath:hepspectral:<kind> with the error detail text.",
        "%",
        f"%   {COPYRIGHT}",
        f"result = ricemath_hepspectral_call('{f['name']}', {args});",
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
    bound, _ = bind(text)
    files = {}
    for f in bound:
        if not f["single"]:
            files[f"+ricemath/+hepspectral/{f['name']}.m"] = wrapper_text(f)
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
    bound, skipped = bind(text)
    if "--list" in argv:
        print("\n".join(f["name"] for f in bound if not f["single"]))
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
