"""Generate the C boundary and its header from the public Rust signatures."""

import argparse
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def split_args(text: str) -> list[str]:
    """Split Rust parameters outside brackets and parentheses."""
    depth = 0
    start = 0
    result = []
    for index, char in enumerate(text):
        depth += (char in "[<(") - (char in "]>)")
        if char == "," and depth == 0:
            result.append(text[start:index].strip())
            start = index + 1
    result.append(text[start:].strip())
    return [item for item in result if item]


def structure(name: str, fields: list[tuple[str, str]]) -> str:
    """Make a documented C-compatible Rust structure."""
    lines = [f"/// Arguments or values for `{name}`.", "#[repr(C)]", "#[derive(Debug, Clone, Copy)]", f"pub struct {name} {{"]
    for field, kind in fields:
        lines.extend([f"    /// The `{field}` field. See the C API reference.", f"    pub {field}: {kind},"])
    return "\n".join([*lines, "}", ""])


def support(bits: str, scalar: str) -> str:
    """Make the concrete float ABI types."""
    text = ""
    for name, fields in [
        ("Input", [("data", f"*const {scalar}"), ("len", "usize")]),
        ("Triples", [("data", f"*const [{scalar}; 3]"), ("len", "usize")]),
        ("Output", [("data", f"*mut {scalar}"), ("staging", f"*mut {scalar}"), ("len", "usize")]),
        ("Langaus", [("location", scalar), ("width", scalar), ("sigma", scalar)]),
        ("Limits", [("tolerance", scalar), ("t_max", scalar), ("max_panels", "usize")]),
        ("Pair", [("first", scalar), ("second", scalar)]),
        ("Quad", [("value", f"Pair{bits}"), ("std_dev", f"Pair{bits}")]),
        ("Inverted", [("value", scalar), ("error", scalar)]),
    ]:
        text += structure(name + bits, fields)
    text += f'/// Characteristic function callback, with a caller context.\npub type Phi{bits} = Option<extern "C" fn({scalar}, *mut core::ffi::c_void) -> Pair{bits}>;\n'
    text += f'/// Real integrand callback, with a caller context.\npub type Integrand{bits} = Option<extern "C" fn({scalar}, *mut core::ffi::c_void) -> {scalar}>;\n'
    return text


