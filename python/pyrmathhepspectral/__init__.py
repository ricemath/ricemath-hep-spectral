"""Typed, allocation-owning bindings for particle physics spectral recipes.

Sample errors are independent. Linear uncertainty propagation is exact.
Nonlinear uncertainties use first derivatives. All calculations use the C library.
"""

import ctypes as c
import math
import struct
from collections.abc import Callable, Sequence
from types import TracebackType

from . import _native as native
from ._forms import _install
from ._native import HepSpectralError
from ._native import HepSpectralOverflowError as HepSpectralOverflowError

__version__ = "0.1.0"
Vector = Sequence[float]
Triples = Sequence[Sequence[float]]
Deviation = float | Vector
TripleDeviation = float | Triples
VectorResult = list[float] | list[list[float]]
ScalarResult = float | list[float]
Field = tuple[str, type, object]
_SUFFIX = ""


class _CallbackState:
    """Hold an exception until the native call returns."""

    def __init__(self) -> None:
        self.error: BaseException | None = None

    def __enter__(self) -> None:
        return

    def __exit__(
        self,
        _kind: type[BaseException] | None,
        error: BaseException | None,
        _traceback: TracebackType | None,
    ) -> bool:
        if error is not None:
            self.error = error
        return True


def _run(name: str, fields: list[Field]) -> None:
    native.call(
        name + _SUFFIX,
        [(key, kind) for key, kind, _ in fields],
        [value for _, _, value in fields],
    )


def _input(name: str, values: Vector | float) -> Field:
    data = [float(values)] if isinstance(values, (int, float)) else list(values)
    return name, native.Input, native.inp(data)


def _sd(std_dev: Deviation) -> Field:
    data = [float(std_dev)] if isinstance(std_dev, (int, float)) else list(std_dev)
    if not data or any(not math.isfinite(v) or v < 0 for v in data):
        raise HepSpectralError(
            1, "std_dev", "must be finite and not negative, and not empty"
        )
    return _input("std_dev", data)


def _shape(name: str, shape: Sequence[int]) -> Field:
    if len(shape) != 2:
        raise HepSpectralError(2, name, "must have two dimensions")
    return name, native.Z * 2, (native.Z * 2)(*(native.count(name, v) for v in shape))


def _triples(name: str, values: Triples | float) -> Field:
    data = [[float(values)] * 3] if isinstance(values, (int, float)) else values
    if any(len(row) != 3 for row in data):
        raise HepSpectralError(2, name, "each vector must have three components")
    flat = [v for row in data for v in row]
    if name == "std_dev" and (
        not flat or any(not math.isfinite(v) or v < 0 for v in flat)
    ):
        raise HepSpectralError(
            1, name, "must be finite and not negative, and not empty"
        )
    # A pointer to triples has the same representation and alignment as a double pointer.
    buffer = native.inp(flat)
    buffer.len = len(data)
    return name, native.Input, buffer


def _vector(
    name: str,
    fields: list[Field],
    size: int,
    scratch: int | None = None,
    *,
    uncertainty: bool = False,
) -> VectorResult:
    out = native.output(size)
    fields.append(("out", native.Output, out))
    deviation = native.output(size) if uncertainty else None
    if deviation is not None:
        fields.append(("out_std_dev", native.Output, deviation))
    if scratch is not None:
        fields.append(("scratch", native.Output, native.output(scratch)))
    _run(name, fields)
    result = native.values(out)
    return result if deviation is None else [result, native.values(deviation)]


def _scalar(name: str, fields: list[Field], *, pair: bool = False) -> ScalarResult:
    result = native.Pair() if pair else native.D()
    fields.append(("result", c.POINTER(type(result)), c.pointer(result)))
    _run(name, fields)
    return (
        [result.first, result.second]
        if isinstance(result, native.Pair)
        else result.value
    )


def _length(name: str, fields: list[Field]) -> int:
    result = native.Z()
    _run(name, [*fields, ("result", c.POINTER(native.Z), c.pointer(result))])
    return result.value


