"""Write the language line and the footer of each user page: python3 -I tools/user_pages.py.

The run is safe to repeat. It also writes docs/pages/under-construction.md.
"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
B = "https://github.com/ricemath/ricemath-hep-spectral/blob/main/"
# name, folder that must exist, page candidates (first that exists), anchor
LANGS = [
    ("Rust", ".", ["README.md"], "rust"),
    ("Go", "go", ["go/README.md"], "go"),
    ("Python", "python", ["python/README.md"], "python"),
    ("JavaScript and TypeScript", "wasm", ["wasm/js/README.md"], "js"),
    ("C", "capi", ["docs/c-api.md"], "c"),
    ("R", "r", ["r/README.md"], "r"),
    ("Perl", "perl", ["docs/perl.md", "perl/README.md"], "perl"),
    ("Java", "java", ["java/README.md"], "java"),
    ("Ada", "ada", ["docs/ada.md", "ada/README.md"], "ada"),
    ("Kotlin", "kotlin", ["kotlin/README.md"], "kotlin"),
    ("Fortran", "fortran", ["fortran/README.md"], "fortran"),
    ("COBOL", "cobol", ["cobol/README.md"], "cobol"),
    ("MATLAB and Octave", "matlab", ["docs/matlab.md", "matlab/README.md"], "matlab"),
    ("C# and .NET", "csharp", ["csharp/README.md"], "csharp"),
    ("Excel", "excel", ["docs/excel.md", "excel/README.md"], "excel"),
    ("PHP", "php", ["php/README.md"], "php"),
    ("Swift", "swift", ["swift/README.md"], "swift"),
    ("Visual Basic", "vb", ["vb/README.md"], "vb"),
]
WAITING = {
    "kotlin": (
        "Kotlin",
        "call the C library from the JVM, with the functions of the Java package",
        "the Java page",
    ),
    "php": ("PHP", "call the C library through the PHP FFI extension", "the C page"),
    "swift": ("Swift", "call the C library from a Swift package", "the C page"),
    "vb": (
        "Visual Basic",
        "give the functions of the C# package to Visual Basic code",
        "the C# page",
    ),
}
PAGES = [
    "README.md",
    "docs/pages/functions.md",
    "docs/pages/under-construction.md",
    "docs/c-api.md",
    "wasm/js/README.md",
    "python/README.md",
    "go/README.md",
    "r/README.md",
    "docs/perl.md",
    "java/README.md",
    "docs/ada.md",
    "fortran/README.md",
    "cobol/README.md",
    "docs/matlab.md",
    "csharp/README.md",
    "docs/excel.md",
    "docs/excel-xll.md",
]
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({B}LICENSE-MIT) or the [Apache Licence 2.0]({B}LICENSE-APACHE), "
    "at your option.\n\n<!-- user-page -->\n"
)
NOTES = (
    "## Release notes\n\n- 0.1.0: first version. Not published yet. "
    f"See [the changelog]({B}CHANGELOG.md).\n"
)


def language_line() -> str:
    """Return the language line."""
    items = []
    for name, folder, pages, anchor in LANGS:
        if (ROOT / folder).is_dir():
            page = next((p for p in pages if (ROOT / p).is_file()), pages[-1])
            items.append(f"[{name}]({B}{page})")
        else:
            link = f"{B}docs/pages/under-construction.md#{anchor}"
            items.append(f"[{name} (under construction)]({link})")
    return "**Languages:** " + " | ".join(items)


def under_construction() -> str:
    """Return the text of the page for the languages with no folder."""
    out = ["# ricemath-hep-spectral: languages under construction\n"]
    for _, folder, _, anchor in LANGS:
        if not (ROOT / folder).is_dir():
            title, what, page = WAITING[anchor]
            out.append(
                f'<a id="{anchor}"></a>\n\n## {title}\n\n'
                f"Under construction. The package will {what}. Use {page} now.\n"
            )
    return "\n".join(out)


def strip_tail(text: str) -> str:
    """Remove an old footer and mark."""
    text = re.sub(r"\n*<!-- (user-page|footer: ricemath\.com) -->\s*$", "\n", text)
    cut = text.rfind("\n---\n")
    if cut >= 0 and "justanyone.com" in text[cut:]:
        text = text[:cut]
    return text.rstrip() + "\n"


def fix(name: str) -> None:
    """Rewrite one page."""
    path = ROOT / name
    if name.endswith("under-construction.md"):
        text = under_construction()
    else:
        text = path.read_text(encoding="utf-8")
    text = strip_tail(text)
    lines = [ln for ln in text.split("\n") if not ln.startswith(("**Languages:**", "Languages:"))]
    text = "\n".join(lines)
    text = re.sub(r"^<!-- (user-page|footer: ricemath\.com) -->\n+", "", text, flags=re.MULTILINE)
    line = language_line()
    text = re.sub(
        r"^(# [^\n]*\n)\n*",
        lambda m: m.group(1) + "\n" + line + "\n\n",
        text,
        count=1,
        flags=re.MULTILINE,
    )
    if not name.startswith("docs/pages/") and "\n## Release notes" not in text:
        text = text.rstrip() + "\n\n" + NOTES
    text = text.rstrip() + "\n\n" + FOOTER
    path.write_text(text, encoding="utf-8")


def main() -> None:
    """Fix every page that exists."""
    for name in PAGES:
        if (ROOT / name).is_file() or name.endswith("under-construction.md"):
            fix(name)


main()
