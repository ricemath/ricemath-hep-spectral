"""Write tests/fixtures/event_shapes.tsv and its MANIFEST lines (python3 -I this file).

Reference values of the event shapes. It does not call the crate and shares no code with it.
- thrust: brute force over all sign choices (mpmath); major and minor from the same search.
- sphericity, aplanarity, C, D: mpmath eigenvalues of the tensors.
- isotropy: a transport problem solved by the simplex method in exact rational arithmetic.
Columns: function, args, error, value, scale (as in values.tsv).
"""

import hashlib
import itertools
import random
import sys
from fractions import Fraction
from pathlib import Path
from typing import Any

import mpmath as mp

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_fixtures import text  # reuse the argument formatter

ROOT = Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
OUT = FIX / "event_shapes.tsv"
ROWS: list[str] = []
mp.mp.dps = 50  # 50 decimal digits
Num = Any  # an mpmath number
Vec = list[Any]  # a vector of mpmath numbers


def row(name: str, args: list[object], value: object, *, error: str = "") -> None:
    """Add one fixture row."""
    columns = [name, ";".join(text(a) for a in args), error, text(value), "" if error else "1.0"]
    ROWS.append("\t".join(columns))


def vectors(flat: list[float]) -> list[Vec]:
    """Group a flat list into 3-vectors."""
    return [[mp.mpf(v) for v in flat[i : i + 3]] for i in range(0, len(flat), 3)]


def dot(a: Vec, b: Vec) -> Num:
    """Return the scalar product."""
    return mp.fsum(x * y for x, y in zip(a, b, strict=True))


def norm(a: Vec) -> Num:
    """Return the size of a vector."""
    return mp.sqrt(dot(a, a))


def best_signs(vs: list[Vec]) -> Vec:
    """Return the signed sum with the largest size over all sign choices (brute force)."""
    best, best_size = vs[0], norm(vs[0])
    for signs in itertools.product((1, -1), repeat=len(vs) - 1):
        total = [mp.fsum(s * v[k] for s, v in zip((1, *signs), vs, strict=True)) for k in range(3)]
        if norm(total) > best_size:
            best, best_size = total, norm(total)
    return best


def thrust_values(flat: list[float]) -> list[float]:
    """Thrust, thrust major and thrust minor."""
    ps = vectors(flat)
    whole = mp.fsum(norm(p) for p in ps)
    s = best_signs(ps)
    axis = [x / norm(s) for x in s]
    flat_ps = [[x - dot(p, axis) * a for x, a in zip(p, axis, strict=True)] for p in ps]
    m = best_signs(flat_ps)
    if norm(m) < mp.mpf(10) ** -40:
        return [float(norm(s) / whole), 0.0, 0.0]
    major = [x / norm(m) for x in m]
    minor = [
        axis[1] * major[2] - axis[2] * major[1],
        axis[2] * major[0] - axis[0] * major[2],
        axis[0] * major[1] - axis[1] * major[0],
    ]
    return [
        float(norm(s) / whole),
        float(norm(m) / whole),
        float(mp.fsum(abs(dot(p, minor)) for p in ps) / whole),
    ]


def tensor_values(flat: list[float]) -> list[float]:
    """Sphericity, aplanarity, C and D, then the eigenvalues of both tensors (largest first)."""
    ps = vectors(flat)
    quad = mp.fsum(dot(p, p) for p in ps)
    whole = mp.fsum(norm(p) for p in ps)
    sph = mp.matrix(3, 3)
    lin = mp.matrix(3, 3)
    for p in ps:
        for a in range(3):
            for b in range(3):
                sph[a, b] += p[a] * p[b] / quad
                lin[a, b] += p[a] * p[b] / norm(p) / whole if norm(p) else 0
    lam = sorted(mp.eigsy(sph, eigvals_only=True), reverse=True)
    mu = sorted(mp.eigsy(lin, eigvals_only=True), reverse=True)
    c = 3 * (mu[0] * mu[1] + mu[0] * mu[2] + mu[1] * mu[2])
    d = 27 * mu[0] * mu[1] * mu[2]
    pieces = [3 * (lam[1] + lam[2]) / 2, 3 * lam[2] / 2, c, d, *lam, *mu]
    return [float(v) for v in pieces]


def exact(x: Num) -> Fraction:
    """Return the exact rational value of a binary number."""
    man, exp = int(x.man), int(x.exp)
    return Fraction(man * 2**exp) if exp >= 0 else Fraction(man, 2**-exp)