def smear_scratch_len(n: int, step: float, resolution: float) -> int:
    """Return the workspace size for a density grid; step and resolution share units.

    Raises HepSpectralError for invalid grids and HepSpectralOverflow for large grids.
    >>> smear_scratch_len(1, 1.0, 0.0) >= 0
    True
    """
    return _length(
        "smear_scratch_len",
        [
            ("n", c.c_size_t, native.count("n", n)),
            ("step", native.D, step),
            ("resolution", native.D, resolution),
        ],
    )


def smear_kernel_scratch_len(n: int, kernel_len: int) -> int:
    """Return the workspace length in elements for a dimensionless kernel.

    Raises HepSpectralError for empty inputs or an invalid kernel length.
    >>> smear_kernel_scratch_len(1, 1) >= 0
    True
    """
    return _length(
        "smear_kernel_scratch_len",
        [
            ("n", c.c_size_t, native.count("n", n)),
            ("kernel_len", c.c_size_t, native.count("kernel_len", kernel_len)),
        ],
    )


def compound_poisson_scratch_len(n: int, single_len: int) -> int:
    """Return the workspace length for dimensionless deposit probabilities.

    Raises HepSpectralError for empty inputs and HepSpectralOverflow for large grids.
    >>> compound_poisson_scratch_len(40, 4)
    512
    """
    return _length(
        "compound_poisson_scratch_len",
        [
            ("n", c.c_size_t, native.count("n", n)),
            ("single_len", c.c_size_t, native.count("single_len", single_len)),
        ],
    )


def smear(
    density: Vector, step: float, resolution: float, std_dev: Deviation | None = None
) -> VectorResult:
    """Convolve a density with Gaussian resolution in the grid coordinate unit.

    std_dev has density units. Errors are independent; propagation is exact.
    Raises HepSpectralError for invalid inputs or HepSpectralOverflow on overflow.
    >>> smear([1.0], 1.0, 0.0)
    [1.0]
    """
    fields = [_input("density", density)]
    if std_dev is not None:
        fields.append(_sd(std_dev))
    fields.extend([("step", native.D, step), ("resolution", native.D, resolution)])
    return _vector(
        "smear_u" if std_dev is not None else "smear",
        fields,
        len(density),
        smear_scratch_len(len(density), step, resolution),
        uncertainty=std_dev is not None,
    )


def smear_u(
    density: Vector, std_dev: Deviation, step: float, resolution: float
) -> VectorResult:
    """Return density values and exact standard uncertainties in density units.

    Raises HepSpectralError for invalid samples or std_dev.
    >>> smear_u([1.0], 0.0, 1.0, 0.0)
    [[1.0], [0.0]]
    """
    return smear(density, step, resolution, std_dev)


def smear_kernel(
    density: Vector, kernel: Vector, std_dev: Deviation | None = None
) -> VectorResult:
    """Convolve density samples with a fixed, odd, dimensionless kernel.

    Errors are independent; standard uncertainties have density units and are exact.
    Raises HepSpectralError for invalid inputs or HepSpectralOverflow on overflow.
    >>> smear_kernel([1.0], [1.0])
    [1.0]
    """
    fields = [_input("density", density)]
    if std_dev is not None:
        fields.append(_sd(std_dev))
    fields.append(_input("kernel", kernel))
    return _vector(
        "smear_kernel_u" if std_dev is not None else "smear_kernel",
        fields,
        len(density),
        smear_kernel_scratch_len(len(density), len(kernel)),
        uncertainty=std_dev is not None,
    )


def smear_kernel_u(density: Vector, std_dev: Deviation, kernel: Vector) -> VectorResult:
    """Return convolved density and exact uncertainties in density units.

    Raises HepSpectralError for invalid inputs or std_dev.
    >>> smear_kernel_u([1.0], 0.0, [1.0])
    [[1.0], [0.0]]
    """
    return smear_kernel(density, kernel, std_dev)


