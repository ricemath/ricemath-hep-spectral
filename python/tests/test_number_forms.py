"""Number-form dispatch and coverage of the public Python functions."""

import ast
import csv
import importlib
import inspect
import math
import re
import sys
import unittest
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path
from unittest.mock import patch

import pyrmathhepspectral as hs
from pyrmathhepspectral import _native, _native32
from pyrmathhepspectral._dispatch import _checked
from pyrmathhepspectral._forms import _SUPPORTED
from test_package import Rejection

ROOT = Path(__file__).resolve().parents[2]


def _convert(value: object, kind: Callable[[float], object]) -> object:
    """Convert only real leaves; shape and count arguments stay integers."""
    if isinstance(value, float):
        return kind(value)
    if isinstance(value, list):
        return [_convert(item, kind) for item in value]
    return value


def _examples() -> dict[str, tuple]:
    """Use the table examples; supply docstring inputs where its example is empty."""
    examples = {
        "langaus_pdf_batch": ([0.0], [0.0, 1.0, 0.5]),
        "langaus_cdf_batch": ([0.0], [0.0, 1.0, 0.5]),
        "langaus_mode": ([0.0, 1.0, 0.0],),
        "thrust": ([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]],),
        "sphericity": ([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]],),
        "linear_tensor": ([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]],),
        "event_isotropy": ([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]], 4),
        "fox_wolfram": ([[1.0, 0.0, 0.0]],),
        "density_at": (
            lambda t: complex(math.exp(-t * t / 2)),
            0.0,
            [1e-10, 40.0, 10000],
        ),
        "distribution_at": (
            lambda t: complex(math.exp(-t * t / 2)),
            0.0,
            [1e-10, 40.0, 10000],
        ),
        "transverse_momentum": (lambda b: math.exp(-b * b / 2), 1.0, 0.001, 4096),
    }
    table = (ROOT / "docs/number-forms.tsv").open()
    with table:
        for row in csv.DictReader(table, delimiter="\t"):
            name, text = row["function"], row["example"]
            if not text or name in {
                "transverse_momentum",
                "density_at",
                "distribution_at",
            }:
                continue
            text = text.split(", &mut")[0].replace("&", "").replace("_f64", "")
            text = re.sub(
                r"Langaus \{ location: (.*?), width: (.*?), sigma: (.*?) \}",
                r"[\1, \2, \3]",
                text,
            )
            # Parse only numeric list/tuple literals from repository data.
            examples[name] = ast.literal_eval("(" + text + ",)")
    return examples


def _close(actual: object, expected: object) -> None:
    """Compare nested results with a bound in units of binary32 precision."""
    if isinstance(actual, list):
        assert isinstance(expected, list)
        assert len(actual) == len(expected)
        for left, right in zip(actual, expected, strict=True):
            _close(left, right)
    else:
        assert isinstance(actual, (float, int))
        assert isinstance(expected, (float, int))
        assert math.isclose(
            actual, expected, rel_tol=1024 * 2**-23, abs_tol=1024 * 2**-23
        )


