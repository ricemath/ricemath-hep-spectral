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
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
PREFIX = "rm_hepspectral_"
F32 = "_f32"
TABLE = "docs/language-coverage.md"
# Functions that a user does not call. A language may leave them out without an exception.
NOT_CALLED = ("scratch_len", "work_len")
# "same": the 32-bit form has the name of the 64-bit form (overload, generic, template).
# "suffix": the 32-bit form has its own name with _f32.
# "none": the language has no 32-bit entry; one line "*_f32" in the table gives the reason.
F32_MODE = {
    "go": "same",
    "java": "same",
    "csharp": "same",
    "ada": "same",
    "cobol": "same",
    "matlab": "same",
    "perl": "suffix",
    "python": "none",
    "wasm": "none",
    "r": "none",
    "excel": "none",
    "excel-xll": "none",
    "fortran": "none",
}
# Name rules per language. The C prefix is removed, case and "_" do not count. The "_u" form
# (with an uncertainty) stays in the name, so it is compared as its own function.
ALIAS_PREFIX = {"go": ("compute",), "cobol": ("hs",), "fortran": ("hs",)}
# Ada puts the Langaus functions in the package Energy_Loss (Pdf, Cdf, Mode).
ALIAS_SUB = {"ada": (("langaus", "energyloss"),)}
BAD_REASON = re.compile(
    r"^\s*\.?\s*$|not written yet|not yet|^\s*(todo|tbd|later|missing)\b", re.IGNORECASE
)
JAVA = r"public static [\w<>\[\], ]+? (\w+)\("
CSHARP = r"public static (?:unsafe )?[\w<>\[\],?. ]+? (\w+)\("
# language: (file patterns, regex of the name). Names that need more work are in extract().
SIMPLE = {
    "go": (["*.go", "cgo/*.go"], r"^func ([A-Z]\w*)"),
    "python": (["pyrmathhepspectral/__init__.py"], r"^def ([a-z]\w*)"),
    "wasm": (["js/index.d.ts"], r"export function (\w+)"),
    "java": (["src/main/java/**/HepSpectral.java"], JAVA),
    "csharp": (["src/*.cs"], CSHARP),
    "fortran": (["src/*.f90"], r"^\s*(?:function|subroutine)\s+(\w+)"),
    "excel": (["generated/functions.json"], r'"id":\s*"(\w+)"'),
    "excel-xll": (["src/udf_list.h"], r"^\s*[SP]\((\w+),"),
}


def die(message: str) -> NoReturn:
    """Print the message and stop with exit code 1."""
    sys.stderr.write(message + "\n")
    sys.exit(1)


def norm(name: str) -> str:
    """Return the name without "_" and in lower case."""
    return name.replace("_", "").lower()


def read(path: Path) -> str:
    """Return the text of a file."""
    return path.read_text(encoding="utf-8", errors="replace")


def files(root: Path, lang: str, patterns: list[str]) -> list[Path]:
    """Return the files of a language folder that match the patterns."""
    out: list[Path] = []
    for pat in patterns:
        out.extend(sorted(p for p in (root / lang).glob(pat) if p.is_file()))
    return out


def scan(root: Path, lang: str, patterns: list[str], regex: str) -> set[str]:
    """Return the first group of each match of the regex in the files."""
    flags = re.MULTILINE | re.IGNORECASE
    names: set[str] = set()
    for path in files(root, lang, patterns):
        names.update(m.group(1) for m in re.finditer(regex, read(path), flags))
    return names


def header_names(root: Path) -> set[str]:
    """Return the function names of the headers in capi/include/, without the prefix."""
    names: set[str] = set()
    for header in sorted((root / "capi/include").glob("*.h")):
        names.update(re.findall(r"\b" + PREFIX + r"([a-z0-9_]+)\s*\(", read(header)))
    if not names:
        die("error: no function name found in capi/include/*.h")
    return names


def extract_ada(root: Path) -> set[str]:
    """Return the Ada names: the bare name and the name with its package."""
    names: set[str] = set()
    for path in files(root, "ada", ["src/*.ads"]):
        pkg = path.stem.split("-", 1)[-1]
        for m in re.finditer(
            r"^\s*(?:function|procedure)\s+(\w+)", read(path), re.MULTILINE | re.IGNORECASE
        ):
            names.update((m.group(1), pkg + m.group(1)))
    return names