def function(name: str, params: str, result: str, bits: str, scalar: str) -> str:
    """Make a checked, transactional export for one Rust function."""
    fields = []
    regions = []
    setup = []
    calls = []
    commit = []
    for parameter in split_args(params):
        arg, kind = parameter.split(":", 1)
        kind = kind.strip()
        value = f"args.{arg}"
        if kind.startswith("&mut ["):
            fields.append((arg, f"Output{bits}"))
            for part in ["data", "staging"]:
                regions.append(f'Region::new({value}.{part}, {value}.len, true, "{arg}")?')
            setup.extend(["// SAFETY: The caller contract and checked disjoint ranges permit staging.", f"let {arg} = unsafe {{ stage({value}.data, {value}.staging, {value}.len) }};"])
            calls.append(arg)
            commit.extend(["// SAFETY: The validated destination and staging ranges are disjoint and live.", f"unsafe {{ core::ptr::copy_nonoverlapping({value}.staging, {value}.data, {value}.len); }}"])
        elif kind.startswith("&["):
            fields.append((arg, f"Triples{bits}" if kind == "&[[T; 3]]" else f"Input{bits}"))
            regions.append(f'Region::new({value}.data, {value}.len, false, "{arg}")?')
            setup.extend(["// SAFETY: The caller supplies initialized data in the validated range.", f"let {arg} = unsafe {{ input({value}.data, {value}.len) }};"])
            calls.append(arg)
        elif arg in {"phi", "f"}:
            fields.extend([(arg, ("Phi" if arg == "phi" else "Integrand") + bits), ("context", "*mut core::ffi::c_void")])
            setup.append(f'let callback = {value}.ok_or(Fault(4, "{arg}", "null callback"))?;')
            if arg == "phi":
                calls.append("|t| { let p = callback(t, args.context); (p.first, p.second) }")
            else:
                calls.append("|t| callback(t, args.context)")
        elif "Langaus" in kind:
            fields.append((arg, f"Langaus{bits}"))
            calls.append(f"rust::Langaus {{ location: {value}.location, width: {value}.width, sigma: {value}.sigma }}")
        elif "InversionLimits" in kind:
            fields.append((arg, f"Limits{bits}"))
            calls.append(f"&rust::InversionLimits {{ tolerance: {value}.tolerance, t_max: {value}.t_max, max_panels: {value}.max_panels }}")
        else:
            fields.append((arg, kind.replace("T", scalar)))
            calls.append(value)
    out_kind = {"T": scalar, "usize": "usize", "(T, T)": f"Pair{bits}", "(PulseEstimate<T>, PulseEstimate<T>)": f"Quad{bits}", "Inverted<T>": f"Inverted{bits}"}.get(result)
    if result != "()" and out_kind is None:
        raise ValueError(result)
    if out_kind:
        fields.append(("result", f"*mut {out_kind}"))
        regions.append('Region::new(args.result, 1, true, "result")?')
    args_name = "".join(word.title() for word in name.split("_")) + bits
    export = f"rm_hepspectral_{name}" + ("_f32" if bits == "32" else "")
    text = structure(args_name, fields)
    text += f'''/// C form of `ricemath_hep_spectral::{name}`. See `docs/c-api.md`.
///
/// # Errors
/// Returns the status kind. Output buffers change only on success.
///
/// # Safety
/// All pointer ranges must be live, aligned, and initialized. Writable ranges
/// must be disjoint. Callbacks must return normally and must not change buffers.
///
/// # Examples
/// ```
/// use ricemath_hep_spectral_capi::{{{export}, {args_name}}};
/// // SAFETY: All fields admit zero; empty null slices are supported.
/// let args: {args_name} = unsafe {{ core::mem::zeroed() }};
/// // SAFETY: Null pointers are checked before use; this call returns an error.
/// let status = unsafe {{ {export}(args, core::ptr::null_mut()) }};
/// assert_ne!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {export}(args: {args_name}, detail: *mut Detail) -> i32 {{
    let checked = (|| -> Result<_, Fault> {{
        Ok([
            Region::new(detail, usize::from(!detail.is_null()), true, "detail")?,
'''
    text += "".join(f"            {region},\n" for region in regions)
    text += '''        ])
    })();
    let regions = match checked {
        Ok(regions) => regions,
        Err(Fault(kind, _, _)) => return kind,
    };
    if disjoint(&regions).is_err() { return 1; }
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), Fault> {
'''
    text += "".join(f"        {line}\n" for line in setup)
    text += f'        let value = rust::{name}(' + ", ".join(calls) + ")?;\n" if out_kind else f'        rust::{name}(' + ", ".join(calls) + ")?;\n"
    if out_kind:
        converted = "value"
        if result == "(T, T)":
            converted = f"Pair{bits} {{ first: value.0, second: value.1 }}"
        elif result.startswith("(PulseEstimate"):
            converted = f"Quad{bits} {{ value: Pair{bits} {{ first: value.0.0, second: value.0.1 }}, std_dev: Pair{bits} {{ first: value.1.0, second: value.1.1 }} }}"
        elif result == "Inverted<T>":
            converted = f"Inverted{bits} {{ value: value.value, error: value.error }}"
        commit.extend(["// SAFETY: The checked scalar output is live, aligned, writable, and disjoint.", f"unsafe {{ args.result.write({converted}); }}"])
    text += "".join(f"        {line}\n" for line in commit)
    text += '''        Ok(())
    })).unwrap_or(Err(Fault(5, "internal", "Rust panic")));
    // SAFETY: The optional detail object passed validation and is disjoint.
    unsafe { finish(detail, outcome) }
}

'''
    return text


