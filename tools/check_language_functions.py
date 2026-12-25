#!/usr/bin/env python3
"""Check that each language folder has each function of the C header.

Standard library only. Run: python3 -I tools/check_language_functions.py [--self-test]
The names come from capi/include/*.h (never a fixed count). Each language folder is read
as source; a README counts for cobol/ only. Exceptions are in docs/language-coverage.md.
"""
import re
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PREFIX = "rm_hepspectral_"
# Functions that a user does not call. A language may leave them out without an exception.
NOT_CALLED = ("scratch_len", "work_len")
# The endings of the C names. "_f32" is the 32-bit form. "_u" is the form with an uncertainty:
# it is compared as its own function, never as the plain one.
F32 = "_f32"
# "same": the 32-bit form has the name of the 64-bit form (overload, generic, template).
# "suffix": the 32-bit form has its own name with _f32. "none": the language has no 32-bit entry.
F32_MODE = {
    "go": "same", "java": "same", "csharp": "same", "ada": "same", "cobol": "same", "matlab": "same",
    "perl": "suffix",
    "python": "none", "wasm": "none", "r": "none", "excel": "none", "excel-xll": "none", "fortran": "none",
}
# Name rules per language: prefixes that the language adds to the C name (after the C prefix is removed).
ALIAS_PREFIX = {"go": ("compute",), "cobol": ("hs",), "fortran": ("hs",)}
# Ada puts the function in a package: the Langaus functions are in Energy_Loss (Pdf, Cdf, Mode).
ALIAS_SUB = {"ada": (("langaus", "energyloss"),)}
LANGS = list(F32_MODE)


def norm(name):
    """Upper and lower case and "_" do not matter."""
    return name.replace("_", "").lower()


def read(path):
    return path.read_text(encoding="utf-8", errors="replace")


def files(root, lang, patterns):
    out = []
    for pat in patterns:
        out.extend(sorted(p for p in (root / lang).glob(pat) if p.is_file()))
    return out


def scan(root, lang, patterns, regex, flags=re.M):
    names = set()
    for path in files(root, lang, patterns):
        for m in re.finditer(regex, read(path), flags):
            for g in m.groups():
                if g:
                    names.update(x.strip() for x in g.split(",") if x.strip())
    return names


def header_names(root):
    names = set()
    for h in sorted((root / "capi/include").glob("*.h")):
        names.update(re.findall(r"\b" + PREFIX + r"([a-z0-9_]+)\s*\(", read(h)))
    if not names:
        raise SystemExit("error: no function name found in capi/include/*.h")
    return names


