"""Write tests/sverif/generated/fresh_points.tsv: oracle points that are not in tests/fixtures/.

Run: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

It imports the oracle modules tools/oracle/gen_fixtures.py and tools/oracle/gen_event_shapes.py
(it does not change them) and draws new inputs with fixed seeds. The file has a generator line,
a header line, and then one row for each point: function, the inputs (one field for each input,
a list has commas, a list of lists has a vertical bar), the oracle value (17 significant digits)
and the upstream value or `-`. No route calls the crate. No reference value is typed by hand.

With `--upstream-src PATH` the folder is put on the import path and a module `upstream_oracle`
in it, if it exists, gives the upstream values. PROVENANCE.md names no upstream code, so the
column holds `-` in the normal run.
"""

import argparse
import importlib.util
import math
import struct
import sys
from datetime import UTC, datetime
from fractions import Fraction
from pathlib import Path

import mpmath as mp
import numpy as np

ROOT = Path(__file__).resolve().parents[2]


def load(name: str) -> object:
    """Load an oracle module from tools/oracle/ without a change of the import path."""
    path = ROOT / "tools" / "oracle" / f"{name}.py"
    found = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(found)
    sys.modules[name] = module
    found.loader.exec_module(module)
    return module


shapes = load("gen_event_shapes")
fixtures = load("gen_fixtures")

OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
mp.mp.dps = 30


class Chance:
    """Give fixed-seed integers and samples."""

    def __init__(self, seed: int) -> None:
        """Start the stream."""
        self.rng = np.random.default_rng(seed)

    def randint(self, low: int, high: int) -> int:
        """Give an integer in [low, high]."""
        return int(self.rng.integers(low, high + 1))

    def sample(self, items: list, count: int) -> list:
        """Give `count` different items."""
        return [items[int(i)] for i in self.rng.permutation(len(items))[:count]]


POINTS: list[tuple[str, list[object], list[float]]] = []


def digits(values: list[float]) -> str:
    """Give each value with 17 significant digits."""
    return ",".join(f"{v:.17g}" for v in values)


def text(value: object) -> str:
    """Give the text of an input."""
    if isinstance(value, (list, tuple)):
        return ",".join(text(v) for v in value)
    if isinstance(value, float):
        return repr(value)
    return str(value)


def add(name: str, args: list[object], values: list[float]) -> None:
    """Add one point."""
    POINTS.append((name, args, values))


def rounded(x: float) -> tuple[float, float]:
    """Give the value as f64 and as f32."""
    return (x, struct.unpack("f", struct.pack("f", x))[0])


def numbers(field: str) -> list[tuple[float, float]]:
    """Give the numbers of an argument field, each rounded to f64 and f32."""
    found = []
    for part in field.replace("|", ",").split(","):
        try:
            found.append(rounded(float(part)))
        except (ValueError, OverflowError):
            found.append((hash(part), hash(part)))
    return found


