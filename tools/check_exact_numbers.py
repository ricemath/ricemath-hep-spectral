# Exact values use integer fractions; cited marks measurements, exact-ok marks limits or tables.
"""Check Rust decimal literals without rounding their values to binary floats."""

from __future__ import annotations

import argparse
import re
from fractions import Fraction
from pathlib import Path

PASS_CASES = (
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7; 0xFF; 0b1; 0o7; 1_000",
    "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
    '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
    "3f64 + 2_f32 + 1_000.5",
    "#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
    "'a'; '\\n'; '\\u{30}'; b'0'",
    '"0.1"',
    "// 0.1",
    "/* 0.1 /* 0.2 */ 0.3 */",
    'r###"0.1 "# 0.2"###',
    'br#"0.1"#; c"0.2"; b"0.3"',
    '"#[cfg(test)]"; 1.0 / 3.0',
    "0xffu8; 0o7_u64; 0b1usize; 1_u32; 1..=2; 1...2",
    "0.1; // cited: source\n// exact-ok-begin: formula\n0.2\n// exact-ok-end",
    "#[cfg(test)]\n// exact-ok-begin:",
)
FAIL_CASES = (
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:",
    "// cited-begin: source\n0.1\n// cited-end\n0.1",
    "0.1; // note: cited: x",
    "// exact-ok-begin:",
    "// cited-begin:   ",
    "0.1; /* cited: source */",
    'let text = "// cited: source"; 0.1',
    "1..0.1",
    "/* #[cfg(test)] */\n0.1",
    'r#"\n#[cfg(test)]\n"#; 0.1',
    "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.2",
    "// cited-begin:\n\n#[cfg(test)]",
    "/* multi\nline */\n0.1",
)


# Skip non-code before recognizing a number. A tuple index is an integer token.
TOKEN = re.compile(
    r'(?P<block>/\*)|(?P<comment>//[^\n]*)'
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)".*?"(?P=hashes))'
    r'|(?P<string>(?:b|c)?"(?:\\.|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r'|(?P<ident>[^\W\d]\w*)'
    r'|(?P<base>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[ui](?:8|16|32|64|128|size))?)'
    r'|(?P<index>(?<!\.\.)(?<=\.)[0-9][0-9_]*)'
    r'|(?P<number>[0-9][0-9_]*(?:\.(?![.\w])|\.[0-9][0-9_]*)?'
    r'(?:[eE][+-]?[0-9][0-9_]*)?(?:f(?:32|64)|[ui](?:8|16|32|64|128|size))?)'
    r'|(?P<other>.)',
    re.DOTALL,
)
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")
CUTOFF = re.compile(r"^[^\S\n]*#\[cfg\(test\)\][^\S\n]*$", re.MULTILINE)


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested block comment."""
    depth = 1
    position = start + 2
    while depth and position < len(text):
        pair = text[position : position + 2]
        if pair == "/*":
            depth += 1
            position += 2
        elif pair == "*/":
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def blank(text: str) -> str:
    """Mask a token while preserving its lines and column positions."""
    return "".join("\n" if char == "\n" else " " for char in text)


def lex(text: str) -> tuple[str, dict[int, str], list[tuple[int, str]]]:
    """Mask Rust non-code and return line comments and numeric tokens."""
    code: list[str] = []
    comments: dict[int, str] = {}
    numbers: list[tuple[int, str]] = []
    position, line = 0, 1
    while match := TOKEN.match(text, position):
        kind = match.lastgroup
        end = block_end(text, position) if kind == "block" else match.end()
        token = text[position:end]
        hidden = kind in {"block", "comment", "raw", "string", "char"}
        code.append(blank(token) if hidden else token)
        if kind == "comment":
            comments[line] = token[2:].strip()
        if kind == "number":
            numbers.append((line, token))
        line += token.count("\n")
        position = end
    return "".join(code), comments, numbers


def marked_lines(comments: dict[int, str], name: str, stop: int) -> tuple[set[int], list[str]]:
    """Validate marks and collect the lines that they cover."""
    active: set[str] = set()
    marked: set[int] = set()
    errors: list[str] = []
    for line in range(1, stop):
        comment = comments.get(line, "")
        if comment in {"cited-end", "exact-ok-end"}:
            active.discard(comment.removesuffix("-end"))
        if active:
            marked.add(line)
        if match := MARK.fullmatch(comment):
            kind, begin, reason = match.groups()
            if not reason.strip():
                errors.append(f"{name}:{line}: mark {kind}{begin or ''}: needs text")
            else:
                marked.add(line)
                if begin:
                    active.add(kind)
    return marked, errors


def is_exact(literal: str) -> bool:
    """Test the reduced rational denominator without binary float conversion."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    if not any(char in value for char in ".eE") and value.isdigit():
        return True
    if re.search(r"[ui](?:8|16|32|64|128|size)$", value):
        return True
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def check_text(text: str, name: str) -> list[str]:
    """Return diagnostics for unmarked decimal literals in Rust code."""
    code, comments, numbers = lex(text)
    cutoff = CUTOFF.search(code)
    stop = code.count("\n", 0, cutoff.start()) + 1 if cutoff else code.count("\n") + 2
    marked, errors = marked_lines(comments, name, stop)
    errors.extend(
        f"{name}:{line}: literal {literal} is not exact; use a fraction or mark"
        for line, literal in numbers
        if line < stop and line not in marked and not is_exact(literal)
    )
    return errors


def check_scope(root: Path) -> list[str]:
    """Read relative scope paths and return diagnostics, including missing files."""
    errors: list[str] = []
    try:
        names = (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines()
        for name in filter(None, names):
            path = Path(name)
            if path.is_absolute() or ".." in path.parts or not (root / path).is_file():
                return [f"{name}: scope path is not a relative file"]
            errors.extend(check_text((root / path).read_text(encoding="utf-8"), name))
    except (OSError, UnicodeError) as error:
        return [f"check_exact_numbers: {error}"]
    return errors


def self_test() -> list[str]:
    """Exercise every required passing and failing Rust spelling in memory."""
    for text in PASS_CASES:
        if errors := check_text(text, "self-test.rs"):
            return [f"self-test rejected {text!r}: {errors}"]
    for text in FAIL_CASES:
        if not check_text(text, "self-test.rs"):
            return [f"self-test accepted {text!r}"]
    expected = "self-test.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("\n0.3333333333333333", "self-test.rs") != [expected]:
        return ["self-test: wrong literal diagnostic"]
    return []


def main() -> int:
    """Run the in-memory tests or check the listed repository paths."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    errors = self_test() if args.self_test else check_scope(Path.cwd())
    if errors:
        print("\n".join(errors))
        return 1
    label = " self-test" if args.self_test else ""
    print(f"check_exact_numbers{label}: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
