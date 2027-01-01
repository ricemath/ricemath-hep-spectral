"""Private number checks and dispatch shared by generated bindings."""

from __future__ import annotations

import ctypes as c
import inspect
import math
import sys
from fractions import Fraction
from functools import wraps
from typing import TYPE_CHECKING, Any, cast

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator, Mapping, Sequence

from . import _native as native


class _Ratio(c.Structure):
    """A checked pair of signed 64-bit integers."""

    _fields_ = [("num", c.c_int64), ("den", c.c_int64)]


def _is_float32(value: object) -> bool:
    """Recognize numpy's scalar only when numpy is already loaded."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and type(value) is getattr(numpy, "float32", None)


def _leaves(value: object) -> Iterator[Any]:
    """Visit real leaves of nested input sequences without changing their shape."""
    if isinstance(value, (int, float, Fraction)) or _is_float32(value):
        yield value
    elif not callable(value) and value is not None:
        for item in cast("Sequence[object]", value):
            yield from _leaves(item)


def _checked(value: object, *, single: bool = False) -> object:
    """Reject bool and inexact integer conversion before an ABI conversion."""
    if isinstance(value, bool):
        raise native.HepSpectralError(1, "number", "bool is not a real argument")
    if isinstance(value, (int, Fraction, float)) or _is_float32(value):
        try:
            result = float(cast("Any", value))
        except OverflowError as error:
            raise native.HepSpectralOverflowError(3, "number", "does not fit f64") from error
        if isinstance(value, int) and (not math.isfinite(result) or int(result) != value):
            raise native.HepSpectralError(1, "number", "integer is not exact in f64")
        if single and math.isfinite(result) and not math.isfinite(c.c_float(result).value):
            raise native.HepSpectralOverflowError(3, "number", "does not fit f32")
        return result
    if callable(value) or value is None:
        return value
    return [_checked(item, single=single) for item in cast("Sequence[object]", value)]


def _ratio(value: int | Fraction) -> _Ratio:
    """Validate the C ratio range without narrowing an integer first."""
    fraction = Fraction(value)
    if not all(-(2**63) <= part < 2**63 for part in (fraction.numerator, fraction.denominator)):
        raise native.HepSpectralOverflowError(3, "number", "ratio does not fit i64")
    _checked(value)
    return _Ratio(fraction.numerator, fraction.denominator)


def _ratio_call(name: str, values: Mapping[str, Any], real: Sequence[str]) -> float | int:
    """Call a scalar ratio export with the unchanged f64 structure fields."""
    result = native.Z() if name == "smear_scratch_len" else native.D()
    fields: list[tuple[str, type]] = []
    arguments: list[Any] = []
    for key, value in values.items():
        if key in real:
            fields.append((key, _Ratio))
            arguments.append(_ratio(value))
        elif key == "parameters":
            if len(value) != 3:
                raise native.HepSpectralError(2, key, "needs location, width and sigma")
            fields.append((key, native.Langaus))
            arguments.append(native.Langaus(*cast("Sequence[float]", _checked(value))))
        elif key == "n":
            fields.append((key, native.Z))
            arguments.append(native.count(key, value))
    fields.append(("result", c.POINTER(type(result))))
    native.call(name + "_ratio", fields, [*arguments, c.pointer(result)])
    return result.value


def _wrap(
    plain: Callable[..., Any],
    single: Callable[..., Any] | None,
    reals: Sequence[str],
    ratio_reals: Sequence[str],
) -> Callable[..., Any]:
    """Keep one public signature and choose a form from its real inputs."""
    signature = inspect.signature(plain)

    @wraps(plain)
    def dispatch(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        leaves = [
            leaf
            for key in reals
            if key in bound.arguments
            for leaf in _leaves(bound.arguments[key])
        ]
        use_single = bool(leaves) and all(_is_float32(leaf) for leaf in leaves)
        for key in reals:
            if key in bound.arguments:
                _checked(bound.arguments[key], single=use_single)
        primary = [bound.arguments[key] for key in ratio_reals if key in bound.arguments]
        use_ratio = primary and all(isinstance(v, (int, Fraction)) for v in primary)
        if use_single and single is None:
            raise native.HepSpectralError(1, "number", "this binding has no f32 form")
        if use_ratio and bound.arguments.get("std_dev") is None:
            return _ratio_call(plain.__name__, bound.arguments, ratio_reals)
        for key in reals:
            if key in bound.arguments:
                bound.arguments[key] = _checked(bound.arguments[key], single=use_single)
        target = single if use_single and single is not None else plain
        return target(*bound.args, **bound.kwargs)

    return dispatch