class TestNumberForms(unittest.TestCase):
    """Real arguments select the matching native number form."""

    def test_shared_count_and_single_conversion(self) -> None:
        """Given plain inputs, when dispatched, then reuse checks and convert once."""
        assert _native32.count is _native.count
        expected = hs.smear_scratch_len.__wrapped__(4, 1.0, 0.0)
        with patch("pyrmathhepspectral._dispatch._checked", wraps=_checked) as checked:
            assert hs.smear_scratch_len(4, 1.0, 0.0) == expected
        assert checked.call_count == 2

    def test_rounded_integer_rejection(self) -> None:
        """Given 2**53 + 1, when a rounded form runs, then it rejects the integer."""
        for name, args in (
            ("langaus_pdf", (2**53 + 1, [0.0, 1.0, 0.5])),
            ("langaus_cdf", (2**53 + 1, [0.0, 1.0, 0.5])),
            ("smear_scratch_len", (4, 2**53 + 1, 0.0)),
            ("apply_filter", ([2**53 + 1], [1.0], [1.0])),
        ):
            with self.subTest(name=name), Rejection(hs.HepSpectralError):
                getattr(hs, name)(*args)

    def test_ratio_and_bool(self) -> None:
        """Given exact inputs, when dispatched, then ratios work and bool is refused."""
        assert hs.smear_scratch_len(
            4, Fraction(1), Fraction(0)
        ) == hs.smear_scratch_len(4, 1.0, 0.0)
        with Rejection(hs.HepSpectralError):
            hs.langaus_pdf(x=True, parameters=[0.0, 1.0, 0.5])
        with Rejection(ZeroDivisionError):
            hs.langaus_pdf(Fraction(1, 0), [0.0, 1.0, 0.5])
        with Rejection(hs.HepSpectralError):
            hs.smear([True], 1.0, 0.0)
        with Rejection(hs.HepSpectralOverflowError):
            hs.langaus_pdf(Fraction(1, 2**64), [0.0, 1.0, 0.5])

    def test_table_coverage(self) -> None:
        """Given each table form, when called, then Python supplies it or documents its limit."""
        numpy = importlib.import_module("numpy")
        stub = Path(hs.__file__).with_suffix(".pyi").read_text()
        assert "Real: TypeAlias = float | int | Fraction | _Float32" in stub
        examples = _examples()
        page = (ROOT / "python/README.md").read_text()
        with (ROOT / "docs/number-forms.tsv").open() as table:
            rows = list(csv.DictReader(table, delimiter="\t"))
        for row in rows:
            name = row["function"]
            if row["f64"] == "-":
                continue
            args = examples[name]
            function = getattr(hs, name)
            plain = function(*args)
            for form, kind in (
                ("f32", numpy.float32),
                ("integer", int),
                ("ratio", Fraction),
            ):
                if row[form] == "-":
                    assert form not in _SUPPORTED[name]
                    continue
                with self.subTest(name=name, form=form):
                    if form not in _SUPPORTED[name]:
                        assert name == "apply_filter"
                        assert form in {"integer", "ratio"}
                        assert f"`{name}`" in page
                        assert "converted" in page
                        continue
                    converted = self._form_args(name, args, form, kind)
                    if form == "f32":
                        with patch.object(
                            _native32, "call", wraps=_native32.call
                        ) as calls:
                            result = function(*converted)
                        assert calls.call_count > 0
                        assert all(
                            call.args[0].endswith("_f32")
                            for call in calls.call_args_list
                        )
                    else:
                        with patch.object(_native, "call", wraps=_native.call) as calls:
                            result = function(*converted)
                        assert calls.call_args.args[0].endswith("_ratio")
                    _close(result, plain)
            if row["uncertain"] == "yes":
                if "std_dev" in inspect.signature(function).parameters:
                    self._uncertainty(name, args, numpy.float32)
                else:
                    # Rust-only forms need the same explicit deferral as API coverage.
                    deferred = page.split(
                        "## Forms with uncertainty that are not in this language yet\n",
                        1,
                    )[1].split("\n## ", 1)[0]
                    assert not hasattr(hs, name + "_u"), name
                    assert re.search(
                        rf"^\| `{re.escape(name)}_u` \| [^|\n]*\S[^|\n]* \|$",
                        deferred,
                        re.MULTILINE,
                    ), f"{name}_u has no Python form or documented reason"

    def _form_args(
        self, name: str, args: tuple, form: str, kind: Callable[[float], object]
    ) -> tuple:
        """Keep structure fields at f64 for scalar ratio exports."""
        converted = tuple(_convert(arg, kind) for arg in args)
        if form == "integer":
            if name.startswith("langaus_"):
                return int(args[0]), args[1]
            if name == "smear_scratch_len":
                return args[0], int(args[1]), int(args[2])
        return converted

    def _uncertainty(
        self, name: str, args: tuple, float32: Callable[[float], object]
    ) -> None:
        """Compare each supported uncertainty call at both native precisions."""
        function = getattr(hs, name)
        source = (
            args[1] if name.startswith(("langaus_", "compound_poisson")) else args[0]
        )
        zero = _convert(source, lambda _: 0.0)
        single_zero = _convert(source, lambda _: float32(0))
        plain_error = function(*args, std_dev=zero)
        single_args = tuple(_convert(arg, float32) for arg in args)
        with patch.object(_native32, "call", wraps=_native32.call) as calls:
            actual = function(*single_args, std_dev=single_zero)
        assert calls.call_args.args[0].endswith("_f32")
        _close(actual, plain_error)

    def test_mixed_and_overflow(self) -> None:
        """Given mixed values or f32 overflow, when called, then use f64 or reject."""
        numpy = importlib.import_module("numpy")
        assert hs.smear_scratch_len(4, Fraction(1, 2), 0.0) == hs.smear_scratch_len(
            4, 0.5, 0.0
        )
        assert hs.smear_scratch_len(4, 1, Fraction(0)) == hs.smear_scratch_len(
            4, 1.0, 0.0
        )
        with Rejection(hs.HepSpectralError):
            hs.langaus_pdf(
                numpy.float32(math.inf),
                [numpy.float32(0), numpy.float32(1), numpy.float32(0.5)],
            )
        with Rejection(hs.HepSpectralOverflowError):
            _checked(2.0**128, single=True)
        assert "numpy" in sys.modules