def _langaus(
    name: str, x: float, parameters: Vector, std_dev: Deviation | None
) -> ScalarResult:
    if len(parameters) != 3:
        raise HepSpectralError(2, "parameters", "needs location, width and sigma")
    fields: list[Field] = [
        ("x", native.D, x),
        ("parameters", native.Langaus, native.Langaus(*parameters)),
    ]
    if std_dev is not None:
        data = [std_dev] * 3 if isinstance(std_dev, (float, int)) else list(std_dev)
        _sd(data)
        if len(data) != 3:
            raise HepSpectralError(2, "std_dev", "needs three parameter uncertainties")
        fields.append(("std_dev", native.Langaus, native.Langaus(*data)))
    return _scalar(
        name + ("_u" if std_dev is not None else ""), fields, pair=std_dev is not None
    )


def langaus_pdf(
    x: float, parameters: Vector, std_dev: Deviation | None = None
) -> ScalarResult:
    """Evaluate Landau-Gauss density, in inverse x units.

    parameters is [location, width, sigma], in x units. Uncertainties use first
    derivatives for independent parameters. Raises HepSpectralError on invalid inputs.
    >>> langaus_pdf(0.0, [0.0, 1.0, 0.5]) > 0
    True
    """
    return _langaus("langaus_pdf", x, parameters, std_dev)


def langaus_cdf(
    x: float, parameters: Vector, std_dev: Deviation | None = None
) -> ScalarResult:
    """Evaluate the dimensionless Landau-Gauss distribution.

    parameters and std_dev use x units. Independent parameter uncertainties use
    first derivatives. Raises HepSpectralError for invalid inputs.
    >>> 0 < langaus_cdf(0.0, [0.0, 1.0, 0.5]) < 1
    True
    """
    return _langaus("langaus_cdf", x, parameters, std_dev)


def _doubles(x: "Vector | memoryview | c.Array[c.c_double]") -> list[float]:
    """Read a sequence, or any buffer of doubles, as a list."""
    try:
        view = memoryview(x)  # type: ignore[arg-type]
    except TypeError:
        return [float(v) for v in x]
    if view.format not in {"d", "@d", "=d", "<d", ">d", "!d"}:
        raise HepSpectralError(1, "x", "must be a buffer of doubles")
    return [value for (value,) in struct.iter_unpack(view.format, view.tobytes())]


def _langaus_batch(
    name: str, x: "Vector | memoryview | c.Array[c.c_double]", parameters: Vector
) -> list[float]:
    if len(parameters) != 3:
        raise HepSpectralError(2, "parameters", "needs location, width and sigma")
    data = _doubles(x)
    out = native.allocate(len(data))
    _run(
        name,
        [
            ("x", native.Input, native.inp(data)),
            ("parameters", native.Langaus, native.Langaus(*parameters)),
            ("result", c.POINTER(native.D), c.cast(out, c.POINTER(native.D))),
        ],
    )
    return list(out)


def langaus_pdf_batch(
    x: "Vector | memoryview | c.Array[c.c_double]", parameters: Vector
) -> list[float]:
    """Evaluate Landau-Gauss density for each x, with the bits of langaus_pdf.

    x is any sequence or buffer of doubles, in x units. An invalid element gives
    NaN in the result and HepSpectralError is raised for the first one.
    >>> langaus_pdf_batch([0.0], [0.0, 1.0, 0.5]) == [langaus_pdf(0.0, [0.0, 1.0, 0.5])]
    True
    """
    return _langaus_batch("langaus_pdf_batch", x, parameters)


def langaus_cdf_batch(
    x: "Vector | memoryview | c.Array[c.c_double]", parameters: Vector
) -> list[float]:
    """Evaluate the Landau-Gauss distribution for each x, with the bits of langaus_cdf.

    x is any sequence or buffer of doubles, in x units. An invalid element gives
    NaN in the result and HepSpectralError is raised for the first one.
    >>> langaus_cdf_batch([0.0], [0.0, 1.0, 0.5]) == [langaus_cdf(0.0, [0.0, 1.0, 0.5])]
    True
    """
    return _langaus_batch("langaus_cdf_batch", x, parameters)


def langaus_pdf_u(x: float, parameters: Vector, std_dev: Deviation) -> ScalarResult:
    """Return density and its first-order uncertainty, both in inverse x units.

    Raises HepSpectralError for invalid inputs or std_dev.
    >>> langaus_pdf_u(0.0, [0.0, 1.0, 0.5], 0.0)[1]
    0.0
    """
    return langaus_pdf(x, parameters, std_dev)


