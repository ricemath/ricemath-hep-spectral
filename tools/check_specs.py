"""Check the spec files: python3 -I tools/check_specs.py (standard library only).

Fails when a public function that a user can call is in no spec file, when a spec names a function
that does not exist, when a key is missing, or when a `test` file or a fixture does not exist.
A spec file uses a small subset of YAML: `key: value`, `key: |` blocks, lists of `- item` and
lists of `- key: value` maps, and one map level for `fixture`.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KEYS = (
    "name",
    "module",
    "status",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
)
LISTED_MODULES = (
    "energy_loss",
    "event_shapes/mod",
    "fox_wolfram",
    "image",
    "inversion",
    "pileup",
    "pulse",
    "smear",
    "transverse",
    "tune",
    "waveform",
)


def scalar(text: str) -> object:
    """Read a plain or quoted scalar; `[]` is an empty list."""
    text = text.strip()
    if text == "[]":
        return []
    if len(text) >= 2 and text[0] == text[-1] == '"':
        return text[1:-1]
    return text


def parse(text: str) -> dict[str, object]:
    """Parse the subset of YAML that a spec file uses."""
    lines = text.split("\n")
    out: dict[str, object] = {}
    i = 0
    while i < len(lines):
        match = re.match(r"([a-z_]+):(?: (.*))?$", lines[i])
        if not match:
            i += 1
            continue
        key, rest = match.group(1), (match.group(2) or "").strip()
        i += 1
        body = []
        while i < len(lines) and (lines[i].startswith(" ") or not lines[i]):
            body.append(lines[i])
            i += 1
        if rest == "|":
            out[key] = "\n".join(line[2:] for line in body).strip()
        elif rest:
            out[key] = scalar(rest)
        else:
            out[key] = items([line for line in body if line.strip()])
    return out


def items(body: list[str]) -> object:
    """Parse an indented block: a list of scalars, a list of maps, or one map."""
    if body and body[0].startswith("  - "):
        result: list[object] = []
        for line in body:
            if line.startswith("  - "):
                text = line[4:]
                pair = re.match(r"([a-z_]+): (.*)$", text)
                result.append({pair.group(1): scalar(pair.group(2))} if pair else scalar(text))
            else:
                pair = re.match(r"\s+([a-z_]+): (.*)$", line)
                if pair and result and isinstance(result[-1], dict):
                    result[-1][pair.group(1)] = scalar(pair.group(2))
        return result
    result_map = {}
    for line in body:
        pair = re.match(r"\s+([a-z_]+): (.*)$", line)
        if pair:
            result_map[pair.group(1)] = scalar(pair.group(2))
    return result_map


def public_functions() -> dict[str, str]:
    """Free `pub fn` of the listed modules that `src/lib.rs` re-exports: name -> source file."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    exported = set(
        re.findall(r"\b([a-z_][a-z0-9_]*)\b", " ".join(re.findall(r"pub use [^;]*;", lib)))
    )
    found = {}
    for module in LISTED_MODULES:
        path = ROOT / "src" / f"{module}.rs"
        for name in re.findall(
            r"^pub fn ([a-z0-9_]+)", path.read_text(encoding="utf-8"), re.MULTILINE
        ):
            if name in exported:
                found[name] = path.relative_to(ROOT).as_posix()
    return found


def check_fixture_and_tests(path: Path, spec: dict[str, object]) -> list[str]:
    """Return the faults of the fixture and of the validation tests of one spec file."""
    faults: list[str] = []
    fixture = spec.get("fixture")
    if isinstance(fixture, dict):
        file = ROOT / str(fixture.get("file", ""))
        if not file.is_file() or f"\n{fixture.get('function')}\t" not in file.read_text(
            encoding="utf-8"
        ):
            faults.append(
                f"{path.name}: fixture function {fixture.get('function')} is not in its file"
            )
    elif fixture != "none" and "fixture" in spec:
        faults.append(f"{path.name}: fixture is neither none nor a file and a function")
    for check in spec.get("validation") or []:
        test = str(check.get("test", "")) if isinstance(check, dict) else ""
        file, _, test_name = test.partition("::")
        if not (ROOT / file).is_file():
            faults.append(f"{path.name}: test file {file} does not exist")
        elif test_name and f"fn {test_name}(" not in (ROOT / file).read_text(encoding="utf-8"):
            faults.append(f"{path.name}: test {test_name} is not in {file}")
    return faults


def check_spec(path: Path, spec: dict[str, object], functions: dict[str, str]) -> list[str]:
    """Return the faults of one spec file."""
    faults = [f"{path.name}: key {key} is missing" for key in KEYS if key not in spec]
    named = spec.get("functions")
    if not isinstance(named, list) or not named:
        faults.append(f"{path.name}: functions is not a list")
        named = []
    faults += [
        f"{path.name}: function {func} does not exist" for func in named if func not in functions
    ]
    signatures = str(spec.get("signatures", ""))
    faults += [
        f"{path.name}: signatures has no pub fn {func}"
        for func in named
        if f"pub fn {func}" not in signatures
    ]
    faults += check_fixture_and_tests(path, spec)
    for cite in spec.get("citations") or []:
        if not isinstance(cite, dict) or {"source", "locator", "read"} - set(cite):
            faults.append(f"{path.name}: a citation needs source, locator and read")
    return faults


def main() -> int:
    """Check every spec file against the sources; return the exit code."""
    functions = public_functions()
    faults = []
    covered: set[str] = set()
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        spec = parse(path.read_text(encoding="utf-8"))
        faults += check_spec(path, spec, functions)
        if isinstance(spec.get("functions"), list):
            covered.update(map(str, spec["functions"]))
    faults += [
        f"{name} ({where}): in no spec"
        for name, where in sorted(functions.items())
        if name not in covered
    ]
    print("\n".join(faults) or f"specs: OK, {len(functions)} public functions")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
