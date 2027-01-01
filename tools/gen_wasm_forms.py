"""Write the number forms of the JavaScript package.

It writes wasm/js/forms.js, wasm/js/forms.d.ts and wasm/src/forms.rs.

usage, always with `python3 -I tools/gen_wasm_forms.py`: no argument writes, `--check` compares.
It reads docs/number-forms.tsv: a function with `-` in a column has no such form here.
`nameF32` (and `nameUF32` for a measured form) rounds each real input with `Math.fround` and
rounds the result. `nameRatio` and `nameI64` call an export of the module with `bigint` parts.
A function with a ratio form that is in neither RATIO nor KEPT_OUT fails the run.
"""

from __future__ import annotations

import itertools
import re
import sys
from pathlib import Path

RUSTFMT_WIDTH = 100
ROOT = Path(__file__).resolve().parents[1]
JS = ROOT / "wasm/js/forms.js"
DTS = ROOT / "wasm/js/forms.d.ts"
RS = ROOT / "wasm/src/forms.rs"

# Positions of the arguments that are counts or shapes, not real numbers.
COUNTS = {
    "fox_wolfram": [1],
    "event_isotropy": [1],
    "jet_image_filter": [1, 3],
    "compound_poisson": [2],
    "compound_poisson_panjer": [2],
    "transverse_momentum": [3],
    "smear_scratch_len": [0],
}
# The same for the forms with an uncertainty, where `stdDev` comes before the counts.
COUNTS_U = {"fox_wolfram": [2], "jet_image_filter": [2, 4], "compound_poisson": [2]}
# Functions whose result is a count: it is not rounded to single precision.
COUNT_RESULT = {"smear_scratch_len"}
# Functions with a ratio form that this package does not carry, with the reason for the page.
KEPT_OUT = {
    "apply_filter": "its inputs are lists, and the module would have to copy them to exact numbers",
}
# Functions with a ratio form: (name, result type, inputs). Input kinds: ratio, count, langaus.
RATIO = [
    ("langaus_pdf", "f64", [("x", "ratio"), ("parameters", "langaus")]),
    ("langaus_cdf", "f64", [("x", "ratio"), ("parameters", "langaus")]),
    (
        "smear_scratch_len",
        "count",
        [("n", "count"), ("step", "ratio"), ("resolution", "ratio")],
    ),
]


def camel(name: str) -> str:
    """Return the JavaScript name of a function."""
    first, *rest = name.split("_")
    return first + "".join(part.capitalize() for part in rest)


def rows() -> list[dict[str, str]]:
    """Return the rows of the list of forms."""
    lines = (ROOT / "docs/number-forms.tsv").read_text(encoding="utf-8").splitlines()
    head = lines[0].split("\t")
    return [dict(zip(head, line.split("\t"), strict=False)) for line in lines[1:]]


def signatures() -> tuple[dict[str, list[tuple[str, str]]], list[str]]:
    """Return the overloads (parameters, result) of each function of index.d.ts, and type names."""
    text = (ROOT / "wasm/js/index.d.ts").read_text(encoding="utf-8")
    found: dict[str, list[tuple[str, str]]] = {}
    for piece in text.split(";\n"):
        statement = piece.strip()
        match = re.search(r"^export function (\w+)\(", statement, re.MULTILINE)
        if match is None or "): " not in statement:
            continue
        body = statement[match.end() :]
        params, _, result = body.rpartition("): ")
        found.setdefault(match.group(1), []).append(
            (" ".join(params.split()), result.strip())
        )
    types = re.findall(r"^export (?:type|interface) (\w+)", text, re.MULTILINE)
    return found, types


def single_names(
    row: dict[str, str], known: dict[str, list[tuple[str, str]]]
) -> list[tuple[str, str]]:
    """Return (plain JavaScript name, form name) for a row with an f32 form."""
    if row["f32"] == "-":
        return []
    plain = camel(row["function"])
    out = [(plain, plain + "F32")]
    if row["uncertain"] == "yes" and plain + "U" in known:
        out.append((plain + "U", plain + "UF32"))
    return out