def langaus_cdf_u(x: float, parameters: Vector, std_dev: Deviation) -> ScalarResult:
    """Return distribution and its first-order uncertainty, both dimensionless.

    Raises HepSpectralError for invalid inputs or std_dev.
    >>> langaus_cdf_u(0.0, [0.0, 1.0, 0.5], 0.0)[1]
    0.0
    """
    return langaus_cdf(x, parameters, std_dev)


def langaus_mode(parameters: Vector) -> float:
    """Return the Landau-Gauss mode in the location unit.

    Raises HepSpectralError for invalid [location, width, sigma].
    >>> langaus_mode([0.0, 1.0, 0.0]) < 0
    True
    """
    if len(parameters) != 3:
        raise HepSpectralError(2, "parameters", "needs location, width and sigma")
    mode = _scalar(
        "langaus_mode",
        [("parameters", native.Langaus, native.Langaus(*parameters))],
    )
    if isinstance(mode, list):
        raise HepSpectralError(2, "result", "expected a scalar result")
    return float(mode)


def fox_wolfram(
    momenta: Triples, moments: int = 7, std_dev: TripleDeviation | None = None
) -> VectorResult:
    """Return dimensionless Fox-Wolfram moments H0 through H(moments-1).

    Momenta and independent component errors share momentum units. Uncertainties
    use first derivatives. Raises HepSpectralError for invalid inputs.
    >>> fox_wolfram([[1.0, 0.0, 0.0]], moments=2)
    [1.0, 1.0]
    """
    fields = [_triples("momenta", momenta)]
    if std_dev is not None:
        fields.append(_triples("std_dev", std_dev))
    return _vector(
        "fox_wolfram_u" if std_dev is not None else "fox_wolfram",
        fields,
        native.count("moments", moments),
        uncertainty=std_dev is not None,
    )


def fox_wolfram_u(
    momenta: Triples, std_dev: TripleDeviation, moments: int = 7
) -> VectorResult:
    """Return dimensionless moments and first-order independent component errors.

    Raises HepSpectralError for invalid momenta or std_dev in momentum units.
    >>> fox_wolfram_u([[1.0, 0.0, 0.0]], 0.0, moments=1)
    [[1.0], [0.0]]
    """
    return fox_wolfram(momenta, moments, std_dev)


def jet_image_filter(
    image: Vector,
    shape: Sequence[int],
    kernel: Vector,
    kernel_shape: Sequence[int],
    std_dev: Deviation | None = None,
) -> VectorResult:
    """Filter a row-major image with a fixed, odd, dimensionless 2D kernel.

    Output and exact independent standard uncertainties have image units.
    Raises HepSpectralError for invalid inputs or HepSpectralOverflow on overflow.
    >>> jet_image_filter([2.0], [1, 1], [1.0], [1, 1])
    [2.0]
    """
    fields = [_input("image", image)]
    if std_dev is not None:
        fields.append(_sd(std_dev))
    fields.extend(
        [
            _shape("shape", shape),
            _input("kernel", kernel),
            _shape("kernel_shape", kernel_shape),
        ]
    )
    return _vector(
        "jet_image_filter_u" if std_dev is not None else "jet_image_filter",
        fields,
        len(image),
        shape[1],
        uncertainty=std_dev is not None,
    )


def jet_image_filter_u(
    image: Vector,
    std_dev: Deviation,
    shape: Sequence[int],
    kernel: Vector,
    kernel_shape: Sequence[int],
) -> VectorResult:
    """Return the filtered image and exact standard uncertainties in image units.

    Raises HepSpectralError for invalid inputs or std_dev.
    >>> jet_image_filter_u([2.0], 0.0, [1, 1], [1.0], [1, 1])
    [[2.0], [0.0]]
    """
    return jet_image_filter(image, shape, kernel, kernel_shape, std_dev)


