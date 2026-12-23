"""Acceptance tests for the typed Python interface."""

import inspect
import math
import re
import struct
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import get_type_hints

import pyrmathhepspectral as hs

ROOT = Path(__file__).resolve().parents[2]


def numbers(text: str) -> list[float]:
    """Read a generated fixture list."""
    return [float(item) for item in text.split(",") if item]


class PackageTests(unittest.TestCase):
    """Given the Rust API, expose documented Python calls and replay its fixtures."""

    def test_coverage(self) -> None:
        """Given each Rust function, its Python call has hints and a docstring."""
        header = (ROOT / "capi/include/ricemath_hep_spectral.h").read_text()
        names = re.findall(r"int32_t rm_hepspectral_(\w+)\(", header)
        for name in names:
            if name.endswith("_f32"):
                continue
            with self.subTest(name=name):
                function = getattr(hs, name)
                hints = get_type_hints(function)
                self.assertIn("return", hints)
                for parameter in inspect.signature(function).parameters:
                    self.assertIn(parameter, hints)
                self.assertIn(">>>", function.__doc__ or "")

    def test_fixture_replay(self) -> None:
        """Given generated fixtures, Python reproduces each recipe's reference values."""
        rows = (ROOT / "tests/fixtures/values.tsv").read_text().splitlines()[2:]
        for row in rows:
            name, args, error, value, scale = row.split("\t")
            self.assertFalse(error)
            a = args.split(";")
            want = numbers(value)
            tolerance = 512 * math.ulp(1.0) * float(scale)
            with self.subTest(name=name, args=args[:40]):
                if name == "fox_wolfram":
                    flat = numbers(a[0])
                    got = hs.fox_wolfram([flat[j:j + 3] for j in range(0, len(flat), 3)],
                                         moments=len(want))
                elif name == "smear":
                    got = hs.smear(numbers(a[2]), float(a[0]), float(a[1]))
                elif name == "langaus":
                    p = [0.0, 1.0, float(a[1])]
                    got = [hs.langaus_pdf(float(a[0]), p), hs.langaus_cdf(float(a[0]), p)]
                elif name == "compound_poisson":
                    got = hs.compound_poisson(float(a[0]), numbers(a[1]), n=len(want))
                    other = hs.compound_poisson_panjer(float(a[0]), numbers(a[1]), n=len(want))
                    for actual, expected in zip(other, want, strict=True):
                        self.assertLessEqual(abs(actual - expected), tolerance)
                elif name == "wiener_deconvolve":
                    got = hs.wiener_deconvolve(*[numbers(item) for item in a])
                elif name == "optimal_filter":
                    result = hs.optimal_filter(*[numbers(item) for item in a])
                    got = result[0] + result[1]
                    self.assertGreater(result[2][0], 0)
                    self.assertGreater(result[2][1], 0)
                elif name == "jet_image_filter":
                    got = hs.jet_image_filter(numbers(a[2]), [int(a[0]), int(a[1])],
                                              numbers(a[5]), [int(a[3]), int(a[4])])
                elif name == "beam_tune":
                    turns = [math.cos(2 * math.pi * (want[0] * j + float(a[1])))
                             for j in range(int(a[0]))]
                    got = [hs.beam_tune(turns)]
                    tolerance = 1e-6 * float(scale)
                elif name == "transverse_momentum":
                    def integrand(b: float) -> float:
                        return (math.exp(-b * b / 2) if a[0] == "gauss"
                                else 1 / ((1 + b * b) * math.sqrt(1 + b * b)))
                    got = [hs.transverse_momentum(integrand, float(a[1]), 0.001, 4096)[0]]
                    tolerance = 1e-10 * float(scale)
                elif name == "characteristic_inversion":
                    def phi(t: float) -> complex:
                        if a[0] == "normal":
                            return complex(math.exp(-t * t / 2))
                        if a[0] == "cauchy":
                            return complex(math.exp(-t))
                        if a[0] == "laplace":
                            return complex(1 / (1 + t * t))
                        return complex((1 - 3*t*t) / (1+t*t)**3,
                                       (3*t - t*t*t) / (1+t*t)**3)
                    tolerance = 1e-10 if a[0] in {"normal", "cauchy"} else 1e-7
                    limits = [tolerance, 1e8, 200000]
                    got = [hs.density_at(phi, float(a[1]), limits)[0],
                           hs.distribution_at(phi, float(a[1]), limits)[0]]
                    tolerance *= float(scale)
                else:
                    self.fail(f"unhandled fixture {name}")
                self.assertEqual(len(got), len(want))
                for actual, expected in zip(got, want, strict=True):
                    self.assertLessEqual(abs(actual - expected), tolerance)

    def test_errors_and_threads(self) -> None:
        """Given rejected inputs in four threads, details remain local to each call."""
        def exercise(index: int) -> None:
            for _ in range(8):
                call, argument = ((lambda: hs.beam_tune([1.0]), "turns") if index % 2
                                  else (lambda: hs.smear([1.0], 0.0, 1.0), "step"))
                with self.assertRaises(hs.HepSpectralError) as caught:
                    call()
                self.assertIsInstance(caught.exception, ValueError)
                self.assertGreater(caught.exception.kind, 0)
                self.assertEqual(caught.exception.name, argument)
                self.assertTrue(caught.exception.reason)
                self.assertEqual(hs.smear([1.0], 1.0, 0.0), [1.0])
        with ThreadPoolExecutor(max_workers=4) as pool:
            list(pool.map(exercise, range(4)))

    def test_callback_exception(self) -> None:
        """Given a callback exception, preserve it across the C boundary."""
        def broken(_: float) -> complex:
            raise LookupError("callback failure")
        with self.assertRaisesRegex(LookupError, "callback failure"):
            hs.density_at(broken, 0.0, [1e-5, 100.0, 100])

    def test_uncertainties(self) -> None:
        """Given independent errors, value bits match and invalid deviations name std_dev."""
        x = [1.0, 2.0, 3.0, 2.0]
        turns = [math.cos(2 * math.pi * 0.25 * j) for j in range(32)]
        cases = [
            (hs.smear, (x, 1.0, 0.5)),
            (hs.smear_kernel, (x, [0.25, 0.5, 0.25])),
            (hs.wiener_deconvolve, (x, [1.0, 0.0, 0.0, 0.0], [0.1]*4, [1.0]*4)),
            (hs.jet_image_filter, (x, [2, 2], [1.0], [1, 1])),
            (hs.fox_wolfram, ([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],)),
            (hs.beam_tune, (turns,)),
            (hs.langaus_pdf, (1.0, [0.0, 1.0, 0.5])),
            (hs.langaus_cdf, (1.0, [0.0, 1.0, 0.5])),
            (hs.apply_filter, (x, [1.0]*4, [0.25]*4)),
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
                self.assertEqual([struct.pack("d", v) for v in flatten(value)],
                                 [struct.pack("d", v) for v in plain])
                self.assertTrue(all(v == 0.0 for v in flatten(uncertainty)))
                positive = function(*args, std_dev=0.001)
                self.assertTrue(all(v >= 0 and math.isfinite(v) for v in flatten(positive[1])))
                for invalid in (-1.0, math.nan, math.inf, []):
                    with self.assertRaises(hs.HepSpectralError) as caught:
                        function(*args, std_dev=invalid)
                    self.assertEqual(caught.exception.name, "std_dev")


if __name__ == "__main__":
    unittest.main()