def extract(root, lang):
    """The function names that a language folder defines in source files."""
    if lang == "go":
        return scan(root, lang, ["*.go", "cgo/*.go"], r"^func ([A-Z]\w*)")
    if lang == "python":
        return scan(root, lang, ["pyrmathhepspectral/__init__.py"], r"^def ([a-z]\w*)")
    if lang == "wasm":
        return scan(root, lang, ["js/index.d.ts"], r"export function (\w+)")
    if lang == "r":
        names = set()
        for path in files(root, lang, ["NAMESPACE"]):
            for m in re.finditer(r"export\(([^)]*)\)", read(path)):
                names.update(x.strip() for x in m.group(1).split(","))
        return names
    if lang == "perl":
        names = scan(root, lang, ["lib/Math/RiceMath/HepSpectral.pm"], r"^\s*\[\s*'(\w+)',")
        src = "".join(read(p) for p in files(root, lang, ["lib/Math/RiceMath/HepSpectral.pm"]))
        if "'_f32'" in src:
            names |= {n + F32 for n in names}
        return names
    if lang == "java":
        return scan(root, lang, ["src/main/java/**/HepSpectral.java"], r"public static [\w<>\[\], ]+? (\w+)\(")
    if lang == "csharp":
        return scan(root, lang, ["src/*.cs"], r"public static (?:unsafe )?[\w<>\[\],?. ]+? (\w+)\(")
    if lang == "ada":
        names = set()
        for path in files(root, lang, ["src/*.ads"]):
            pkg = path.stem.split("-", 1)[-1]
            for m in re.finditer(r"^\s*(?:function|procedure)\s+(\w+)", read(path), re.M | re.I):
                names.update((m.group(1), pkg + m.group(1)))
        return names
    if lang == "fortran":
        return scan(root, lang, ["src/*.f90"], r"^\s*(?:function|subroutine)\s+(\w+)", re.M | re.I)
    if lang == "matlab":
        return {p.stem for p in (root / lang / "generated/+ricemath/+hepspectral").glob("*.m")}
    if lang == "excel":
        return set(re.findall(r'"id":\s*"(\w+)"', "".join(read(p) for p in files(root, lang, ["generated/functions.json"]))))
    if lang == "excel-xll":
        return scan(root, lang, ["src/udf_list.h"], r"^\s*(?:#define XLL_UDF_LIST\(S, P\)\s*\\\s*)?[SP]\((\w+),")
    if lang == "cobol":
        names = scan(root, lang, ["src/hs_template.h"], r"\bFN\((\w+)\)")
        # A README counts here only: a program calls the C function and the page documents the call.
        names |= scan(root, lang, ["README.md"], r"`hs_(\w+)\(")
        return names
    raise SystemExit("error: unknown language " + lang)


def candidates(lang, base):
    n = norm(base)
    out = {n} | {p + n for p in ALIAS_PREFIX.get(lang, ())}
    for old, new in ALIAS_SUB.get(lang, ()):
        if n.startswith(old):
            out.add(new + n[len(old):])
    return out


def parse_exceptions(root):
    """Rows of the table: (line number, language, function, reason)."""
    path = root / "docs/language-coverage.md"
    rows = []
    if not path.exists():
        return rows
    for i, line in enumerate(read(path).splitlines(), 1):
        if not line.startswith("|"):
            continue
        cells = [c.strip().strip("`") for c in line.strip().strip("|").split("|")]
        if len(cells) < 3 or cells[0].lower() == "language" or set(cells[0]) <= set("-: "):
            continue
        rows.append((i, cells[0], cells[1], " | ".join(cells[2:]).strip()))
    return rows


BAD_REASON = re.compile(r"^\s*(not written yet|todo|tbd|later|missing|none|n/a|-)?\s*\.?\s*$|not written yet|not yet", re.I)


