"""Check the native Blood workspace and the current compiler output, without logs."""

import re
import shutil
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOOD = ROOT / "blood"
TARGET = ROOT / "target/blood"
BANNED = [
    "exp",
    "exp2",
    "expm1",
    "ln",
    "log1p",
    "log2",
    "log10",
    "pow",
    "sin",
    "cos",
    "sin_cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sinh",
    "cosh",
    "tanh",
    "cbrt",
    "hypot",
    "erf",
    "erfc",
]
TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|[A-Za-z_]\w*|[^\s]')


def clean(text: str, *, strings: bool = True) -> str:
    """Remove comments and optionally strings, including nested block comments."""
    out = []
    at = 0
    depth = 0
    while at < len(text):
        pair = text[at : at + 2]
        if depth:
            if pair == "/*":
                depth += 1
                at += 2
            elif pair == "*/":
                depth -= 1
                at += 2
            else:
                at += 1
        elif pair == "/*":
            out.append(" ")
            depth = 1
            at += 2
        elif pair == "//":
            end = text.find("\n", at)
            at = len(text) if end < 0 else end
        elif text[at] == '"':
            match = TOKEN.match(text, at)
            if match is None:
                message = "unterminated Blood string"
                raise ValueError(message)
            out.append(match[0] if strings else " ")
            at = match.end()
        else:
            out.append(text[at])
            at += 1
    if depth:
        message = "unterminated Blood comment"
        raise ValueError(message)
    return "".join(out)


def tokens(text: str) -> list[str]:
    """Return declaration tokens without comments or white space."""
    return TOKEN.findall(clean(text))


def validate(root: Path, version: str) -> None:
    """Reject foreign interfaces, dependencies and unpinned native packages."""
    workspace = root / "workspace.blood"
    expected = 'Workspace { members: ["hep_spectral", "check"], toolchain: "0.0.25" }'
    if tokens(workspace.read_text()) != tokens(expected):
        message = f"{workspace}: expected the pinned Blood workspace"
        raise ValueError(message)
    library = root / "hep_spectral/package.blood"
    expected = f'Package {{ name: "ricemath_hep_spectral", version: "{version}", caps: [] }}'
    if tokens(library.read_text()) != tokens(expected):
        message = f"{library}: expected matching version, empty caps and no dependencies"
        raise ValueError(message)
    replay = root / "check/package.blood"
    expected = ('Package { name: "check" entry: "check.main" '
                'deps: [Dep { name: "ricemath_hep_spectral" }] caps: [.Env, .Fs, .Stdio] }')
    if tokens(replay.read_text()) != tokens(expected):
        message = f"{replay}: only the native package dependency is permitted"
        raise ValueError(message)
    validate_sources(root)
    for path in sorted(root.rglob("package.blood")):
        if re.search(r"\bffi\b", clean(path.read_text(), strings=False)):
            message = f"{path}: ffi is forbidden"
            raise ValueError(message)


def validate_sources(root: Path) -> None:
    """Check foreign interfaces and library operations in each native source."""
    for path in sorted(root.rglob("*.blood")):
        code = clean(path.read_text(), strings=False)
        if re.search(r"\bextern\b", code):
            message = f"{path}: extern is forbidden"
            raise ValueError(message)
        if not path.is_relative_to(root / "hep_spectral"):
            continue
        is_test = path.stem.endswith("_tests") or "tests" in path.relative_to(root).parts
        if not is_test and re.search(r"\bstd\s*\.\s*sys\s*\.", code):
            message = f"{path}: non-test std.sys. access is forbidden"
            raise ValueError(message)
        for name in BANNED:
            if re.search(rf"\b{name}\s*(?:<[^;{{}}]*>)?\s*\(", code):
                message = f"{path}: prohibited library call {name}"
                raise ValueError(message)


def test_count(root: Path) -> int:
    """Count declared tests in all workspace sources, outside comments and strings."""
    return sum(
        len(re.findall(r'(?m)^\s*test\s+"', clean(path.read_text())))
        for path in root.rglob("*.blood")
    )


def check_counts(output: str, expected: int) -> None:
    """Require a fresh complete test run, with no cached execution summary."""
    summary = (
        f"picked={expected} executed={expected} passed={expected} failed=0 skipped=0 refused=0"
    )
    matches = re.findall(
        r"(?m)\bpicked=\d+ executed=\d+ passed=\d+ failed=\d+ skipped=\d+ refused=\d+$",
        output,
    )
    if expected == 0 or matches != [summary] or re.search(r"\bcached=", output):
        message = f"Blood: expected fresh test summary: {summary}"
        raise ValueError(message)


def prepare() -> None:
    """Recreate the build directory and copy sources without any compiler stores."""
    if TARGET.exists():
        shutil.rmtree(TARGET)
    TARGET.mkdir(parents=True)
    shutil.copytree(BLOOD, TARGET / "work", ignore=shutil.ignore_patterns(".blood"))
    # Replay exact private source copies in the check package, without API exports.
    for path in sorted((BLOOD / "hep_spectral").glob("math_*.blood")):
        if path.stem.endswith("_tests"):
            continue
        (TARGET / "work/check" / path.name).write_text(
            path.read_text().replace("namespace ricemath_hep_spectral", "namespace check", 1)
        )


