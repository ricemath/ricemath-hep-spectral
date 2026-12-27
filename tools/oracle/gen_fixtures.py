"""Write tests/fixtures/values.tsv and its MANIFEST: python3 -I tools/oracle/gen_fixtures.py.

The generator uses mpmath for the characteristic functions and the event shapes, sums of the
definitions for pileup and images, and numpy or mpmath linear algebra for the filters.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon and list
items by a comma. No route calls the crate.
"""

import hashlib
import math
import platform
import random
from collections.abc import Sequence
from fractions import Fraction
from pathlib import Path

import mpmath as mp
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "values.tsv"
ROWS: list[str] = []


def text(value: object) -> str:
    """Give the text of an argument: a list becomes items with commas."""
    if isinstance(value, (list, tuple)):
        return ",".join(text(v) for v in value)
    if isinstance(value, float):
        return repr(value)
    return str(value)


def row(
    name: str, args: Sequence[object], value: object, *, error: str = "", scale: str = ""
) -> None:
    """Add one fixture row."""
    joined = ";".join(text(a) for a in args)
    ROWS.append("\t".join([name, joined, error, text(value), scale]))


mp.mp.dps = 30


def moments() -> None:
    """Rows of fox_wolfram: momenta; H_0 to H_6."""
    chance = random.Random(3)
    events = [[chance.randint(-640, 640) / 16 for _ in range(3 * n)] for n in (1, 2, 5, 12)]
    events += [[0.0, 0.0, 45.0, 0.0, 0.0, -45.0], [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]]
    for p in events:
        vectors = [[mp.mpf(v) for v in p[i : i + 3]] for i in range(0, len(p), 3)]
        sizes = [mp.sqrt(mp.fsum(v * v for v in q)) for q in vectors]
        values = []
        for degree in range(7):
            total = mp.mpf(0)
            for a, x in zip(vectors, sizes, strict=True):
                for b, y in zip(vectors, sizes, strict=True):
                    if x and y:
                        cosine = mp.fsum(s * t for s, t in zip(a, b, strict=True)) / (x * y)
                        total += x * y * mp.legendre(degree, max(-1, min(1, cosine)))
            values.append(float(total / mp.fsum(sizes) ** 2))
        row("fox_wolfram", [p], values, scale="1.0")


def smearing() -> None:
    """Rows of smear: step, resolution, density on the grid; the density after the resolution.

    A Gaussian of width 1 becomes a Gaussian of width sqrt(1 + s^2). The grid holds it whole.
    """
    for step, count in ((0.25, 129), (0.125, 256)):
        for s in (0.5, 1.0, 1.5):
            x = [(i - (count - 1) / 2) * step for i in range(count)]
            before = [math.exp(-v * v / 2) / math.sqrt(2 * math.pi) for v in x]
            wide = math.hypot(1, s)
            after = [math.exp(-((v / wide) ** 2) / 2) / (wide * math.sqrt(2 * math.pi)) for v in x]
            row("smear", [step, s, before], after, scale="1.0")


def landau_parts(x: float, s: float) -> tuple[mp.mpf, mp.mpf]:
    """Give density and distribution of Landau plus Gauss from the characteristic function."""
    x, s = mp.mpf(x), mp.mpf(s)

    def wave(t: mp.mpf) -> mp.mpc:
        return mp.exp(-mp.pi * t / 2 - (s * t) ** 2 / 2 - 1j * t * (mp.log(t) + x))

    marks = [0, *(mp.mpf(k) / 2 for k in range(1, 50)), 40]
    density = mp.quad(lambda t: mp.re(wave(t)), marks) / mp.pi
    below = mp.mpf(1) / 2 - mp.quad(lambda t: mp.im(wave(t)) / t, marks) / mp.pi
    return density, below


def energy_loss() -> None:
    """Rows of langaus: standard x, Gaussian width in Landau widths; density, distribution.

    The Landau variable has the characteristic function exp(-i t ln t - pi t / 2) for t > 0.
    """
    for x in (-3.0, -1.5, -0.25, 0.0, 1.0, 4.0, 12.0):
        for s in (0.0, 0.5, 2.0):
            density, below = landau_parts(x, s)
            row("langaus", [x, s], [float(density), float(below)], scale="1.0")


def pileup() -> None:
    """Rows of compound_poisson: mean number, probabilities of one deposit; those of the sum."""
    for mean in (0.25, 2.0, 7.5):
        for one in ([0.0, 0.5, 0.25, 0.25], [0.125, 0.25, 0.5, 0.0, 0.125]):
            count = 40
            total, power = [mp.mpf(0)] * count, [mp.mpf(1)] + [mp.mpf(0)] * (count - 1)
            for n in range(90):
                chance = mp.exp(-mean) * mp.mpf(mean) ** n / mp.factorial(n)
                total = [a + chance * b for a, b in zip(total, power, strict=True)]
                power = [
                    mp.fsum(one[j] * power[k - j] for j in range(len(one)) if j <= k)
                    for k in range(count)
                ]
            row("compound_poisson", [mean, one], [float(v) for v in total], scale="1.0")


def inversion() -> None:
    """Rows of characteristic_inversion: law, x; density, distribution. The test has the laws.

    normal: exp(-t^2/2); cauchy: exp(-|t|); gamma3: (1 - i t)^-3; laplace: 1 / (1 + t^2).
    """
    for x in (-2.0, 0.0, 0.5, 3.0):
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
            row("characteristic_inversion", [name, x], [float(v) for v in pair], scale="1.0")


