"""Run the Python example of docs/guide/numbers-with-an-uncertainty.md and compare its output."""

import contextlib
import io
import re
import unittest
from pathlib import Path

PAGE = Path(__file__).resolve().parents[2] / "docs/guide/numbers-with-an-uncertainty.md"


class GuideExample(unittest.TestCase):
    """The output of the example is the output on the page."""

    def test_python_example(self) -> None:
        """Given the page, when the Python block runs, then it prints the next text block."""
        text = PAGE.read_text(encoding="utf-8")
        found = re.search(r"```python\n(.*?)```\n\n```text\n(.*?)```", text, re.DOTALL)
        assert found is not None
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            exec(compile(found.group(1), "guide", "exec"), {})  # noqa: S102
        self.assertEqual(out.getvalue(), found.group(2))


if __name__ == "__main__":
    unittest.main()
