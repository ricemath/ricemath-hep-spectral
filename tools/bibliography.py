"""Bibliography register: python3 -I tools/bibliography.py --check | --write [--root DIR].

Standard library only. Reads docs/bibliography/works.toml and functions.toml, the gap lists and
the public functions of src/. `--check` fails with the name and what to write; `--write` makes
works.bib, docs/pages/bibliography.md, the `# References` part of each rustdoc, the Sources line
of docs/pages/functions.md and the bibliography line of README.md.
"""

import argparse
import re
import sys
import tomllib
from pathlib import Path

READ_ORDER = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {
    "direct": "the work was read",
    "via": "read through another work",
    "none": "nobody read it",
}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
README_MARK = "<!-- bibliography -->"
REFS_HEAD = "/// # References"
METHOD_RE = r"docs/methods/([\w-]+\.md)#([\w-]+)"


def load(root: Path) -> dict:
    """Read the register files of `root`."""
    bib = root / "docs" / "bibliography"

    def toml(name: str) -> dict:
        path = bib / name
        return tomllib.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}

    def names(path: Path) -> list[tuple[str, str]]:
        if not path.is_file():
            return []
        rows = [ln.split("\t", 1) for ln in path.read_text(encoding="utf-8").splitlines() if ln]
        return [(r[0], r[1] if len(r) > 1 else "") for r in rows]

    return {
        "works": toml("works.toml"),
        "funcs": toml("functions.toml"),
        "gaps": dict(names(root / "docs" / "missing-citations.txt")),
        "first": [n for n, _ in names(bib / "first-gaps.txt")],
    }


def public_functions(root: Path) -> dict[str, Path]:
    """Name (or `Type::method`) of each `pub fn` in src/ -> its file."""
    found: dict[str, Path] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        owner = None
        for line in path.read_text(encoding="utf-8").splitlines():
            imp = re.match(r"^impl(?:<[^>]*>)?\s+(?:[\w:]+(?:<[^>]*>)?\s+for\s+)?(\w+)", line)
            if imp:
                owner = imp.group(1)
            elif line.startswith("}"):
                owner = None
            top = re.match(r"^pub fn (\w+)", line)
            meth = re.match(r"^\s+pub fn (\w+)", line)
            if top:
                found[top.group(1)] = path
            elif meth and owner:
                found[f"{owner}::{meth.group(1)}"] = path
    return found


def section(root: Path, method: str) -> str | None:
    """Text of the section of a method heading, or None when the heading is missing."""
    m = re.fullmatch(METHOD_RE, method)
    path = root / "docs" / "methods" / m.group(1) if m else None
    if not m or not path or not path.is_file():
        return None
    out: list[str] = []
    on = False
    found = False
    for ln in path.read_text(encoding="utf-8").splitlines():
        if ln.startswith("#"):
            on = ln.lstrip("# ").strip() == m.group(2)
            found = found or on
        elif on:
            out.append(ln)
    return "\n".join(out) if found else None


def is_complete(root: Path, reg: dict, name: str, seen: tuple = ()) -> bool:
    """Apply the completeness rule of docs/bibliography/README.md."""
    ent = reg["funcs"].get(name)
    if ent is None or name in seen:
        return False
    kind = ent.get("kind")
    if kind == "same-as":
        return is_complete(root, reg, ent.get("of", ""), (*seen, name))
    if kind in ("definition", "derived"):
        text = section(root, ent.get("method", "")) or ""
        return bool(re.search(r"^(Definition|Derivation):", text, re.MULTILINE))
    return any(
        r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
        for r in ent.get("refs", [])
    )


def check_entry(root: Path, reg: dict, name: str, ent: dict) -> list[str]:
    """Problems of one function entry."""
    bad: list[str] = []
    kind = ent.get("kind")
    if kind not in KINDS:
        bad.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        if ent.get("of") not in reg["funcs"]:
            bad.append(f"{name}: write `of` = the plain function that has an entry")
        if ent.get("refs"):
            bad.append(f"{name}: a same-as entry has no refs")
        return bad
    if section(root, ent.get("method", "")) is None:
        bad.append(f"{name}: write a heading for method = {ent.get('method')!r}")
    for ref in ent.get("refs", []):
        bad += check_ref(reg, name, ref)
    return bad


def check_ref(reg: dict, name: str, ref: dict) -> list[str]:
    """List the problems of one reference."""
    bad: list[str] = []
    if ref.get("work") not in reg["works"]:
        return [f"{name}: ref names no work: {ref.get('work')!r}; add it to works.toml"]
    read = ref.get("read")
    if read not in READ_ORDER:
        bad.append(f"{name}: read must be direct, via or none")
    if ref.get("role") not in ROLES:
        bad.append(f"{name}: role must be one of {sorted(ROLES)}")
    if read == "via" and ref.get("via") not in reg["works"]:
        bad.append(f"{name}: read = via needs `via` = the key of the work that was read")
    if read in ("direct", "via") and ref.get("locator") in (None, "", "missing"):
        bad.append(f"{name}: a direct or via ref needs a locator (page, section, equation)")
    return bad