def check(root, langs=None):
    """Return (report lines, error lines)."""
    langs = langs or LANGS
    header = sorted(header_names(root))
    base = sorted({h[: -len(F32)] if h.endswith(F32) else h for h in header})
    errors, report = [], []
    rows = parse_exceptions(root)
    used = set()
    excepted = {(r[1], r[2]) for r in rows}
    for i, lang, fn, reason in rows:
        if lang not in LANGS:
            errors.append(f"docs/language-coverage.md:{i}: unknown language {lang}")
        if BAD_REASON.search(reason):
            errors.append(f"docs/language-coverage.md:{i}: {lang} {fn}: the reason is not a reason: {reason!r}")
        if fn != "*" + F32 and fn not in header:
            errors.append(f"docs/language-coverage.md:{i}: {lang} {fn}: the function is not in the header")
    for lang in langs:
        if not (root / lang).is_dir():
            errors.append(f"{lang}: folder is missing")
            continue
        have = {norm(x) for x in extract(root, lang)}
        found = 0
        for fn in base:
            optional = fn.endswith(NOT_CALLED)
            if candidates(lang, fn) & have:
                found += 1
                if (lang, fn) in excepted:
                    errors.append(f"{lang}: {fn}: exception is not necessary, the function is there")
                    used.add((lang, fn))
            elif (lang, fn) in excepted:
                used.add((lang, fn))
            elif not optional:
                errors.append(f"{lang}: {fn}: function of the C header is absent")
            if (lang, fn + F32) in excepted:
                errors.append(f"{lang}: {fn + F32}: use one line with *{F32} for the language")
        mode = F32_MODE[lang]
        f32_total = 0
        for h in header:
            if not h.endswith(F32):
                continue
            fn = h[: -len(F32)]
            if fn.endswith(NOT_CALLED):
                continue
            f32_total += 1
            if mode == "suffix":
                ok = bool(candidates(lang, fn + F32) & {norm(x) for x in extract(root, lang)})
            elif mode == "same":
                ok = bool(candidates(lang, fn) & have)
            else:
                if (lang, "*" + F32) not in excepted and not any(e.startswith(f"{lang}: *{F32}") for e in errors):
                    errors.append(f"{lang}: *{F32}: no 32-bit form; add one line {lang} | *{F32} | reason")
                continue
            if not ok:
                errors.append(f"{lang}: {h}: 32-bit function of the C header is absent")
        if mode == "none":
            if (lang, "*" + F32) in excepted:
                used.add((lang, "*" + F32))
        elif (lang, "*" + F32) in excepted:
            errors.append(f"{lang}: *{F32}: exception is not necessary, the language has 32-bit forms")
        report.append(f"{lang}: {found} of {len(base)} functions, {f32_total if mode != 'none' else 0} of {f32_total} 32-bit forms")
    for i, lang, fn, reason in rows:
        if lang in langs and lang in LANGS and (lang, fn) not in used and (fn == "*" + F32 or fn in header) and not any(
            e.startswith(f"docs/language-coverage.md:{i}") for e in errors
        ):
            errors.append(f"docs/language-coverage.md:{i}: {lang} {fn}: exception is not necessary")
    return report, sorted(set(errors))


def self_test():
    """Copy one folder to a temporary folder, remove one function: the check must name it."""
    header = sorted(h for h in header_names(ROOT) if not h.endswith(F32))
    fn = "langaus_pdf"
    assert fn in header
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        shutil.copytree(ROOT / "capi/include", t / "capi/include")
        (t / "docs").mkdir()
        shutil.copy(ROOT / "docs/language-coverage.md", t / "docs/language-coverage.md")
        shutil.copytree(ROOT / "python", t / "python", ignore=shutil.ignore_patterns("target", "__pycache__", "*.so"))
        init = t / "python/pyrmathhepspectral/__init__.py"
        text = read(init)
        if "def langaus_pdf(" not in text:
            raise SystemExit("self-test: the probe function is not in the python folder")
        _, ok_errors = check(t, ["python"])
        if ok_errors:
            raise SystemExit("self-test: the copy is not clean:\n" + "\n".join(ok_errors))
        init.write_text(text.replace("def langaus_pdf(", "def langaus_pdf_removed("), encoding="utf-8")
        _, errs = check(t, ["python"])
        if not any(e.startswith(f"python: {fn}:") for e in errs):
            raise SystemExit("self-test: the check did not name python " + fn + "\n" + "\n".join(errs))
        init.write_text(text, encoding="utf-8")
        table = t / "docs/language-coverage.md"
        good = read(table)
        table.write_text(good + "| python | langaus_pdf | | not written yet |\n", encoding="utf-8")
        _, errs = check(t, ["python"])
        if not any("not a reason" in e for e in errs):
            raise SystemExit("self-test: 'not written yet' did not fail")
        table.write_text(good + "| python | langaus_pdf | | the function is there |\n", encoding="utf-8")
        _, errs = check(t, ["python"])
        if not any("not necessary" in e for e in errs):
            raise SystemExit("self-test: an exception for a present function did not fail")
    print("self-test ok: removed function named, 'not written yet' fails, unneeded exception fails")


def main(argv):
    if "--self-test" in argv:
        self_test()
        return 0
    report, errors = check(ROOT)
    for line in report:
        print(line)
    for e in errors:
        print("error: " + e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
