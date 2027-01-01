"""Acceptance tests for the typed Python interface."""

import ctypes as c
import doctest
import inspect
import math
import os
import re
import struct
import unittest
from array import array
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from types import TracebackType
from typing import Self, get_type_hints

import pyrmathhepspectral as hs

ROOT = Path(__file__).resolve().parents[2]


def numbers(text: str) -> list[float]:
    """Read a generated fixture list."""
    return [float(item) for item in text.split(",") if item]


class Rejection:
    """Check exceptions without a third-party test dependency."""

    def __init__(self, kind: type[BaseException], match: str = "") -> None:
        """Set the expected exception type and optional message."""
        self.kind = kind
        self.match = match
        self.value: BaseException | None = None

    def __enter__(self) -> Self:
        """Return the capture object."""
        return self

    def __exit__(
        self,
        _kind: type[BaseException] | None,
        value: BaseException | None,
        _traceback: TracebackType | None,
    ) -> bool:
        """Verify the exception and retain its details."""
        assert isinstance(value, self.kind), f"expected {self.kind}, got {value}"
        assert self.match in str(value)
        self.value = value
        return True


def phi_for(law: str, t: float) -> complex:
    """Evaluate the fixture characteristic function."""
    if law == "normal":
        return complex(math.exp(-t * t / 2))
    if law == "cauchy":
        return complex(math.exp(-t))
    if law == "laplace":
        return complex(1 / (1 + t * t))
    return complex(
        (1 - 3 * t * t) / (1 + t * t) ** 3, (3 * t - t * t * t) / (1 + t * t) ** 3
    )


def evaluate(
    name: str, a: list[str], want: list[float], scale: float
) -> tuple[list[float], float]:
    """Dispatch fixture rows with the Rust tests' error budgets."""
    tolerance = 512 * math.ulp(1.0) * scale
    simple = {
        "fox_wolfram": lambda: hs.fox_wolfram(
            [numbers(a[0])[j : j + 3] for j in range(0, len(numbers(a[0])), 3)],
            moments=len(want),
        ),
        "smear": lambda: hs.smear(numbers(a[2]), float(a[0]), float(a[1])),
        "langaus": lambda: [
            hs.langaus_pdf(float(a[0]), [0.0, 1.0, float(a[1])]),
            hs.langaus_cdf(float(a[0]), [0.0, 1.0, float(a[1])]),
        ],
        "compound_poisson": lambda: hs.compound_poisson(
            float(a[0]), numbers(a[1]), n=len(want)
        ),
        "wiener_deconvolve": lambda: hs.wiener_deconvolve(
            *[numbers(item) for item in a]
        ),
        "jet_image_filter": lambda: hs.jet_image_filter(
            numbers(a[2]), [int(a[0]), int(a[1])], numbers(a[5]), [int(a[3]), int(a[4])]
        ),
    }
    if name in simple:
        got = simple[name]()
    elif name == "optimal_filter":
        result = hs.optimal_filter(*[numbers(item) for item in a])
        got = result[0] + result[1]
        assert result[2][0] > 0
        assert result[2][1] > 0
    elif name == "beam_tune":
        turns = [
            math.cos(2 * math.pi * (want[0] * j + float(a[1])))
            for j in range(int(a[0]))
        ]
        got = [hs.beam_tune(turns)]
        tolerance = 1e-6 * scale
    elif name == "transverse_momentum":

        def integrand(b: float) -> float:
            return (
                math.exp(-b * b / 2)
                if a[0] == "gauss"
                else 1 / ((1 + b * b) * math.sqrt(1 + b * b))
            )

        got = [hs.transverse_momentum(integrand, float(a[1]), 0.001, 4096)[0]]
        tolerance = 1e-10 * scale
    elif name == "characteristic_inversion":
        tolerance = 1e-10 if a[0] in {"normal", "cauchy"} else 1e-7
        limits = [tolerance, 1e8, 200000]
        got = [
            hs.density_at(lambda t: phi_for(a[0], t), float(a[1]), limits)[0],
            hs.distribution_at(lambda t: phi_for(a[0], t), float(a[1]), limits)[0],
        ]
        tolerance *= scale
    else:
        message = f"unhandled fixture {name}"
        raise AssertionError(message)
    if name == "compound_poisson":
        other = hs.compound_poisson_panjer(float(a[0]), numbers(a[1]), n=len(want))
        assert all(abs(x - y) <= tolerance for x, y in zip(other, want, strict=True))
    return got, tolerance


