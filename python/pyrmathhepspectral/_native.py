"""Private ctypes records and calls for the C ABI."""

from __future__ import annotations

import ctypes as c
from pathlib import Path


class HepSpectralError(ValueError):
    """A rejected input, with the C error kind, argument name and reason."""

    def __init__(self, kind: int, name: str, reason: str) -> None:
        """Store the error fields."""
        self.kind = kind
        self.name = name
        self.reason = reason
        super().__init__(f"{name}: {reason}")


class HepSpectralOverflowError(HepSpectralError, OverflowError):
    """A native result or intermediate value does not fit."""


D = c.c_double
Z = c.c_size_t
P = c.POINTER(D)


class Detail(c.Structure):
    """The per-call error record."""

    _fields_ = [
        ("kind", c.c_int32),
        ("name", c.c_uint8 * 64),
        ("reason", c.c_uint8 * 192),
        ("name_len", Z),
        ("reason_len", Z),
    ]


class Input(c.Structure):
    """A borrowed input vector."""

    _fields_ = [("data", P), ("len", Z)]


class Triples(c.Structure):
    """A borrowed list of [x, y, z] items."""

    _fields_ = [("data", c.POINTER(D * 3)), ("len", Z)]


class Output(c.Structure):
    """Separate data and staging vectors."""

    _fields_ = [("data", P), ("staging", P), ("len", Z)]


class Langaus(c.Structure):
    """Native Landau-Gauss parameters."""

    _fields_ = [("location", D), ("width", D), ("sigma", D)]


class Limits(c.Structure):
    """Native integration limits."""

    _fields_ = [("tolerance", D), ("t_max", D), ("max_panels", Z)]


class Pair(c.Structure):
    """Two native scalars."""

    _fields_ = [("first", D), ("second", D)]


class Quad(c.Structure):
    """Two values and two uncertainties."""

    _fields_ = [("value", Pair), ("std_dev", Pair)]


Phi = c.CFUNCTYPE(None, D, c.c_void_p, P)
Integrand = c.CFUNCTYPE(D, D, c.c_void_p)
_SIZE_LIMIT = (1 << (8 * c.sizeof(Z))) - 1
_BUFFER_LIMIT = 1 << 26


def count(name: str, value: int) -> int:
    """Validate before converting an integer to size_t."""
    if isinstance(value, bool) or not isinstance(value, int) or value < 0:
        raise HepSpectralError(1, name, "must be a nonnegative integer")
    if value > _SIZE_LIMIT:
        raise HepSpectralOverflowError(3, name, "does not fit size_t")
    return value


def allocate(n: int) -> c.Array[c.c_double]:
    """Bound wrapper allocations before allocating native buffers."""
    count("n", n)
    if n > _BUFFER_LIMIT:
        raise HepSpectralOverflowError(3, "n", "exceeds the buffer limit")
    return (D * n)()


def inp(values: list[float]) -> Input:
    """Copy values to a C input; the structure retains the array."""
    return Input((D * len(values))(*values), len(values))


def output(n: int) -> Output:
    """Allocate independent data and staging arrays."""
    return Output(allocate(n), allocate(n), n)


def values(out: Output) -> list[float]:
    """Copy a C output to Python values."""
    return list(out.data[: out.len])


_LIBRARIES: list[c.CDLL] = []


def library() -> c.CDLL:
    """Load the one native library from the _lib folder beside this module."""
    if not _LIBRARIES:
        folder = Path(__file__).parent / "_lib"
        candidates = (
            [p for p in folder.iterdir() if p.suffix in (".so", ".dylib", ".dll")]
            if folder.is_dir()
            else []
        )
        if len(candidates) != 1:
            message = (
                "build the wheel from python/ before importing the native functions"
            )
            raise ImportError(message)
        _LIBRARIES.append(c.CDLL(str(candidates[0])))
    return _LIBRARIES[0]


def call(name: str, fields: list[tuple[str, type]], args: list[object]) -> None:
    """Call a by-value argument record and translate its per-call error."""
    record = type("Request", (c.Structure,), {"_fields_": fields})
    function = library()["rm_hepspectral_" + name]
    function.argtypes = [record, c.POINTER(Detail)]
    function.restype = c.c_int32
    detail = Detail()
    code = function(record(*args), c.byref(detail))
    if code:
        cls = HepSpectralOverflowError if code == 3 else HepSpectralError
        raise cls(
            detail.kind,
            bytes(detail.name[: detail.name_len]).decode(),
            bytes(detail.reason[: detail.reason_len]).decode(),
        )