def compound_poisson(
    mean: float,
    single: Vector,
    n: int = 40,
    std_dev: Deviation | None = None,
    std_mean: float = 0.0,
) -> VectorResult:
    """Return n dimensionless compound-Poisson bin probabilities.

    std_dev describes independent single-bin errors; std_mean describes the mean
    count error. Propagation uses first derivatives. Raises HepSpectralError for
    invalid inputs or HepSpectralOverflow on overflow.
    >>> len(compound_poisson(1.0, [0.0, 1.0], n=3))
    3
    """
    fields = [("mean", native.D, mean), _input("single", single)]
    if std_dev is not None:
        deviation = _sd(std_dev)
        _sd(std_mean)
        fields.extend(
            [
                ("std_mean", native.D, std_mean),
                ("std_single", deviation[1], deviation[2]),
            ]
        )
    elif std_mean != 0:
        raise HepSpectralError(1, "std_dev", "provide std_dev when std_mean is nonzero")
    return _vector(
        "compound_poisson_u" if std_dev is not None else "compound_poisson",
        fields,
        native.count("n", n),
        compound_poisson_scratch_len(n, len(single)),
        uncertainty=std_dev is not None,
    )


def compound_poisson_panjer(mean: float, single: Vector, n: int = 40) -> VectorResult:
    """Return n dimensionless probabilities by Panjer recursion.

    Raises HepSpectralError for invalid mean or single; overflow raises HepSpectralOverflow.
    >>> len(compound_poisson_panjer(1.0, [0.0, 1.0], n=3))
    3
    """
    return _vector(
        "compound_poisson_panjer",
        [("mean", native.D, mean), _input("single", single)],
        native.count("n", n),
    )


def compound_poisson_u(
    mean: float, single: Vector, std_mean: float, std_single: Deviation, n: int = 40
) -> VectorResult:
    """Return dimensionless probabilities and first-order independent uncertainties.

    Raises HepSpectralError for invalid inputs; std_single errors name std_dev.
    >>> compound_poisson_u(1.0, [0.0, 1.0], 0.0, 0.0, n=1)[1]
    [0.0]
    """
    return compound_poisson(mean, single, n, std_single, std_mean)


def wiener_deconvolve(
    data: Vector,
    response: Vector,
    noise_power: Vector,
    signal_power: Vector,
    std_dev: Deviation | None = None,
) -> VectorResult:
    """Return a circular Wiener deconvolution in sample units divided by response units.

    noise_power and signal_power are fixed spectral powers. Independent data
    uncertainties propagate exactly. Raises HepSpectralError for invalid inputs.
    >>> wiener_deconvolve([2.0], [1.0], [0.0], [1.0])
    [2.0]
    """
    fields = [
        _input("data", data),
        _input("response", response),
        _input("noise_power", noise_power),
        _input("signal_power", signal_power),
    ]
    if std_dev is not None:
        fields.append(_sd(std_dev))
    return _vector(
        "wiener_deconvolve_u" if std_dev is not None else "wiener_deconvolve",
        fields,
        len(data),
        6 * len(data),
        uncertainty=std_dev is not None,
    )


def wiener_deconvolve_u(
    data: Vector,
    response: Vector,
    noise_power: Vector,
    signal_power: Vector,
    std_dev: Deviation,
) -> VectorResult:
    """Return deconvolved values and exact independent uncertainties in output units.

    Raises HepSpectralError for invalid inputs or std_dev in sample units.
    >>> wiener_deconvolve_u([2.0], [1.0], [0.0], [1.0], 0.0)
    [[2.0], [0.0]]
    """
    return wiener_deconvolve(data, response, noise_power, signal_power, std_dev)