def simplex(c: list[Fraction], a: list[list[Fraction]], b: list[Fraction]) -> Fraction:
    """Minimise c.x for a.x = b, x >= 0, in exact arithmetic (two phases, Bland's rule)."""
    m, n = len(a), len(c)
    t = [a[i].copy() + [Fraction(int(i == j)) for j in range(m)] + [b[i]] for i in range(m)]
    basis = [n + i for i in range(m)]

    def pivot(r: int, col: int) -> None:
        t[r] = [v / t[r][col] for v in t[r]]
        for i in range(m):
            if i != r and t[i][col] != 0:
                f = t[i][col]
                t[i] = [x - f * y for x, y in zip(t[i], t[r], strict=True)]
        basis[r] = col

    def run(cost: list[Fraction], columns: int) -> None:
        while True:
            z = [cost[j] - sum(cost[basis[i]] * t[i][j] for i in range(m)) for j in range(columns)]
            enter = next((j for j in range(columns) if z[j] < 0), None)
            if enter is None:
                return
            choices = [(t[i][-1] / t[i][enter], basis[i], i) for i in range(m) if t[i][enter] > 0]
            pivot(min(choices)[2], enter)

    run([Fraction(0)] * n + [Fraction(1)] * m, n + m)
    for i in range(m):
        if basis[i] >= n:
            col = next((j for j in range(n) if t[i][j] != 0), None)
            if col is not None:
                pivot(i, col)
    cost = [*c, *([Fraction(0)] * m)]
    run(cost, n)
    return sum((cost[basis[i]] * t[i][-1] for i in range(m)), Fraction(0))


def isotropy_value(flat: list[float], ring: int) -> float:
    """Transport of the transverse momenta (arc distance) to a ring of equal weights."""
    ps = [p for p in vectors(flat) if p[0] or p[1]]
    pts = [mp.sqrt(p[0] ** 2 + p[1] ** 2) for p in ps]
    # The test events have whole transverse momenta, so the weights are exact fractions.
    whole = [Fraction(int(mp.nint(w))) for w in pts]
    assert all(
        abs(mp.mpf(w.numerator) - p) < mp.mpf(10) ** -40 for w, p in zip(whole, pts, strict=True)
    )
    weights = [w / sum(whole) for w in whole]
    angles = [mp.atan2(p[1], p[0]) % (2 * mp.pi) for p in ps]
    cost = []
    for phi in angles:
        for k in range(ring):
            gap = abs(phi - 2 * mp.pi * k / ring)
            cost.append(exact(min(gap, 2 * mp.pi - gap)))
    n = len(ps)
    a = [[Fraction(int(j // ring == i)) for j in range(n * ring)] for i in range(n)]
    a += [[Fraction(int(j % ring == k)) for j in range(n * ring)] for k in range(ring)]
    b = [*weights, *([Fraction(1, ring)] * ring)]
    return float(simplex(cost, a, b))


def events() -> list[list[float]]:
    """Test events: random momenta, plus the special ones."""
    chance = random.Random(21)
    found = [[chance.randint(-640, 640) / 16 for _ in range(3 * n)] for n in (3, 4, 5, 8, 12)]
    found += [[0.0, 0.0, 45.0, 0.0, 0.0, -45.0], [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]]
    return found


def main() -> None:
    """Make the rows and write the file and its MANIFEST lines."""
    for p in events():
        row("thrust", [p], thrust_values(p))
        row("tensors", [p], tensor_values(p))
    # Whole transverse momenta (3, 4, 5), (5, 12, 13), (8, 15, 17), (20, 21, 29), (7, 24, 25).
    pairs = [(3, 4), (-4, 3), (5, 12), (12, -5), (-8, -15), (15, 8), (20, 21), (-7, 24)]
    chance = random.Random(5)
    for n, ring in ((1, 3), (2, 4), (3, 5), (4, 6), (5, 3), (6, 8)):
        picked = chance.sample(pairs, n)
        flat = [float(v) for x, y in picked for v in (x, y, chance.randint(-9, 9))]
        row("event_isotropy", [flat, ring], isotropy_value(flat, ring))
    for name in ("thrust", "tensors"):
        row(name, [[0.0, 0.0, 0.0]], "", error="invalid_input:momenta")
    row("event_isotropy", [[1.0, 0.0, 0.0], 0], "", error="invalid_input:ring_points")
    head = "function\targs\terror\tvalue\tscale"
    OUT.write_text("\n".join(["# generator: tools/oracle/gen_event_shapes.py", head, *ROWS]) + "\n")
    names = ((OUT, len(ROWS)), (Path(__file__).resolve(), 0))
    mine = [
        f"{hashlib.sha256(p.read_bytes()).hexdigest()} {n} {p.relative_to(ROOT)}" for p, n in names
    ]
    manifest = FIX / "MANIFEST"
    keep = [line for line in manifest.read_text().splitlines() if "event_shapes" not in line]
    manifest.write_text("\n".join([*keep, *mine]) + "\n")


if __name__ == "__main__":
    main()