def c_type(kind: str) -> str:
    """Translate concrete ABI field types to C99."""
    if kind.startswith("*const "):
        return "const " + c_type(kind[7:]) + " *"
    if kind.startswith("*mut "):
        return c_type(kind[5:]) + " *"
    if kind.startswith("["):
        return c_type(kind[1:].split(";")[0])
    return {"f64": "double", "f32": "float", "usize": "size_t", "i32": "int32_t", "u8": "uint8_t", "core::ffi::c_void": "void"}.get(kind, kind)


def header(exports: str) -> str:
    """Read the concrete exports and emit their C declarations."""
    text = "/* Generated by tools/gen_capi.py. Do not edit. */\n#ifndef RICEMATH_HEP_SPECTRAL_H\n#define RICEMATH_HEP_SPECTRAL_H\n#include <stddef.h>\n#include <stdint.h>\n#ifdef __cplusplus\nextern \"C\" {\n#endif\n"
    text += "enum { RM_HEPSPECTRAL_OK = 0, RM_HEPSPECTRAL_INVALID = 1, RM_HEPSPECTRAL_LENGTH = 2, RM_HEPSPECTRAL_OVERFLOW = 3, RM_HEPSPECTRAL_NULL = 4, RM_HEPSPECTRAL_INTERNAL = 5 };\n"
    detail = (ROOT / "capi/src/boundary.rs").read_text(encoding="utf-8")
    for match in re.finditer(r"pub (?:struct (\w+) \{(.*?)\n\}|type (\w+) = (.*?);)", detail + exports, re.DOTALL):
        name, body, alias, target = match.groups()
        if alias:
            scalar, result = re.search(r'fn\((f\d+), .*?\) -> (\w+)', target).groups()
            text += f"typedef {c_type(result)} (*{alias})({c_type(scalar)}, void *);\n"
            continue
        text += f"typedef struct {name} {{\n"
        for field, kind in re.findall(r"pub (\w+): ([^\n]+),", body):
            array = re.fullmatch(r"\[(\w+); (\d+)\]", kind)
            if array:
                text += f"    {c_type(array[1])} {field}[{array[2]}];\n"
            elif kind.startswith("*const ["):
                text += f"    const {c_type(kind[8:].split(';')[0])} (*{field})[3];\n"
            else:
                text += f"    {c_type(kind)} {field};\n"
        text += f"}} {name};\n"
    for name, args in re.findall(r'pub unsafe extern "C" fn (\w+)\(args: (\w+),', exports):
        text += f"int32_t {name}({args} args, Detail *detail);\n"
    return text + "#ifdef __cplusplus\n}\n#endif\n#endif\n"


def main() -> None:
    """Write the exports, or compare the header with the committed exports."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    options = parser.parse_args()
    export_path = ROOT / "capi/src/exports.rs"
    if not options.check:
        exports = '//! Concrete C exports. Generated by tools/gen_capi.py.\nuse crate::boundary::{Detail, Fault, Region, disjoint, finish, input, stage};\nuse ricemath_hep_spectral as rust;\n'
        for bits, scalar in [("64", "f64"), ("32", "f32")]:
            exports += support(bits, scalar)
            for path in sorted((ROOT / "src").glob("*.rs")):
                source = path.read_text(encoding="utf-8")
                for match in re.finditer(r"pub fn (\w+)(?:<[^\n]*>)?\((.*?)\) -> Result<(.*?), Error> \{", source, re.DOTALL):
                    exports += function(*match.groups(), bits, scalar)
        export_path.write_text(exports, encoding="utf-8")
    expected = header(export_path.read_text(encoding="utf-8"))
    header_path = ROOT / "capi/include/ricemath_hep_spectral.h"
    if options.check:
        if header_path.read_text(encoding="utf-8") != expected:
            parser.exit(1, "C header differs; run python3 tools/gen_capi.py\n")
    else:
        header_path.write_text(expected, encoding="utf-8")


if __name__ == "__main__":
    main()