def optimal_filter(
    pulse: Vector, slope: Vector, covariance: Vector
) -> list[list[float]]:
    """Return [amplitude_weights, time_weights, [amplitude_variance, time_variance]].

    Covariance is row-major in sample units squared. Pulse and slope set the
    amplitude and time units. Raises HepSpectralError for invalid or singular inputs.
    >>> len(optimal_filter([1.0, 0.0], [0.0, 1.0], [1.0, 0.0, 0.0, 1.0]))
    3
    """
    size = len(pulse)
    aw, tw = native.output(size), native.output(size)
    result = native.Pair()
    _run(
        "optimal_filter",
        [
            _input("pulse", pulse),
            _input("slope", slope),
            _input("covariance", covariance),
            ("amplitude_weights", native.Output, aw),
            ("time_weights", native.Output, tw),
            ("work", native.Output, native.output(size * size + 2 * size)),
            ("result", c.POINTER(native.Pair), c.pointer(result)),
        ],
    )
    return [native.values(aw), native.values(tw), [result.first, result.second]]


def apply_filter(
    samples: Vector,
    amplitude_weights: Vector,
    time_weights: Vector,
    std_dev: Deviation | None = None,
) -> VectorResult:
    """Return [amplitude, time] in the units set by the fixed weights.

    Independent sample uncertainties propagate exactly. With std_dev, return
    [values, standard uncertainties]. Raises HepSpectralError for invalid inputs.
    >>> apply_filter([2.0], [1.0], [0.5])
    [2.0, 1.0]
    """
    fields = [
        _input("samples", samples),
        _input("amplitude_weights", amplitude_weights),
        _input("time_weights", time_weights),
    ]
    if std_dev is None:
        result = native.Pair()
        _run(
            "apply_filter",
            [*fields, ("result", c.POINTER(native.Pair), c.pointer(result))],
        )
        return [result.first, result.second]
    fields.append(_sd(std_dev))
    quad = native.Quad()
    _run(
        "apply_filter_u", [*fields, ("result", c.POINTER(native.Quad), c.pointer(quad))]
    )
    return [
        [quad.value.first, quad.value.second],
        [quad.std_dev.first, quad.std_dev.second],
    ]


def apply_filter_u(
    samples: Vector, amplitude_weights: Vector, time_weights: Vector, std_dev: Deviation
) -> VectorResult:
    """Return amplitude and time with exact standard uncertainties in their units.

    Raises HepSpectralError for invalid inputs or std_dev in sample units.
    >>> apply_filter_u([2.0], [1.0], [0.5], 0.0)
    [[2.0, 1.0], [0.0, 0.0]]
    """
    return apply_filter(samples, amplitude_weights, time_weights, std_dev)


def beam_tune(turns: Vector, std_dev: Deviation | None = None) -> ScalarResult:
    """Return the largest Hann-windowed frequency in inverse turns.

    Independent sample errors use first derivatives at an isolated interior peak.
    Raises HepSpectralError for invalid data or an undefined uncertainty.
    >>> 0 <= beam_tune([1.0, 0.0, -1.0, 0.0]) <= 0.5
    True
    """
    fields = [_input("turns", turns)]
    if std_dev is not None:
        fields.append(_sd(std_dev))
    fields.append(("work", native.Output, native.output(len(turns))))
    return _scalar(
        "beam_tune_u" if std_dev is not None else "beam_tune",
        fields,
        pair=std_dev is not None,
    )


def beam_tune_u(turns: Vector, std_dev: Deviation) -> ScalarResult:
    """Return tune and first-order standard uncertainty, both in inverse turns.

    Raises HepSpectralError for invalid samples, std_dev or a nonisolated peak.
    >>> beam_tune_u([1.0, 0.0, -1.0, 0.0], 0.0)[1]
    0.0
    """
    return beam_tune(turns, std_dev)


def _inversion(
    name: str, phi: Callable[[float], complex], x: float, limits: Sequence[float]
) -> list[float]:
    if len(limits) != 3:
        raise HepSpectralError(2, "limits", "needs tolerance, t_max and max_panels")
    panels = limits[2]
    if not math.isfinite(panels) or int(panels) != panels:
        raise HepSpectralError(1, "limits", "max_panels must be an integer")
    native_limits = native.Limits(
        limits[0], limits[1], native.count("limits", int(panels))
    )
    state = _CallbackState()

    def callback(t: float, _context: object, out: "c._Pointer[c.c_double]") -> None:
        if state.error is not None:
            out[0], out[1] = math.nan, math.nan
            return
        with state:
            value = complex(phi(t))
            out[0], out[1] = value.real, value.imag
        if state.error is not None:
            out[0], out[1] = math.nan, math.nan

    result = native.Pair()
    try:
        _run(
            "python_" + name,
            [
                ("phi", native.Phi, native.Phi(callback)),
                ("context", c.c_void_p, None),
                ("x", native.D, x),
                ("limits", native.Limits, native_limits),
                ("result", c.POINTER(native.Pair), c.pointer(result)),
            ],
        )
    finally:
        if state.error is not None:
            raise state.error
    return [result.first, result.second]


