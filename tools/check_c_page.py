"""Build and run each complete C program of docs/c-api.md; compare it with the output block.

Usage: check_c_page.py LIBRARY.a
A complete program is a `c` block with `int main`. The `text` block after it is its output.
The check fails when the page has no complete program.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = "docs/c-api.md"
BLOCK = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)
FLAGS = ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"]


def programs(text: str) -> list[tuple[str, str | None]]:
    """Return each complete program with the output block that follows it, or None."""
    blocks = BLOCK.findall(text)
    found: list[tuple[str, str | None]] = []
    for i, (kind, body) in enumerate(blocks):
        if kind == "c" and "int main" in body:
            after = blocks[i + 1] if i + 1 < len(blocks) else ("", "")
            found.append((body, after[1] if after[0] == "text" else None))
    return found


def run(code: str, library: str, folder: Path, number: int) -> str:
    """Compile the program, link it with the library, run it and return its output."""
    source, binary = folder / f"p{number}.c", folder / f"p{number}"
    source.write_text(code, encoding="utf-8")
    command = ["cc", *FLAGS, "-I", str(ROOT / "capi/include"), str(source), library]
    command += ["-ldl", "-lpthread", "-lm", "-o", str(binary)]
    subprocess.run(command, check=True)
    return subprocess.run([str(binary)], capture_output=True, text=True, check=True).stdout


def main() -> None:
    """Check the page."""
    if len(sys.argv) != 2:
        sys.exit("usage: check_c_page.py LIBRARY.a")
    found = programs((ROOT / PAGE).read_text(encoding="utf-8"))
    if not found:
        sys.exit(f"{PAGE}: no complete program")
    with tempfile.TemporaryDirectory() as tmp:
        for number, (code, expected) in enumerate(found):
            if expected is None:
                sys.exit(f"{PAGE}: program {number + 1} has no output block")
            got = run(code, sys.argv[1], Path(tmp), number)
            if got != expected:
                sys.exit(f"{PAGE}: program {number + 1}: output {got!r} is not {expected!r}")
    print(f"C page: good, {len(found)} program(s)")


if __name__ == "__main__":
    main()