def waveforms() -> None:
    """Rows of wiener_deconvolve (data, response, noise and signal power) and optimal_filter."""
    chance = random.Random(8)
    for n in (8, 15):
        y = [chance.randint(-64, 64) / 32 for _ in range(n)]
        h = [math.exp(-i / 2) for i in range(n)]
        noise = [0.25 + 0.125 * (min(i, n - i) % 3) for i in range(n)]
        power = [4.0 / (1 + min(i, n - i)) for i in range(n)]
        gain = np.fft.fft(h)
        best = np.conj(gain) / (np.abs(gain) ** 2 + np.array(noise) / np.array(power))
        x = np.fft.ifft(np.fft.fft(y) * best).real
        value = [float(v) for v in x]
        row("wiener_deconvolve", [y, h, noise, power], value, scale=repr(float(np.abs(x).max())))
    for n in (3, 5, 7):
        pulse = [Fraction((i + 1) * (n - i), n * n) for i in range(n)]
        slope = [Fraction(chance.randint(-8, 8), 16) for _ in range(n)]
        covariance = [[Fraction(1, 1 + 2 * abs(i - j) ** 2) for j in range(n)] for i in range(n)]
        numbers = [[mp.mpf(float(v)) for v in r] for r in covariance]
        border = mp.matrix(n + 2, n + 2)
        for i in range(n):
            for j in range(n):
                border[i, j] = numbers[i][j]
            for k, shape in enumerate((pulse, slope)):
                border[i, n + k] = border[n + k, i] = mp.mpf(float(shape[i]))
        found = []
        for right in ((1, 0), (0, -1)):
            solved = mp.lu_solve(border, mp.matrix([0] * n + list(right)))
            found += [float(solved[i]) for i in range(n)]
        args = [[float(v) for v in s] for s in (pulse, slope, [v for r in covariance for v in r])]
        row("optimal_filter", args, found, scale=repr(max(abs(v) for v in found)))


def jets() -> None:
    """Rows of jet_image_filter: n_eta, n_phi, image, k_eta, k_phi, kernel; the filtered image.

    The kernel has odd sizes and its centre in the middle. Phi is periodic; eta has zeros outside.
    """
    chance = random.Random(12)
    for rows, columns, a, b in ((5, 6, 3, 3), (7, 8, 5, 3)):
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
        row("jet_image_filter", [rows, columns, image, a, b, kernel], out, scale=repr(max(out)))


def recipes() -> None:
    """Rows of transverse_momentum (shape, q; integral of b f(b) J_0(q b)) and beam_tune.

    gauss: f = exp(-b^2 / 2); power: f = (1 + b^2)^(-3/2). beam_tune: turns, phase in turns; the
    tune of cos(2 pi (tune n + phase)), which the test makes.
    """
    for q in (0.125, 0.5, 1.0, 3.0):
        row("transverse_momentum", ["gauss", q], math.exp(-q * q / 2), scale="1.0")
        row("transverse_momentum", ["power", q], math.exp(-q), scale="1.0")
    for turns in (256, 1024):
        for tune in (0.12, 0.2718281828, 0.31, 0.4321):
            row("beam_tune", [turns, 0.1], tune, scale="1.0")


def failures() -> None:
    """Rows with an error kind and no value: each function here can fail on its inputs.

    The kind is invalid_input:<name>, length:<name> or overflow, as the replay tests name it.
    """
    row("fox_wolfram", [[0.0, 0.0, 0.0]], "", error="invalid_input:momenta")
    row("characteristic_inversion", ["normal", "NaN"], "", error="invalid_input:x")
    row("optimal_filter", [[1.0, 1.0], [1.0, 1.0], [1.0, 0.0, 0.0, 1.0]], "",
        error="invalid_input:slope")
    row("jet_image_filter", [1, 1, [1.0], 2, 1, [1.0, 1.0]], "",
        error="invalid_input:kernel_shape")
    row("transverse_momentum", ["gauss", -1.0], "", error="invalid_input:q")
    row("beam_tune", [1, 0.1], "", error="invalid_input:turns")
    row("langaus", [0.0, -1.0], "", error="invalid_input:sigma")
    row("compound_poisson", [-1.0, [0.5, 0.5]], "", error="invalid_input:mean")
    row("smear", [0.25, -1.0, [0.0, 1.0, 0.0]], "", error="invalid_input:resolution")
    args = [[1.0, 2.0, 3.0], [1.0, 0.5, 0.0], [0.25, 0.25, 0.25], [1.0, -1.0, 1.0]]
    row("wiener_deconvolve", args, "", error="invalid_input:signal_power")


GROUPS = (moments, smearing, energy_loss, pileup, inversion, waveforms, jets, recipes, failures)


def main() -> None:
    """Make every group of rows and write the two files."""
    for group in GROUPS:
        group()
    made_with = (
        f"Python {platform.python_version()}, mpmath {mp.__version__}, numpy {np.__version__}"
    )
    head = [
        f"# generator: tools/oracle/gen_fixtures.py ({made_with})",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(head + ROWS) + "\n", encoding="utf-8")
    lines = ["# sha256, data rows, file"]
    for path, count in ((OUT, len(ROWS)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {path.relative_to(ROOT)}")
    (OUT.parent / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