HELPERS = """\
/** @param {unknown} v */
function toSingle(v) {
  if (typeof v === "number") return Math.fround(v);
  if (typeof v === "function") {
    return (/** @type {unknown[]} */ ...a) => toSingle(v(...a.map(toSingle)));
  }
  if (ArrayBuffer.isView(v)) {
    return Float32Array.from(/** @type {ArrayLike<number>} */ (/** @type {unknown} */ (v)));
  }
  if (Array.isArray(v)) return v.map(toSingle);
  if (v !== null && typeof v === "object") {
    return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, toSingle(x)]));
  }
  return v;
}

/**
 * Call a plain function with single-precision inputs. The positions in `counts` stay as they are.
 * @param {Function} fn
 * @param {unknown[]} args
 * @param {number[]} counts
 * @param {boolean} round
 */
function single(fn, args, counts, round) {
  const result = fn(...args.map((a, i) => (counts.includes(i) ? a : toSingle(a))));
  return round ? toSingle(result) : result;
}

/**
 * Read a ratio: a `bigint` or `{ num, den }` with `bigint` parts. Each part fits in 64 bits.
 * @param {string} name
 * @param {unknown} v
 * @returns {import("./index.js").Item[]}
 */
function ratio(name, v) {
  const whole = typeof v === "bigint";
  const pair = /** @type {any} */ (v);
  const parts = whole ? [v, 1n] : v !== null && typeof v === "object" ? [pair.num, pair.den] : [];
  if (parts.length !== 2 || parts.some((p) => typeof p !== "bigint")) {
    throw new HepSpectralError(1, name, "must be a bigint or { num, den } with bigint parts");
  }
  for (const p of parts) {
    if (p < -(2n ** 63n) || p >= 2n ** 63n) {
      throw new HepSpectralError(1, name, "must be in the range of a 64-bit integer");
    }
  }
  return [...parts.map((p) => internals.num(/** @type {any} */ (p))), internals.num(whole ? 1 : 0)];
}
"""


def js_text(known: dict[str, list[tuple[str, str]]]) -> str:
    """Return the text of forms.js."""
    plain = sorted({p for row in rows() for p, _ in single_names(row, known)})
    out = [
        "// @generated by tools/gen_wasm_forms.py. Do not edit.",
        "// Number forms: `nameF32` rounds to single precision,",
        "// `nameRatio` and `nameI64` take exact numbers.",
        f'import {{ HepSpectralError, internals, {", ".join(plain)} }} from "./index.js";',
        "",
        HELPERS,
    ]
    for row in rows():
        base = row["function"]
        for plain_name, form in single_names(row, known):
            key = base
            table = COUNTS_U if plain_name.endswith("U") else COUNTS
            shifted = table.get(key, COUNTS.get(key, []) if table is COUNTS else [])
            rounded = "false" if key in COUNT_RESULT else "true"
            out += [
                f"/** Single-precision form of `{plain_name}`. @param {{...any}} args */",
                f"export function {form}(...args) {{",
                f"  return single({plain_name}, args, {shifted}, {rounded});",
                "}",
            ]
    for name, _result, fields in RATIO:
        js_name = camel(name)
        params = ", ".join("parameters" if k == "langaus" else f for f, k in fields)
        items = []
        for field, kind in fields:
            if kind == "ratio":
                items.append(f'...ratio("{field}", {field})')
            elif kind == "count":
                items.append(f'internals.count("{field}", {field})')
            else:
                items += [
                    f'internals.real("{part}", p.{part})'
                    for part in ("location", "width", "sigma")
                ]
        out += [
            f"/** Exact form of `{js_name}`: each real input is a `bigint` or `{{ num, den }}`.",
            " * @param {...any} args */",
            f"export function {js_name}Ratio({params}) {{",
        ]
        if any(k == "langaus" for _, k in fields):
            out.append("  const p = parameters ?? {};")
        out += [
            f'  const [r] = internals.call("{name}_ratio", [',
            f"    {', '.join(items)},",
            "    internals.out(1),",
            "  ]);",
            "  return /** @type {number} */ (r?.[0]);",
            "}",
            f"/** Integer form of `{js_name}`: the same function as the ratio form. */",
            f"export const {js_name}I64 = {js_name}Ratio;",
        ]
    return "\n".join(out) + "\n"


def dts_text(known: dict[str, list[tuple[str, str]]], types: list[str]) -> str:
    """Return the text of forms.d.ts."""
    body = [
        "/** The type of a result in single precision: numbers stay numbers,",
        " * `Float64Array` becomes `Float32Array`. */",
        "export type Single<T> = T extends Float64Array ? Float32Array : T extends number ? number",
        "  : T extends object ? { [K in keyof T]: Single<T[K]> } : T;",
        "/** An exact real number: a `bigint`, or a ratio `num / den` with `bigint` parts. */",
        "export type RatioInput = bigint | { num: bigint; den: bigint };",
        "",
    ]
    for row in rows():
        for plain_name, form in single_names(row, known):
            for params, result in known[plain_name]:
                body.append(f"export function {form}({params}): Single<{result}>;")
    for name, _result, fields in RATIO:
        js_name = camel(name)
        params = []
        for field, kind in fields:
            kind_ts = {"ratio": "RatioInput", "count": "number", "langaus": "Langaus"}[
                kind
            ]
            params.append(f"{field}: {kind_ts}")
        body.extend(
            (
                f"export function {js_name}Ratio({', '.join(params)}): number;",
                f"export const {js_name}I64: typeof {js_name}Ratio;",
            )
        )
    text = "\n".join(body)
    used = sorted(t for t in types if re.search(rf"\b{t}\b", text))
    head = [
        "// @generated by tools/gen_wasm_forms.py. Do not edit.",
        f'import type {{ {", ".join(used)} }} from "./index.js";',
        "",
    ]
    return "\n".join(head) + text + "\n"