def check_register(root: Path, reg: dict) -> list[str]:
    """All register problems except the written files."""
    bad: list[str] = []
    funcs = reg["funcs"]
    public = public_functions(root)
    bad += [
        f"{name}: public function has no entry; add it to functions.toml with a method "
        "section, or to docs/missing-citations.txt with a reason"
        for name in sorted(public)
        if name not in funcs and name not in reg["gaps"]
    ]
    for name, ent in funcs.items():
        if name not in public:
            bad.append(f"{name}: no such public function in src/")
        bad += check_entry(root, reg, name, ent)
        done = is_complete(root, reg, name)
        if name in reg["gaps"] and done:
            bad.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
        if name not in reg["gaps"] and name in public and not done:
            bad.append(f"{name}: not complete; add it to docs/missing-citations.txt with a reason")
    for name in reg["gaps"]:
        if name not in reg["first"]:
            bad.append(f"{name}: gap name is not in first-gaps.txt; the list only gets shorter")
        if name not in public:
            bad.append(f"{name}: gap name does not exist in src/")
    return bad + check_specs(root, reg)


def check_specs(root: Path, reg: dict) -> list[str]:
    """Check that a spec citation with `work:` says no more than the register."""
    bad: list[str] = []
    top = {
        key: max(
            (
                READ_ORDER.get(r.get("read"), 0)
                for e in reg["funcs"].values()
                for r in e.get("refs", [])
                if r.get("work") == key
            ),
            default=0,
        )
        for key in reg["works"]
    }
    for path in sorted((root / "spec").glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        for block in re.split(r"^\s*- source:", text, flags=re.MULTILINE)[1:]:
            work = re.search(r"^\s+work: \"?([\w-]+)\"?\s*$", block, re.MULTILINE)
            read = re.search(r"^\s+read: (\w+)\s*$", block, re.MULTILINE)
            if not work:
                continue
            if work.group(1) not in reg["works"]:
                bad.append(f"{path.name}: work {work.group(1)!r} is not in works.toml")
            elif read and READ_ORDER.get(read.group(1), 0) > top[work.group(1)]:
                bad.append(
                    f"{path.name}: citation of {work.group(1)} says read {read.group(1)}, "
                    "more than the register"
                )
    return bad


def refs_text(reg: dict, name: str) -> list[str]:
    """Plain-word reference lines of a function."""
    ent = reg["funcs"][name]
    if ent.get("kind") == "same-as":
        return [f"Same method as `{ent['of']}`."]
    lines = [f"Method: `{ent['method']}`"]
    for ref in ent.get("refs", []):
        w = reg["works"].get(ref.get("work"))
        if w is None:
            continue
        who = [a.split(",")[0] for a in w["authors"]]
        first = " and ".join(who) if len(who) <= 2 else who[0] + " et al."
        lines.append(
            f"{first} {w['year']}, {w['title']} ({ref.get('role')}, locator "
            f"{ref.get('locator', 'missing')}): {READ_WORDS.get(ref.get('read'), 'unknown')}."
        )
    if not ent.get("refs"):
        lines.append("No outside source is cited.")
    if name in reg["gaps"]:
        lines.append(f"Gap: {reg['gaps'][name]}.")
    return lines


def make_rustdoc(reg: dict, public: dict) -> dict[Path, str]:
    """Make the text of each src file with the `# References` block of each function."""
    out: dict[Path, str] = {}
    for path in sorted(set(public.values())):
        lines = path.read_text(encoding="utf-8").split("\n")
        for name, file in public.items():
            if file != path or name not in reg["funcs"] or "::" in name:
                continue
            idx = next(i for i, ln in enumerate(lines) if ln.startswith(f"pub fn {name}"))
            top = idx
            while top > 0 and lines[top - 1].startswith(("///", "#[")):
                top -= 1
            attrs = [i for i in range(top, idx) if lines[i].startswith("#[")]
            end = attrs[0] if attrs else idx
            if not any(lines[i].startswith("///") for i in range(top, end)):
                continue
            at = end
            for i in range(top, end):
                if lines[i].rstrip() == REFS_HEAD:
                    at = i - 1 if lines[i - 1].rstrip() == "///" else i
                    break
            block = ["///", REFS_HEAD, "///", *(f"/// - {t}" for t in refs_text(reg, name))]
            lines[at:end] = block
        out[path] = "\n".join(lines)
    return out


def make_bib(reg: dict) -> str:
    """BibTeX text of the works."""
    out = []
    for key, w in sorted(reg["works"].items()):
        typ = {"paper": "article", "book": "book"}.get(w["kind"], "misc")
        fields = [
            ("author", " and ".join(w["authors"])),
            ("title", w["title"]),
            ("year", str(w["year"])),
            ("journal", w.get("container")),
            ("volume", w.get("volume")),
            ("number", w.get("issue")),
            ("pages", w.get("pages")),
            ("doi", w.get("doi")),
            ("url", w.get("url")),
        ]
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields if v)
        out.append(f"@{typ}{{{key},\n{body}\n}}\n")
    return "\n".join(out)


