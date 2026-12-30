"""Write each complete C program of docs/c-api.md and its output to a folder.

Usage: check_c_page.py FOLDER
A complete program is a `c` block with `int main`. The `text` block after it is its output.
The gate compiles each pN.c, runs it and compares its output with pN.out.
The check fails when the page has no complete program or a program has no output block.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = "docs/c-api.md"
BLOCK = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


def programs(text: str) -> list[tuple[str, str | None]]:
    """Return each complete program with the output block that follows it, or None."""
    blocks = BLOCK.findall(text)
    found: list[tuple[str, str | None]] = []
    for i, (kind, body) in enumerate(blocks):
        if kind == "c" and "int main" in body:
            after = blocks[i + 1] if i + 1 < len(blocks) else ("", "")
            found.append((body, after[1] if after[0] == "text" else None))
    return found


def main() -> None:
    """Write the programs."""
    if len(sys.argv) != 2:
        sys.exit("usage: check_c_page.py FOLDER")
    found = programs((ROOT / PAGE).read_text(encoding="utf-8"))
    if not found:
        sys.exit(f"{PAGE}: no complete program")
    folder = Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    for number, (code, expected) in enumerate(found):
        if expected is None:
            sys.exit(f"{PAGE}: program {number + 1} has no output block")
        (folder / f"p{number}.c").write_text(code, encoding="utf-8")
        (folder / f"p{number}.out").write_text(expected, encoding="utf-8")
    print(f"C page: {len(found)} program(s)")


if __name__ == "__main__":
    main()