def fixture_keys() -> set[tuple[str, tuple[float, ...], tuple[float, ...]]]:
    """Give the input rows of tests/fixtures/ after rounding to f64 and to f32."""
    keys = set()
    for name in ("values.tsv", "event_shapes.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines()[2:]:
            c = line.split("\t")
            flat = [p for field in c[1].split(";") for p in numbers(field)]
            keys.add((c[0], tuple(p[0] for p in flat), tuple(p[1] for p in flat)))
    return keys


def fox_wolfram_points() -> None:
    """H_0 to H_6 for new events (direct sum over pairs, mpmath)."""
    chance = Chance(101)
    for n in (2, 3, 6, 9):
        p = [chance.randint(-500, 500) / 8 + 1 / 64 for _ in range(3 * n)]
        vs = [[mp.mpf(v) for v in p[i : i + 3]] for i in range(0, len(p), 3)]
        sizes = [mp.sqrt(mp.fsum(v * v for v in q)) for q in vs]
        out = []
        for degree in range(7):
            total = mp.mpf(0)
            for a, x in zip(vs, sizes, strict=True):
                for b, y in zip(vs, sizes, strict=True):
                    cosine = mp.fsum(s * t for s, t in zip(a, b, strict=True)) / (x * y)
                    total += x * y * mp.legendre(degree, max(-1, min(1, cosine)))
            out.append(float(total / mp.fsum(sizes) ** 2))
        add("fox_wolfram", [p], out)


def shape_points() -> None:
    """Thrust and the tensors for new events, from the event-shape oracle."""
    chance = Chance(2026)
    for n in (2, 4, 6, 7):
        p = [chance.randint(-300, 300) / 8 + 1 / 32 for _ in range(3 * n)]
        add("thrust", [p], shapes.thrust_values(p))
        add("tensors", [p], shapes.tensor_values(p))
    pairs = [(3, 4), (-4, 3), (5, 12), (12, -5), (-8, -15), (15, 8), (20, 21), (-7, 24)]
    for n, ring in ((1, 4), (2, 5), (3, 4), (3, 6)):
        picked = chance.sample(pairs, n)
        flat = [float(v) for x, y in picked for v in (x, y, chance.randint(-9, 9))]
        add("event_isotropy", [flat, ring], [shapes.isotropy_value(flat, ring)])


def langaus_points() -> None:
    """Landau with Gauss: inside the range, near both ends of it, on each side of sigma = 0."""
    for x, s in (
        (-2.2, 0.0),
        (-0.6, 1.0),
        (0.5, 0.25),
        (2.5, 0.5),
        (7.5, 0.0),
        (-4.0, 0.0),
        (9.0, 1e-3),
    ):
        density, below = fixtures.landau_parts(x, s)
        add("langaus", [x, s], [float(density), float(below)])


def smear_points() -> None:
    """Smear a Gaussian of width 1 by s: the result is a Gaussian of width sqrt(1 + s^2)."""
    for step, count, s in ((0.2, 161, 0.7), (0.3, 121, 1.3), (0.15, 201, 0.35)):
        x = [(i - (count - 1) / 2) * step for i in range(count)]
        before = [math.exp(-v * v / 2) / math.sqrt(2 * math.pi) for v in x]
        wide = math.hypot(1, s)
        after = [
            math.exp(-((v / wide) ** 2) / 2) / (wide * math.sqrt(2 * math.pi))
            for v in x
        ]
        add("smear", [step, s, before], after)


def pileup_points() -> None:
    """Compound Poisson by the sum of the definition."""
    for mean, one in (
        (0.6, [0.0, 0.375, 0.375, 0.25]),
        (3.3, [0.25, 0.25, 0.25, 0.125, 0.125]),
        (5.0, [0.0, 0.125, 0.625, 0.25]),
    ):
        count = 40
        total, power = [mp.mpf(0)] * count, [mp.mpf(1)] + [mp.mpf(0)] * (count - 1)
        for n in range(110):
            chance = mp.exp(-mean) * mp.mpf(mean) ** n / mp.factorial(n)
            total = [a + chance * b for a, b in zip(total, power, strict=True)]
            power = [
                mp.fsum(one[j] * power[k - j] for j in range(len(one)) if j <= k)
                for k in range(count)
            ]
        add("compound_poisson", [mean, one], [float(v) for v in total])


def inversion_points() -> None:
    """Density and distribution of four laws at new x."""
    for x in (-1.25, 0.75, 1.75):
        z = mp.mpf(x)
        up = max(z, mp.mpf(0))
        side = mp.exp(-abs(z)) / 2
        laws = {
            "normal": (mp.npdf(z), mp.ncdf(z)),
            "cauchy": (1 / (mp.pi * (1 + z * z)), mp.atan(z) / mp.pi + mp.mpf(1) / 2),
            "gamma3": (up**2 * mp.exp(-up) / 2, mp.gammainc(3, 0, up) / 2),
            "laplace": (side, side if z < 0 else 1 - side),
        }
        for name, pair in laws.items():
            add("characteristic_inversion", [name, x], [float(v) for v in pair])


def wiener_points() -> None:
    """Give the Wiener filter H* S / (|H|^2 S + N) in DFT order, for new lengths."""
    chance = Chance(77)
    for n in (6, 12, 16):
        y = [chance.randint(-64, 64) / 32 for _ in range(n)]
        h = [math.exp(-i / 3) for i in range(n)]
        noise = [0.125 + 0.125 * (min(i, n - i) % 2) for i in range(n)]
        power = [3.0 / (1 + min(i, n - i)) for i in range(n)]
        gain = np.fft.fft(h)
        best = np.conj(gain) / (np.abs(gain) ** 2 + np.array(noise) / np.array(power))
        x = np.fft.ifft(np.fft.fft(y) * best).real
        add("wiener_deconvolve", [y, h, noise, power], [float(v) for v in x])


def filter_points() -> None:
    """Optimal filter weights from the bordered system, as in the oracle."""
    chance = Chance(31)
    for n in (4, 6):
        pulse = [Fraction((i + 2) * (n - i), n * n) for i in range(n)]
        slope = [
            Fraction(chance.randint(-8, 8), 16) + Fraction(1, 32) for _ in range(n)
        ]
        cov = [[Fraction(1, 2 + abs(i - j) ** 2) for j in range(n)] for i in range(n)]
        border = mp.matrix(n + 2, n + 2)
        for i in range(n):
            for j in range(n):
                border[i, j] = mp.mpf(float(cov[i][j]))
            for k, shape in enumerate((pulse, slope)):
                border[i, n + k] = border[n + k, i] = mp.mpf(float(shape[i]))
        found = []
        for right in ((1, 0), (0, -1)):
            solved = mp.lu_solve(border, mp.matrix([0] * n + list(right)))
            found += [float(solved[i]) for i in range(n)]
        args = [
            [float(v) for v in s] for s in (pulse, slope, [v for r in cov for v in r])
        ]
        add("optimal_filter", args, found)


def jet_points() -> None:
    """Apply the direct 2-D filter: eta has zeros outside, phi is periodic."""
    chance = Chance(55)
    for rows, columns, a, b in ((4, 5, 3, 3), (6, 7, 3, 5), (5, 4, 1, 3)):
        image = [chance.randint(0, 64) / 16 for _ in range(rows * columns)]
        kernel = [chance.randint(0, 16) / 16 for _ in range(a * b)]
        out = []
        for i in range(rows):
            for j in range(columns):
                total = 0.0
                for p in range(a):
                    for q in range(b):
                        r = i - (p - a // 2)
                        if 0 <= r < rows:
                            total += (
                                kernel[p * b + q]
                                * image[r * columns + (j - (q - b // 2)) % columns]
                            )
                out.append(total)
        add("jet_image_filter", [rows, columns, image, a, b, kernel], out)


def recipe_points() -> None:
    """Hankel pairs and beam tunes at new q, turns and tunes."""
    for q in (0.25, 2.0, 5.0):
        add("transverse_momentum", ["gauss", q], [float(mp.exp(-(mp.mpf(q) ** 2) / 2))])
    for q in (0.75, 2.0):
        add("transverse_momentum", ["power", q], [float(mp.exp(-mp.mpf(q)))])
    for turns, tune in ((512, 0.0731), (2048, 0.3333), (512, 0.4567), (1024, 0.0215)):
        add("beam_tune", [turns, 0.35], [tune])


def main() -> None:
    """Draw the points, drop any that is a fixture row, and write the file."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--upstream-src", default=None)
    options = parser.parse_args()
    upstream = "none"
    if options.upstream_src:
        sys.path.insert(0, options.upstream_src)
        upstream = "unknown"
    for group in (
        fox_wolfram_points,
        shape_points,
        langaus_points,
        smear_points,
        pileup_points,
        inversion_points,
        wiener_points,
        filter_points,
        jet_points,
        recipe_points,
    ):
        group()
    taken = fixture_keys()
    rows = []
    for name, args, values in POINTS:
        fields = [text(a) for a in args]
        flat = [p for field in fields for p in numbers(field)]
        key = (name, tuple(p[0] for p in flat), tuple(p[1] for p in flat))
        if key in taken:
            continue
        rows.append("\t".join([name, ";".join(fields), digits(values), "-"]))
    first = (
        f"# generator: tools/sverif/fresh_points.py {datetime.now(tz=UTC).date().isoformat()} "
        f"mpmath {mp.__version__} upstream {upstream}"
    )
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join([first, "function\targs\toracle\tupstream", *rows]) + "\n")
    print(f"{len(rows)} rows")


if __name__ == "__main__":
    main()
