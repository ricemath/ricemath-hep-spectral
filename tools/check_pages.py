"""Check the form of each user page (a page with the user-page mark)."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
NEEDED = ("README.md", "docs/pages/functions.md", "docs/pages/under-construction.md")
FOLDERS = {
    "capi": ("docs/c-api.md",),
    "wasm": ("wasm/js/README.md",),
    "python": ("python/README.md",),
    "go": ("go/README.md",),
    "ada": ("ada/README.md", "docs/ada.md"),
    "r": ("r/README.md",),
    "java": ("java/README.md",),
    "csharp": ("csharp/README.md",),
    "fortran": ("fortran/README.md",),
    "cobol": ("cobol/README.md",),
    "perl": ("perl/README.md", "docs/perl.md"),
    "matlab": ("matlab/README.md", "docs/matlab.md"),
    "excel": ("excel/README.md", "docs/excel.md"),
    "excel-xll": ("excel-xll/README.md", "docs/excel-xll.md"),
    "kotlin": ("kotlin/README.md",),
    "php": ("php/README.md",),
    "swift": ("swift/README.md",),
    "vb": ("vb/README.md",),
    "blood": ("blood/README.md",),
}
PREP = "<!-- package: in preparation -->"
PARTS = ("**Languages:**", "justanyone.com", "LICENSE-MIT", "LICENSE-APACHE")
BANNED = re.compile(r"factory-progress|\bdev-0\d\d\b|PLAN\.md|/home/")
# A page for users does not say that a package is absent from a registry.
ABSENT = re.compile(
    r"\bnot (yet )?(on|in) (NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b", re.IGNORECASE
)


def faults(label: str, text: str) -> list[str]:
    """Return the faults of one page."""
    out = [f"{label}: missing: {part}" for part in (MARK, *PARTS) if part not in text]
    out += [f"{label}: not for a user page: {m}" for m in sorted(set(BANNED.findall(text)))]
    out += [
        f"{label}: says a package is absent from a registry: {m.group(0)}"
        for m in ABSENT.finditer(text)
    ]
    if not label.startswith("docs/pages/") and "\n## Release notes" not in text:
        out.append(f"{label}: missing: ## Release notes")
    if not label.startswith("docs/pages/") and PREP not in text and "\n## Functions" not in text:
        out.append(f"{label}: missing: ## Functions (or the line {PREP})")
    if label == "blood/README.md":
        for need in ("pre-alpha", "Blood 0.0.25 only", "\nNot in this language:"):
            if need not in text:
                out.append(f"{label}: missing: {need.strip()}")
    return out


def self_test() -> None:
    """Check the rule for a package in preparation."""
    base = "\n".join([MARK, *PARTS, "## Release notes", ""])
    base = base.replace(MARK, "# T\n" + MARK, 1)
    page = "\n" + base
    assert faults("kotlin/README.md", page), "a page with no mark and no functions must fail"
    assert not faults("kotlin/README.md", page + PREP + "\n"), "a page in preparation must pass"
    assert not faults("kotlin/README.md", page + "\n## Functions\n"), "a full page must pass"
    bad = faults("kotlin/README.md", page + "\n## Functions\nThe package is not on NuGet yet\n")
    assert any("kotlin/README.md" in f and "absent" in f for f in bad), (
        "an absent sentence must fail and name the page"
    )
    print("check_pages self-test: ok")


def main() -> None:
    """Check the needed pages and the page of each language folder."""
    pages = list(NEEDED)
    out = []
    for folder, names in FOLDERS.items():
        if (ROOT / folder).is_dir():
            here = [name for name in names if (ROOT / name).is_file()]
            pages += here[:1]
            if not here:
                out.append(f"{names[0]}: missing: the page of {folder}/")
    for name in pages:
        path = ROOT / name
        if path.is_file():
            out += faults(name, path.read_text(encoding="utf-8"))
        else:
            out.append(f"{name}: missing")
    if out:
        sys.exit("\n".join(out))
    print(f"user pages: ok, {len(pages)} pages")


if "--self-test" in sys.argv[1:]:
    self_test()
else:
    main()