def rust_text() -> str:
    """Return the text of forms.rs."""
    out = [
        "// @generated by tools/gen_wasm_forms.py. Do not edit.",
        "//! The `_ratio` exports: each ratio input is two `i64` (numerator, denominator).",
        "use crate::abi::{output, run};",
        "use ricemath_hep_spectral as rs;",
        "",
    ]
    out[-1:] = [
        "",
        "fn langaus(location: f64, width: f64, sigma: f64) -> rs::Langaus<f64> {",
        "    rs::Langaus {",
        "        location,",
        "        width,",
        "        sigma,",
        "    }",
        "}",
        "",
    ]
    for name, result, fields in RATIO:
        out += rust_function(name, result, fields)
    return "\n".join(out).rstrip("\n") + "\n"


def wrapped(indent: str, head: str, args: list[str], tail: str) -> list[str]:
    """Return a call on one line, or on many lines when it is longer than 100 (as rustfmt does)."""
    one = f"{indent}{head}({', '.join(args)}){tail}"
    if len(one) <= RUSTFMT_WIDTH:
        return [one]
    return [
        f"{indent}{head}(",
        *[f"{indent}    {a}," for a in args],
        f"{indent}){tail}",
    ]


def rust_function(name: str, result: str, fields: list[tuple[str, str]]) -> list[str]:
    """Return the lines of one `_ratio` export."""
    args = []
    ratios = [f for f, k in fields if k == "ratio"]
    tag = dict(
        zip(ratios, "ab", strict=False)
    )  # short names keep each line under 100 characters
    for field, kind in fields:
        if kind == "ratio":
            t = tag[field]
            args += [f"{t}_num: i64", f"{t}_den: i64", f"{t}_whole: i32"]
        elif kind == "count":
            args.append(f"{field}: usize")
        else:
            args += ["location: f64", "width: f64", "sigma: f64"]
    value = (
        "result?"
        if result == "f64"
        else "f64::from(u32::try_from(result?).unwrap_or(u32::MAX))"
    )
    calls = []  # one call for each way to mark the ratio inputs as integers
    for mask in itertools.product((True, False), repeat=len(ratios)):
        whole = dict(zip(ratios, mask, strict=True))
        call = []
        for field, kind in fields:
            if kind == "ratio":
                t = tag[field]
                call.append(f"{t}_num" if whole[field] else f"({t}_num, {t}_den)")
            elif kind == "count":
                call.append(field)
            else:
                call.append("langaus(location, width, sigma)")
        calls.append((mask, call))
    if len(ratios) == 1:  # a match on one bool is a clippy finding
        body = [f"        let result = if {tag[ratios[0]]}_whole != 0 {{"]
        body += wrapped("            ", f"rs::{name}_ratio", calls[0][1], "")
        body += ["        } else {"]
        body += wrapped("            ", f"rs::{name}_ratio", calls[1][1], "")
        body += ["        };"]
    else:
        selector = ", ".join(f"{tag[f]}_whole != 0" for f in ratios)
        body = [f"        let result = match ({selector}) {{"]
        for mask, call in calls:
            pattern = ", ".join("true" if m else "false" for m in mask)
            body += wrapped(
                "            ", f"({pattern}) => rs::{name}_ratio", call, ","
            )
        body += ["        };"]
    signature = wrapped(
        "", f'pub extern "C" fn {name}_ratio', [*args, "out: *mut f64"], " -> i32 {"
    )
    return [
        f"/// Exact form of `{name}`. A `_whole` flag that is not 0 marks an integer: then the",
        "/// denominator is not used, and an integer that `f64` cannot hold is an error.",
        "/// A ratio is rounded one time, and a denominator 0 is an error.",
        "#[unsafe(no_mangle)]",
        *signature,
        "    run(|| {",
        *body,
        f"        let value = {value};",
        '        output(out, 1, "result")?.copy_from_slice(&[value]);',
        "        Ok(())",
        "    })",
        "}",
        "",
    ]


def check_list() -> None:
    """Fail when a ratio form of the list has no binding and no reason."""
    known = {spec[0] for spec in RATIO} | set(KEPT_OUT)
    for row in rows():
        if "-" not in (row["ratio"], row["integer"]) and row["function"] not in known:
            message = f"{row['function']} has a number form and no binding or reason"
            raise SystemExit(message)


def main() -> None:
    """Write or check."""
    check_list()
    known, types = signatures()
    files = {JS: js_text(known), DTS: dts_text(known, types), RS: rust_text()}
    for path, text in files.items():
        if sys.argv[1:] == ["--check"]:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                name = path.relative_to(ROOT)
                message = f"{name} differs; run python3 -I tools/gen_wasm_forms.py"
                raise SystemExit(message)
        else:
            path.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