def variants() -> None:
    """Make independent missing, duplicate and one-bit corruptions of the Rust output."""
    data = (TARGET / "table.tsv").read_bytes()
    rows = data.splitlines(keepends=True)
    if len(rows) < 2:
        message = "Blood: reference table must contain multiple rows"
        raise ValueError(message)
    (TARGET / "missing.tsv").write_bytes(b"".join(rows[1:]))
    (TARGET / "duplicate.tsv").write_bytes(data + rows[0])
    names = sorted({row.split(b"\t")[0] for row in rows if row[:1].islower()})
    for name in names:
        selected = [row for row in rows if row.startswith(name + b"\t")]
        rest = b"".join(row for row in rows if not row.startswith(name + b"\t"))
        prefix = TARGET / ("fault-" + name.decode())
        prefix.with_name(prefix.name + "-missing.tsv").write_bytes(rest)
        prefix.with_name(prefix.name + "-duplicate.tsv").write_bytes(data + selected[0])
        fields = selected[0].rstrip(b"\n").split(b"\t")
        pulse_names = (
            b"optimal_filter",
            b"apply_filter",
            b"beam_tune",
            b"wiener_deconvolve",
            b"compound_poisson",
            b"smear",
            b"linear_tensor",
            b"event_isotropy",
        )
        if name.startswith(pulse_names):
            # Pulse and pileup rows end in hexadecimal bits or an error text: change the last byte.
            fields[-1] = fields[-1][:-1] + bytes([fields[-1][-1] ^ 1])
        else:
            component = 4 if len(fields) == 8 else 3
            fields[component] = str(int(fields[component]) ^ 1).encode()
        changed = b"\t".join(fields) + b"\n"
        corrupted = data.replace(selected[0], changed, 1)
        prefix.with_name(prefix.name + "-bit.tsv").write_bytes(corrupted)
    bit = bytearray(data)
    # Change a result byte, keeping all inputs and the table structure intact.
    at = data.index(b"\n") - 1
    bit[at] ^= 1
    (TARGET / "bit.tsv").write_bytes(bit)


def self_test() -> None:
    """Given each invalid native boundary, then reject it in an isolated copy."""
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    with tempfile.TemporaryDirectory(prefix="blood-boundaries-") as folder:
        root = Path(folder) / "blood"
        shutil.copytree(BLOOD, root, ignore=shutil.ignore_patterns(".blood"))
        validate(root, version)
        cases = [
            ("workspace.blood", 'toolchain: "0.0.25"', ""),
            ("hep_spectral/package.blood", 'version: "' + version + '"', 'version: "9.9.9"'),
            ("hep_spectral/package.blood", "caps: []", "caps: [.Fs]"),
            ("hep_spectral/package.blood", "caps: []", "caps: [], deps: []"),
            ("hep_spectral/package.blood", "caps: []", "caps: [], test_deps: []"),
            ("check/package.blood", "entry:", "ffi: [], entry:"),
            ("check/package.blood", 'Dep { name: "ricemath_hep_spectral" }',
             'Dep { name: "host_library" }'),
            ("check/check.blood", "namespace check", "namespace check\nextern fn bad()"),
            (
                "hep_spectral/error.blood",
                "namespace ricemath_hep_spectral",
                'namespace ricemath_hep_spectral\nfn bad() { std.sys.Fs.read_text("x") }',
            ),
        ]
        cases += [
            (
                "hep_spectral/error.blood",
                "namespace ricemath_hep_spectral",
                f"namespace ricemath_hep_spectral\nfn bad() {{ std.math.{name}(1) }}",
            )
            for name in BANNED
        ]
        for name, old, new in cases:
            path = root / name
            original = path.read_text()
            path.write_text(original.replace(old, new, 1))
            try:
                validate(root, version)
            except ValueError as error:
                if str(path) not in str(error):
                    message = f"rejection must name {path}"
                    raise AssertionError(message) from error
            else:
                message = f"accepted invalid boundary: {name}: {new}"
                raise AssertionError(message)
            finally:
                path.write_text(original)
        path = root / "hep_spectral/error.blood"
        path.write_text(
            path.read_text() + "\n// extern std.sys.Fs\n/* extern /* nested */ std.sys.Fs */\n"
        )
        validate(root, version)
    summary = "picked=2 executed=2 passed=2 failed=0 skipped=0 refused=0"
    check_counts(summary, 2)
    for output, count in (
        (summary, 0),
        (summary, 1),
        (summary.replace("picked=2", "picked=1"), 2),
        (summary.replace("executed=2", "executed=0"), 2),
        (summary.replace("passed=2", "passed=1"), 2),
        (summary.replace("failed=0", "failed=1"), 2),
        (summary.replace("skipped=0", "skipped=1"), 2),
        (summary.replace("refused=0", "refused=1"), 2),
        ("executed=0 cached=2", 2),
        (summary + "\n" + summary, 2),
    ):
        try:
            check_counts(output, count)
        except ValueError:
            continue
        message = "accepted an invalid test summary"
        raise AssertionError(message)
    # Given comment-only names, when lexed, then they are not native operations.
    assert clean('// extern\n/* std.sys.Fs */ "extern"', strings=False).strip() == ""
    assert clean("exp/* comment */(1)", strings=False) == "exp (1)"
    assert test_count(BLOOD) > 0
    print("Blood boundary and test-summary self-test: ok")


def main() -> None:
    """Run one focused gate check."""
    match sys.argv[1:]:
        case ["--self-test"]:
            self_test()
        case ["--prepare"]:
            prepare()
        case ["--counts"]:
            check_counts(sys.stdin.read(), test_count(TARGET / "work"))
        case ["--variants"]:
            variants()
        case ["--replay"]:
            count = len((TARGET / "table.tsv").read_bytes().splitlines())
            if count == 0 or sys.stdin.read().strip() != f"compared {count} lines":
                message = "Blood: missing successful replay count"
                raise ValueError(message)
        case []:
            version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
            validate(BLOOD, version)
            print("Blood native package boundaries: ok")
        case _:
            message = "unknown Blood check argument"
            raise ValueError(message)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError) as error:
        sys.exit(str(error))