class PackageTests(unittest.TestCase):
    """Given the Rust API, expose documented Python calls and replay its fixtures."""

    def test_coverage(self) -> None:
        """Given each Rust function, its Python call has hints and a docstring."""
        header = (ROOT / "capi/include/ricemath_hep_spectral.h").read_text()
        names = re.findall(r"int32_t rm_hepspectral_(\w+)\(", header)
        rust_names = {
            name
            for path in (ROOT / "src").glob("*.rs")
            for name in re.findall(r"pub fn (\w+)", path.read_text())
        }
        page = (ROOT / "python/README.md").read_text()
        deferred = set()
        section = page.split(
            "## Forms with uncertainty that are not in this language yet\n", 1
        )[1]
        for name, reason in re.findall(
            r"^\| `(\w+)` \| ([^|]+) \|$", section.split("\n## ", 1)[0], re.MULTILINE
        ):
            assert reason.strip(), name
            assert name.endswith(("_u", "_propagate")), name
            plain = name.removesuffix("_u").removesuffix("_propagate")
            assert plain in names, name
            assert name in rust_names, name
            assert name not in names, name
            assert not hasattr(hs, name), name
            assert name not in deferred, name
            deferred.add(name)
        assert rust_names <= set(names) | deferred
        for name in names:
            # The forms of this language come with its own task.
            if name.endswith(("_f32", "_ratio", "_i64")):
                continue
            with self.subTest(name=name):
                function = getattr(hs, name)
                hints = get_type_hints(function)
                assert "return" in hints
                for parameter in inspect.signature(function).parameters:
                    assert parameter in hints
                assert ">>>" in (function.__doc__ or "")

    def test_batch_bits_and_buffers(self) -> None:
        """Given tables and double buffers, each batch preserves scalar bits."""
        parameters = [0.5, 1.25, 0.5]
        for plain, batch in ((hs.langaus_pdf, hs.langaus_pdf_batch),
                             (hs.langaus_cdf, hs.langaus_cdf_batch)):
            for n in (0, 1, 63, 64, 65, 200):
                data = [-3.0 + 0.173 * i for i in range(n)]
                want = [struct.pack("d", plain(x, parameters)) for x in data]
                for source in (
                    data, array("d", data), memoryview(array("d", data)),
                    (c.c_double.__ctype_be__ * n)(*data),
                ):
                    got = batch(source, parameters)
                    assert [struct.pack("d", x) for x in got] == want
            view = memoryview(array("d", [0.0, 9.0, 1.0, 9.0]))[::2]
            assert batch(view, parameters) == batch([0.0, 1.0], parameters)
            assert batch(view[::-1], parameters) == batch([1.0, 0.0], parameters)
            with Rejection(hs.HepSpectralError, "buffer of doubles"):
                batch(array("i", [0, 1]), parameters)

    def test_batch_invalid_inputs(self) -> None:
        """Given a bad row or parameter count, batches report the scalar error."""
        for plain, batch in ((hs.langaus_pdf, hs.langaus_pdf_batch),
                             (hs.langaus_cdf, hs.langaus_cdf_batch)):
            for bad in (math.nan, math.inf, -math.inf):
                with Rejection(hs.HepSpectralError) as scalar_error:
                    plain(bad, [0.0, 1.0, 0.5])
                with Rejection(hs.HepSpectralError) as batch_error:
                    batch([0.0, bad, 1.0], [0.0, 1.0, 0.5])
                assert str(batch_error.value) == str(scalar_error.value)
            with Rejection(hs.HepSpectralError, "parameters"):
                batch([0.0], [0.0, 1.0])
            with Rejection(hs.HepSpectralError, "width"):
                batch([0.0, 1.0], [0.0, -1.0, 0.5])

    def test_event_shapes(self) -> None:
        """Given event shape fixtures, Python matches them and rejects bad input."""
        rows = (ROOT / "tests/fixtures/event_shapes.tsv").read_text().splitlines()[2:]
        for row in rows:
            name, args, error, value, scale = row.split("\t")
            if error:
                flat, _, ring = args.partition(";")
                nums = numbers(flat)
                moms = list(zip(*[iter(nums)] * 3, strict=True))
                with Rejection(hs.HepSpectralError) as caught:
                    if name == "thrust":
                        hs.thrust(moms)
                    elif name == "tensors":
                        hs.sphericity(moms)
                    else:
                        hs.event_isotropy(moms, int(ring))
                assert isinstance(caught.value, hs.HepSpectralError)
                assert caught.value.name == error.partition(":")[2], name
                if name == "tensors":
                    with Rejection(hs.HepSpectralError):
                        hs.linear_tensor(moms)
                continue
            want = numbers(value)
            tolerance = 1024 * math.ulp(1.0) * float(scale)
            if name == "event_isotropy":
                flat, ring = args.split(";")
                nums = numbers(flat)
                got = [
                    hs.event_isotropy(
                        list(zip(*[iter(nums)] * 3, strict=True)), int(ring)
                    )
                ]
            else:
                nums = numbers(args)
                moms = list(zip(*[iter(nums)] * 3, strict=True))
                if name == "thrust":
                    t = hs.thrust(moms)
                    got = [t[0], t[4], t[8]]
                else:
                    sph, lin = hs.sphericity(moms), hs.linear_tensor(moms)
                    got = [*sph[:2], *lin[:2], *sph[2:5], *lin[2:5]]
            assert len(got) == len(want)
            for actual, expected in zip(got, want, strict=True):
                assert abs(actual - expected) <= tolerance
        with Rejection(hs.HepSpectralError):
            hs.thrust([])
        with Rejection(hs.HepSpectralError):
            hs.event_isotropy([[1.0, 0.0, 0.0]], 0)

    def test_event_isotropy_work_len_saturates(self) -> None:
        """Given counts near size_t's limit, the work length saturates without allocation."""
        max_size = (1 << (8 * struct.calcsize("P"))) - 1
        for particles, want in (
            (0, 0),
            (1, 2),
            (max_size // 2, max_size - 1),
            (max_size // 2 + 1, max_size),
            (max_size, max_size),
        ):
            assert hs.event_isotropy_work_len(particles) == want

    def test_fixture_replay(self) -> None:
        """Given generated fixtures, Python reproduces each recipe's reference values."""
        rows = (ROOT / "tests/fixtures/values.tsv").read_text().splitlines()[2:]
        for row in rows:
            name, args, error, value, scale = row.split("\t")
            a = args.split(";")
            if error:
                with Rejection(hs.HepSpectralError) as caught:
                    evaluate(name, a, [0.0] * 4, 1.0)
                assert isinstance(caught.value, hs.HepSpectralError)
                assert caught.value.name == error.partition(":")[2], name
                continue
            want = numbers(value)
            tolerance = 512 * math.ulp(1.0) * float(scale)
            with self.subTest(name=name, args=args[:40]):
                got, tolerance = evaluate(name, a, want, float(scale))
                assert len(got) == len(want)
                for actual, expected in zip(got, want, strict=True):
                    assert abs(actual - expected) <= tolerance

    def test_errors_and_threads(self) -> None:
        """Given rejected inputs in four threads, details remain local to each call."""

        def exercise(index: int) -> None:
            for _ in range(8):
                call, argument = (
                    (lambda: hs.beam_tune([1.0]), "turns")
                    if index % 2
                    else (lambda: hs.smear([1.0], 0.0, 1.0), "step")
                )
                with Rejection(hs.HepSpectralError) as caught:
                    call()
                assert isinstance(caught.value, ValueError)
                assert caught.value.kind > 0
                assert caught.value.name == argument
                assert caught.value.reason
                assert hs.smear([1.0], 1.0, 0.0) == [1.0]

        with ThreadPoolExecutor(max_workers=4) as pool:
            list(pool.map(exercise, range(4)))

    def test_callback_exception(self) -> None:
        """Given a callback exception, preserve it across the C boundary."""

        def broken(_: float) -> complex:
            msg = "callback failure"
            raise LookupError(msg)

        with Rejection(LookupError, match="callback failure"):
            hs.density_at(broken, 0.0, [1e-5, 100.0, 100])

    def test_examples(self) -> None:
        """Given documented examples, their output is executable."""
        assert doctest.testmod(hs, raise_on_error=True, verbose=False).failed == 0
        assert (
            doctest.testfile(
                str(ROOT / "python/README.md"),
                module_relative=False,
                raise_on_error=True,
                verbose=False,
            ).failed
            == 0
        )

    def test_langaus_mode(self) -> None:
        """Given valid parameters, langaus_mode is finite; given a bad width, it names width."""
        mode = hs.langaus_mode([0.0, 1.0, 0.0])
        assert math.isfinite(mode)
        assert mode < 0
        assert hs.langaus_mode([0.0, 1.0, 0.5]) > mode
        with Rejection(hs.HepSpectralError, "width"):
            hs.langaus_mode([0.0, -1.0, 0.5])

    def test_uncertainties(self) -> None:
        """Given independent errors, value bits match and invalid deviations name std_dev."""
        text = os.environ.get("HEP_SPECTRAL_REFERENCE_BITS", "")
        if not text.strip():
            self.fail(
                "HEP_SPECTRAL_REFERENCE_BITS is empty: the reference data was not made"
            )
        references = dict(line.split(":", 1) for line in text.splitlines())
        x = [1.0, 2.0, 3.0, 2.0]
        turns = [1.0, 0.0, -1.0, 0.0] * 8
        cases = [
            (hs.smear, (x, 1.0, 0.5)),
            (hs.smear_kernel, (x, [0.25, 0.5, 0.25])),
            (hs.wiener_deconvolve, (x, [1.0, 0.0, 0.0, 0.0], [0.1] * 4, [1.0] * 4)),
            (hs.jet_image_filter, (x, [2, 2], [1.0], [1, 1])),
            (hs.fox_wolfram, ([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],)),
            (hs.beam_tune, (turns,)),
            (hs.langaus_pdf, (1.0, [0.0, 1.0, 0.5])),
            (hs.langaus_cdf, (1.0, [0.0, 1.0, 0.5])),
            (hs.apply_filter, (x, [1.0] * 4, [0.25] * 4)),
            (hs.compound_poisson, (1.0, [0.0, 1.0])),
        ]

        def flatten(value: object) -> list[float]:
            if isinstance(value, (float, int)):
                return [float(value)]
            return [part for item in value for part in flatten(item)]

        for function, args in cases:
            with self.subTest(function=function.__name__):
                plain = flatten(function(*args))
                value, uncertainty = function(*args, std_dev=0.0)
                assert [struct.pack("d", v) for v in flatten(value)] == [
                    struct.pack("d", v) for v in plain
                ]
                assert all(v == 0.0 for v in flatten(uncertainty))
                positive = function(*args, std_dev=0.001)
                if function.__name__ not in references:
                    self.fail(
                        f"no reference line for {function.__name__} in HEP_SPECTRAL_REFERENCE_BITS"
                    )
                bits = ",".join(
                    f"{struct.unpack('Q', struct.pack('d', v))[0]:016x}"
                    for v in flatten(positive)
                )
                assert bits == references[function.__name__]
                assert all(v >= 0 and math.isfinite(v) for v in flatten(positive[1]))
                for invalid in (-1.0, math.nan, math.inf, []):
                    with Rejection(hs.HepSpectralError) as caught:
                        function(*args, std_dev=invalid)
                    assert caught.value.name == "std_dev"


if __name__ == "__main__":
    unittest.main()