def extract_perl(root: Path) -> set[str]:
    """Return the Perl names; the table makes the _f32 names when the module has the suffix."""
    patterns = ["lib/Math/RiceMath/HepSpectral.pm"]
    names = scan(root, "perl", patterns, r"^\s*\[\s*'(\w+)',")
    if "'_f32'" in "".join(read(p) for p in files(root, "perl", patterns)):
        names |= {n + F32 for n in names}
    return names


def extract_r(root: Path) -> set[str]:
    """Return the names that R/NAMESPACE exports."""
    names: set[str] = set()
    for path in files(root, "r", ["NAMESPACE"]):
        for m in re.finditer(r"export\(([^)]*)\)", read(path)):
            names.update(x.strip() for x in m.group(1).split(","))
    return names


def extract_cobol(root: Path) -> set[str]:
    """Return the Cobol names. A README counts here only: the page documents the call."""
    names = scan(root, "cobol", ["src/hs_template.h"], r"\bFN\((\w+)\)")
    return names | scan(root, "cobol", ["README.md"], r"`hs_(\w+)\(")


def extract(root: Path, lang: str) -> set[str]:
    """Return the function names that a language folder defines in source files."""
    if lang in SIMPLE:
        patterns, regex = SIMPLE[lang]
        return scan(root, lang, patterns, regex)
    special = {
        "ada": extract_ada,
        "perl": extract_perl,
        "r": extract_r,
        "cobol": extract_cobol,
    }
    if lang in special:
        return special[lang](root)
    folder = root / "matlab/generated/+ricemath/+hepspectral"
    return {p.stem for p in folder.glob("*.m")}


def candidates(lang: str, base: str) -> set[str]:
    """Return the names that a language can use for the C function."""
    n = norm(base)
    out = {n} | {p + n for p in ALIAS_PREFIX.get(lang, ())}
    for old, new in ALIAS_SUB.get(lang, ()):
        if n.startswith(old):
            out.add(new + n[len(old) :])
    return out


def parse_exceptions(root: Path) -> list[tuple[int, str, str, str]]:
    """Return the rows of the table: (line number, language, function, reason)."""
    path = root / TABLE
    rows: list[tuple[int, str, str, str]] = []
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


def check_rows(rows: list[tuple[int, str, str, str]], header: set[str]) -> list[str]:
    """Return the faults of the table rows: bad reason, unknown language or function."""
    errors = []
    for i, lang, fn, reason in rows:
        where = f"{TABLE}:{i}: {lang} {fn}"
        if lang not in F32_MODE:
            errors.append(f"{where}: unknown language")
        if BAD_REASON.search(reason):
            errors.append(f"{where}: the reason is not a reason: {reason!r}")
        if fn != "*" + F32 and fn not in header:
            errors.append(f"{where}: the function is not in the header")
    return errors


def check_f32(
    lang: str, base: list[str], have: set[str], excepted: set[tuple[str, str]]
) -> tuple[int, list[str], set[tuple[str, str]]]:
    """Return (number of 32-bit forms, errors, used exceptions) for one language."""
    mode = F32_MODE[lang]
    errors: list[str] = []
    used: set[tuple[str, str]] = set()
    total = 0
    for fn in base:
        if fn.endswith(NOT_CALLED):
            continue
        total += 1
        name = fn + F32 if mode == "suffix" else fn
        if mode != "none" and not candidates(lang, name) & have:
            errors.append(f"{lang}: {fn + F32}: 32-bit function of the C header is absent")
    line = f"*{F32}"
    if mode == "none":
        used.add((lang, line))
        if (lang, line) not in excepted:
            errors.append(f"{lang}: {line}: no 32-bit form; add one line {lang} | {line} | reason")
    elif (lang, line) in excepted:
        errors.append(f"{lang}: {line}: exception is not necessary, the language has 32-bit forms")
    return total, errors, used