def make_page(reg: dict) -> str:
    """Markdown page of the works and the functions that use them."""
    out = [
        "# Bibliography",
        "",
        "Generated by `tools/bibliography.py --write`. Do not edit by hand.",
        "",
    ]
    for key, w in sorted(reg["works"].items()):
        refs = [
            (n, r)
            for n, e in sorted(reg["funcs"].items())
            for r in e.get("refs", [])
            if r.get("work") == key
        ]
        users = ", ".join(f"`{n}`" for n in dict.fromkeys(n for n, _ in refs)) or "none"
        reads = sorted({READ_WORDS.get(r.get("read"), "unknown") for _, r in refs}) or [
            "no function uses it"
        ]
        out += [
            f"## {key}",
            "",
            f"{', '.join(w['authors'])} ({w['year']}). {w['title']}.",
            f"Checked: {w['checked']}.",
        ]
        if w.get("doi"):
            out.append(f"DOI: {w['doi']}.")
        out += [f"Read state: {', '.join(reads)}.", f"Functions: {users}.", ""]
    return "\n".join(out)


def counts(root: Path, reg: dict) -> str:
    """Make the README line with the true counts."""
    public = public_functions(root)
    total = len(public)
    gaps = len([n for n in reg["gaps"] if n in public])
    return (
        f"{README_MARK} Sources: {total - gaps} of {total} public functions show a complete "
        f"source and method; {gaps} are in the gap list. See "
        "[the bibliography](docs/pages/bibliography.md)."
    )


def make_functions_page(root: Path, reg: dict) -> str | None:
    """Make docs/pages/functions.md with a Sources line in each function section."""
    path = root / "docs" / "pages" / "functions.md"
    if not path.is_file():
        return None
    lines = path.read_text(encoding="utf-8").split("\n")
    out: list[str] = []
    name = None
    drop_blank = False
    for ln in lines:
        if ln.startswith("**Sources:**"):
            if out and out[-1] == "":
                out.pop()
            drop_blank = False
            continue
        if ln.startswith("### "):
            name = ln[4:].strip()
        out.append(ln)
        known = name is not None and name in reg["funcs"]
        if ln.startswith("**Method:**") and name is not None and known and not drop_blank:
            rows = refs_text(reg, name)
            out += ["", "**Sources:** " + " ".join(rows)]
    return "\n".join(out)


def make_readme(root: Path, reg: dict) -> str | None:
    """Make README.md with the counts line."""
    path = root / "README.md"
    if not path.is_file():
        return None
    lines = path.read_text(encoding="utf-8").split("\n")
    for i, ln in enumerate(lines):
        if ln.startswith(README_MARK):
            del lines[i : i + 2]
            break
    at = next(
        (i for i, ln in enumerate(lines) if ln.startswith("## Specs and validation")), len(lines)
    )
    lines[at:at] = [counts(root, reg), ""]
    return "\n".join(lines)


def outputs(root: Path, reg: dict) -> dict[Path, str]:
    """Every generated file: path -> text."""
    out = make_rustdoc(reg, public_functions(root))
    out[root / "docs" / "bibliography" / "works.bib"] = make_bib(reg)
    out[root / "docs" / "pages" / "bibliography.md"] = make_page(reg)
    for path, text in (
        (root / "docs" / "pages" / "functions.md", make_functions_page(root, reg)),
        (root / "README.md", make_readme(root, reg)),
    ):
        if text is not None:
            out[path] = text
    return out


def main() -> int:
    """Run the check or the write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    args = ap.parse_args()
    root = Path(args.root)
    reg = load(root)
    if args.write:
        for path, text in outputs(root, reg).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        return 0
    bad = check_register(root, reg)
    if not bad:
        for path, text in outputs(root, reg).items():
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                bad.append(f"{path.relative_to(root)}: differs; run tools/bibliography.py --write")
    for line in bad:
        print(f"FAIL: {line}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