def density_at(
    phi: Callable[[float], complex],
    x: float,
    limits: Sequence[float] = (1e-8, 1e8, 200000),
) -> list[float]:
    """Invert a characteristic function; return [density, integration error].

    x has the sample unit; phi's argument has inverse sample units. Density and
    error have inverse sample units. Raises HepSpectralError for invalid limits.
    >>> abs(density_at(lambda t: complex(math.exp(-t)), 0.0)[0] - 1/math.pi) < 1e-6
    True
    """
    return _inversion("density_at", phi, x, limits)


def distribution_at(
    phi: Callable[[float], complex],
    x: float,
    limits: Sequence[float] = (1e-8, 1e8, 200000),
) -> list[float]:
    """Invert a characteristic function; return [distribution, integration error].

    Both outputs are dimensionless. x has sample units; phi takes inverse sample
    units. Raises HepSpectralError for invalid inputs or limits.
    >>> distribution_at(lambda t: complex(math.exp(-t)), 0.0)[0]
    0.5
    """
    return _inversion("distribution_at", phi, x, limits)


def transverse_momentum(
    f: Callable[[float], float], q: float, step: float, terms: int
) -> list[float]:
    """Return [integral of b J0(q b) f(b), truncation error] by Ogata quadrature.

    b has inverse q units. Output has f units divided by q units squared.
    step is dimensionless. Raises HepSpectralError for invalid q, step or terms.
    >>> transverse_momentum(lambda b: math.exp(-b*b/2), 1.0, 0.01, 128)[0] > 0
    True
    """
    state = _CallbackState()

    def callback(b: float, _context: object) -> float:
        if state.error is not None:
            return math.nan
        with state:
            return float(f(b))
        return math.nan

    result = native.Pair()
    try:
        _run(
            "transverse_momentum",
            [
                ("f", native.Integrand, native.Integrand(callback)),
                ("context", c.c_void_p, None),
                ("q", native.D, q),
                ("step", native.D, step),
                ("terms", native.Z, native.count("terms", terms)),
                ("result", c.POINTER(native.Pair), c.pointer(result)),
            ],
        )
    finally:
        if state.error is not None:
            raise state.error
    return [result.first, result.second]


def _tri(name: str, items: Triples) -> tuple[str, type, object, object]:
    rows = [list(row) for row in items]
    if any(len(row) != 3 for row in rows):
        raise HepSpectralError(1, name, "each item must have 3 values")
    array = (native.D * 3 * len(rows))(*[(native.D * 3)(*row) for row in rows])
    return name, native.Triples, native.Triples(array, len(rows)), array


def _event(
    name: str, momenta: Triples, std_dev: Triples | None, size: int, extra: int
) -> tuple[list[float], list[float]]:
    fields = [_tri("momenta", momenta)]
    if std_dev is not None:
        fields.append(_tri("std_dev", std_dev))
    out = (native.D * size)()
    err = (native.D * max(extra, 1))()
    request: list[Field] = [(k, t, v) for k, t, v, _ in fields]
    request.append(("out", c.POINTER(native.D), c.cast(out, c.POINTER(native.D))))
    if std_dev is not None:
        request.append(("out_std_dev", c.POINTER(native.D), c.cast(err, c.POINTER(native.D))))
    _run(name + ("_u" if std_dev is not None else ""), request)
    return list(out), list(err)[:extra]