def check_language(
    root: Path, lang: str, header: list[str], excepted: set[tuple[str, str]]
) -> tuple[str, list[str], set[tuple[str, str]]]:
    """Return (report line, errors, used exceptions) for one language."""
    errors: list[str] = []
    used: set[tuple[str, str]] = set()
    if not (root / lang).is_dir():
        return f"{lang}: folder is missing", [f"{lang}: folder is missing"], used
    have = {norm(x) for x in extract(root, lang)}
    mode = F32_MODE[lang]
    base = [h for h in header if not h.endswith(F32)]
    found = 0
    for fn in base:
        present = bool(candidates(lang, fn) & have)
        found += present
        if (lang, fn) in excepted:
            used.add((lang, fn))
            if present:
                errors.append(f"{lang}: {fn}: exception is not necessary, the function is there")
        elif not present and not fn.endswith(NOT_CALLED):
            errors.append(f"{lang}: {fn}: function of the C header is absent")
    total, faults, taken = check_f32(lang, base, have, excepted)
    errors.extend(faults)
    used |= taken
    shown = 0 if mode == "none" else total
    return (
        f"{lang}: {found} of {len(base)} functions, {shown} of {total} 32-bit forms",
        errors,
        used,
    )


def check(root: Path, langs: list[str] | None = None) -> tuple[list[str], list[str]]:
    """Return (report lines, error lines)."""
    langs = langs or list(F32_MODE)
    header_set = header_names(root)
    header = sorted(header_set)
    rows = parse_exceptions(root)
    excepted = {(r[1], r[2]) for r in rows}
    errors = check_rows(rows, header_set)
    report: list[str] = []
    used: set[tuple[str, str]] = set()
    for lang in langs:
        text, faults, taken = check_language(root, lang, header, excepted)
        report.append(text)
        errors.extend(faults)
        used |= taken
    for i, lang, fn, _ in rows:
        if lang in langs and (lang, fn) not in used and fn in {*header_set, "*" + F32}:
            errors.append(f"{TABLE}:{i}: {lang} {fn}: exception is not necessary")
    return report, sorted(set(errors))


def self_test() -> None:
    """Copy one folder to a temporary folder, remove one function: the check must name it."""
    fn = "langaus_pdf"
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        shutil.copytree(ROOT / "capi/include", t / "capi/include")
        (t / "docs").mkdir()
        shutil.copy(ROOT / TABLE, t / TABLE)
        ignore = shutil.ignore_patterns("target", "__pycache__", "*.so")
        shutil.copytree(ROOT / "python", t / "python", ignore=ignore)
        init = t / "python/pyrmathhepspectral/__init__.py"
        text = read(init)
        if f"def {fn}(" not in text:
            die("self-test: the probe function is not in the python folder")
        _, errs = check(t, ["python"])
        if errs:
            die("self-test: the copy is not clean:\n" + "\n".join(errs))
        init.write_text(text.replace(f"def {fn}(", f"def {fn}_removed("), encoding="utf-8")
        _, errs = check(t, ["python"])
        if not any(e.startswith(f"python: {fn}:") for e in errs):
            die(f"self-test: the check did not name python {fn}\n" + "\n".join(errs))
        init.write_text(text, encoding="utf-8")
        table = t / TABLE
        good = read(table)
        table.write_text(good + f"| python | {fn} | not written yet |\n", encoding="utf-8")
        _, errs = check(t, ["python"])
        if not any("not a reason" in e for e in errs):
            die("self-test: 'not written yet' did not fail")
        table.write_text(good + f"| python | {fn} | the function is there |\n", encoding="utf-8")
        _, errs = check(t, ["python"])
        if not any("not necessary" in e for e in errs):
            die("self-test: an exception for a present function did not fail")
    sys.stdout.write(
        "self-test ok: removed function named, bad reason fails, unneeded entry fails\n"
    )


def main(argv: list[str]) -> int:
    """Run the check, or the self-test."""
    if "--self-test" in argv:
        self_test()
        return 0
    report, errors = check(ROOT)
    for line in report:
        sys.stdout.write(line + "\n")
    for e in errors:
        sys.stdout.write("error: " + e + "\n")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
