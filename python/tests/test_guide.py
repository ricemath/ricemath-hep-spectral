"""Run the Python example of docs/guide/numbers-with-an-uncertainty.md and compare its output."""

import contextlib
import io
import re
import runpy
import tempfile
import unittest
from pathlib import Path

PAGE = Path(__file__).resolve().parents[2] / "docs/guide/numbers-with-an-uncertainty.md"


def test_python_example() -> None:
    """Given the page, when the Python block runs, then it prints the next text block."""
    text = PAGE.read_text(encoding="utf-8")
    found = re.search(r"```python\n(.*?)```\n\n```text\n(.*?)```", text, re.DOTALL)
    assert found is not None
    out = io.StringIO()
    with tempfile.TemporaryDirectory() as folder:
        script = Path(folder) / "guide_example.py"
        script.write_text(found.group(1), encoding="utf-8")
        with contextlib.redirect_stdout(out):
            runpy.run_path(str(script))
    assert out.getvalue() == found.group(2)


def load_tests(loader: unittest.TestLoader, tests: unittest.TestSuite, pattern: str | None) -> unittest.TestSuite:
    """Give unittest discovery the function above."""
    return unittest.TestSuite([unittest.FunctionTestCase(test_python_example)])


if __name__ == "__main__":
    unittest.main()