def thrust(momenta: Triples, std_dev: Triples | None = None) -> list[float]:
    """Return the thrust event shape of [px, py, pz] momenta in one unit.

    The result is [thrust, axis x, y, z, major, major axis x, y, z, minor,
    minor axis x, y, z]; the shapes have no unit. With std_dev (one [px, py, pz]
    item per momentum) the thrust uncertainty is appended as a last item.
    Raises HepSpectralError for no momenta, non-finite values or more than 24 particles.
    >>> round(thrust([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]])[0], 12)
    1.0
    """
    values, err = _event("thrust", momenta, std_dev, 12, 1)
    return values + err if std_dev is not None else values


def sphericity(momenta: Triples, std_dev: Triples | None = None) -> list[float]:
    """Return [sphericity, aplanarity, eigenvalue 1, 2, 3] of [px, py, pz] momenta.

    The values have no unit. With std_dev the uncertainties of the sphericity and
    the aplanarity are appended. Raises HepSpectralError for invalid momenta.
    >>> round(sphericity([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]])[0], 12)
    0.0
    """
    values, err = _event("sphericity", momenta, std_dev, 5, 2)
    return values + err if std_dev is not None else values


def linear_tensor(momenta: Triples, std_dev: Triples | None = None) -> list[float]:
    """Return [C, D, eigenvalue 1, 2, 3] of the linear momentum tensor.

    The values have no unit. With std_dev the uncertainties of C and D are
    appended. Raises HepSpectralError for invalid momenta.
    >>> round(linear_tensor([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]])[0], 12)
    0.0
    """
    values, err = _event("linear_tensor", momenta, std_dev, 5, 2)
    return values + err if std_dev is not None else values


def thrust_u(momenta: Triples, std_dev: Triples) -> list[float]:
    """Return the thrust values with the thrust uncertainty as a last item.

    Raises HepSpectralError for invalid momenta or std_dev in momentum units.
    >>> len(thrust_u([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]], [[0.0, 0.0, 0.0]] * 2))
    13
    """
    return thrust(momenta, std_dev)


def sphericity_u(momenta: Triples, std_dev: Triples) -> list[float]:
    """Return the sphericity values with the sphericity and aplanarity uncertainties.

    Raises HepSpectralError for invalid momenta or std_dev in momentum units.
    >>> len(sphericity_u([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]], [[0.0, 0.0, 0.0]] * 2))
    7
    """
    return sphericity(momenta, std_dev)


def linear_tensor_u(momenta: Triples, std_dev: Triples) -> list[float]:
    """Return the linear tensor values with the uncertainties of C and D.

    Raises HepSpectralError for invalid momenta or std_dev in momentum units.
    >>> len(linear_tensor_u([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]], [[0.0, 0.0, 0.0]] * 2))
    7
    """
    return linear_tensor(momenta, std_dev)


def event_isotropy(momenta: Triples, ring_points: int = 64) -> float:
    """Return the event isotropy in radians against a ring of ring_points points.

    Uses the transverse plane (px, py) with the arc distance. ring_points is 1 to
    65536. Raises HepSpectralError for invalid momenta or ring_points.
    >>> event_isotropy([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]], 4) > 0
    True
    """
    particles = native.Z(event_isotropy_work_len(len(momenta)))
    name, kind, value, keep = _tri("momenta", momenta)
    work = (native.D * max(particles.value, 1))()
    out = native.D()
    _run(
        "event_isotropy",
        [(name, kind, value),
         ("ring_points", native.Z, native.count("ring_points", ring_points)),
         ("work", c.POINTER(native.D), c.cast(work, c.POINTER(native.D))),
         ("work_len", native.Z, particles.value),
         ("out", c.POINTER(native.D), c.pointer(out))],
    )
    del keep
    return out.value


def event_isotropy_work_len(particles: int) -> int:
    """Return the number of work items that event_isotropy needs (2 per particle).

    Saturates at the largest size_t when twice the count does not fit.
    Raises HepSpectralError when particles is negative.
    >>> event_isotropy_work_len(3)
    6
    """
    result = native.Z()
    _run(
        "event_isotropy_work_len",
        [("particles", native.Z, native.count("particles", particles)),
         ("result", c.POINTER(native.Z), c.pointer(result))],
    )
    return int(result.value)

# Install generated number dispatch.
_install(globals())
