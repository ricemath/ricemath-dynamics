# Copyright (C) 2026 Kevin J. Rice
"""Numbers with an uncertainty for the in-scope functions, under the same names.

A value is uncertain when it has the attributes ``nominal`` and ``std_dev`` (for example
``pyrmathuncertain.Uncertain``). This package does not import any uncertainty package: it looks for
the attributes only after the plain path has found that an argument is not a number.

The result is made with the operators of the caller's objects:
``value + sum(g[i] * (x[i] - x[i].nominal))``. The gradient ``g``, the near_limit notes and the
unavailable outputs come from the C function ``rm_dynamics_<name>_propagate``. When two inputs are
correlated and their type has a ``covariance(other)`` method, the C call gets their correlation
matrix.
"""

import ctypes as ct
import functools
import inspect
import warnings
from collections.abc import Callable, Iterator

from ._native import LIB, Detail, DynamicsError, check

# name: (inputs in C order, outputs, number of exact integer arguments after the inputs).
# A name "sys" in the inputs stands for the two fields omega and zeta of an Sdof.
SPEC: dict[str, tuple[tuple[str, ...], tuple[str, ...] | None, tuple[str, ...]]] = {
    "rayleigh_coefficients": (
        ("omega_i", "omega_j", "zeta_i", "zeta_j"),
        ("a0", "a1"),
        (),
    ),
    "rayleigh_ratio": (("a0", "a1", "omega"), None, ()),
    "zeta_from_decay": (("u_first", "u_last"), None, ("cycles",)),
    "zeta_from_half_power": (("f1", "f2"), None, ()),
    "cqc_correlation": (("beta", "zeta"), None, ()),
    "harmonic_response": (("zeta", "r"), ("rd", "phase", "rv", "ra", "tr"), ()),
    "resonance_peak": (("zeta",), ("ratio", "amplification"), ()),
    "free_response": (("sys", "u0", "v0", "t"), ("u", "v", "a"), ()),
    "step_response": (("sys", "t"), ("u", "v"), ()),
    "rectangular_pulse_response": (("sys", "td", "t"), ("u", "v"), ()),
    "ramp_step_response": (("sys", "tr", "t"), ("u", "v"), ()),
    "half_sine_pulse_response": (("sys", "td", "t"), ("u", "v"), ()),
    "triangular_pulse_response": (("sys", "td", "t"), ("u", "v"), ()),
}
_BAD_STD_DEV, _BAD_CORRELATION, _UNAVAILABLE = 8, 9, 10
_NOTE_NEAR_LIMIT, _NOTE_UNAVAILABLE = 1, 2
_NUMBERS = (float, int)


class NearLimitWarning(UserWarning):
    """The result is valid, but an input or a seam is within 2 standard deviations of a limit."""


class BadStdDevError(DynamicsError, ValueError):
    """A std_dev that is negative, infinite or NaN."""


class BadCorrelationError(DynamicsError, ValueError):
    """A correlation matrix that is not valid."""


class UnavailableError(DynamicsError, ArithmeticError):
    """No output has a correct std_dev at this point."""


_ERRORS = {
    _BAD_STD_DEV: BadStdDevError,
    _BAD_CORRELATION: BadCorrelationError,
    _UNAVAILABLE: UnavailableError,
}


def is_uncertain(x: object) -> bool:
    """Say whether `x` is not a plain number and has the number attributes."""
    return type(x) not in _NUMBERS and hasattr(x, "nominal") and hasattr(x, "std_dev")


class UncertainResult:
    """Uncertain values by field; iterating gives them in order, like the plain tuple.

    `unavailable` maps the name of an unavailable field (its value is None) to the reason.
    """

    def __init__(
        self,
        fields: tuple[str, ...],
        values: list[object],
        unavailable: dict[str, str],
    ) -> None:
        """Keep one value (or None) for each field."""
        self._fields, self._values, self.unavailable = (
            fields,
            tuple(values),
            unavailable,
        )
        for name, value in zip(fields, values, strict=True):
            setattr(self, name, value)

    def __iter__(self) -> Iterator[object]:
        """Iterate over the values in the order of the plain result."""
        return iter(self._values)

    def __len__(self) -> int:
        """Return the number of fields."""
        return len(self._values)

    def __getitem__(self, index: int) -> object:
        """Return one value by position."""
        return self._values[index]

    def __repr__(self) -> str:
        """Show each field, and for an unavailable field its reason."""
        items = ", ".join(f"{n}={v!r}" for n, v in zip(self._fields, self._values, strict=True))
        reasons = "".join(f"; {n} unavailable: {r}" for n, r in self.unavailable.items())
        return f"UncertainResult({items}{reasons})"


def _prototype(name: str, precision: int, extra: int) -> Callable[..., int]:
    scalar = ct.c_float if precision else ct.c_double
    suffix = "_f32" if precision else ""
    function = getattr(LIB, f"rm_dynamics_{name}{suffix}_propagate")
    pointer = ct.POINTER(scalar)
    function.__setattr__("restype", ct.c_int32)
    function.__setattr__(
        "argtypes",
        [
            pointer, pointer, pointer, pointer, pointer, ct.POINTER(ct.c_int32), pointer,
            *([ct.c_uint32] * extra), ct.POINTER(Detail),
        ],
    )  # fmt: skip
    return function


def _correlation(xs: list, stds: list[float]) -> list[float] | None:
    n = len(xs)
    matrix, any_off = [0.0] * (n * n), False
    for i in range(n):
        matrix[i * n + i] = 1.0
        for j in range(i + 1, n):
            covariance = getattr(xs[i], "covariance", None)
            if covariance is None or not stds[i] or not stds[j] or not is_uncertain(xs[j]):
                continue
            r = float(covariance(xs[j])) / (stds[i] * stds[j])
            matrix[i * n + j] = matrix[j * n + i] = r
            any_off = any_off or r != 0.0
    return matrix if any_off else None


def propagate(name: str, precision: int, inputs: list, extra: list[int]) -> object:
    """Call the C propagate function and build the uncertain result."""
    names, fields, _ = SPEC[name]
    flat = [n for n in names if n != "sys"]
    n_in = len(inputs)
    scalar = (ct.c_double, ct.c_float)[precision]
    nominal = [float(x.nominal) if is_uncertain(x) else float(x) for x in inputs]
    stds = [float(x.std_dev) if is_uncertain(x) else 0.0 for x in inputs]
    n_out = len(fields) if fields else 1
    corr = _correlation(inputs, stds) if sum(map(is_uncertain, inputs)) > 1 else None
    out_v, out_s = (scalar * n_out)(), (scalar * n_out)()
    out_n, out_g = (ct.c_int32 * n_out)(), (scalar * (n_out * n_in))()
    detail = Detail()
    code = _prototype(name, precision, len(extra))(
        (scalar * n_in)(*nominal), (scalar * n_in)(*stds),
        (scalar * (n_in * n_in))(*corr) if corr else None,
        out_v, out_s, out_n, out_g, *extra, ct.byref(detail),
    )  # fmt: skip
    if code:
        kind = code & 255
        if kind in _ERRORS:
            raise _ERRORS[kind](code, detail)
        check(code, detail)
    values, unavailable, warned = [], {}, []
    for k in range(n_out):
        field = fields[k] if fields else name
        note = out_n[k]
        if note & 255 == _NOTE_UNAVAILABLE:
            unavailable[field] = ct.string_at(LIB.rm_dynamics_note_text(note)).decode()
            values.append(None)
            continue
        if note & 255 == _NOTE_NEAR_LIMIT and note >> 8 and flat[(note >> 8) - 1] not in warned:
            warned.append(flat[(note >> 8) - 1])
        result = out_v[k]
        for i, x in enumerate(inputs):
            if is_uncertain(x):
                result = result + out_g[k * n_in + i] * (x - nominal[i])
        values.append(result)
    for input_name in warned:
        message = f"{name}: {input_name} is near a limit (within 2 std_dev); the result is valid"
        warnings.warn(message, NearLimitWarning, stacklevel=4)
    if not fields:
        return values[0]
    return UncertainResult(fields, values, unavailable)


def wrap(
    name: str,
    plain: Callable[..., object],
    precision: int,
    sdof: type,
) -> Callable[..., object]:
    """Return `plain` extended for uncertain arguments; a plain call takes the plain path."""
    signature = inspect.signature(plain)
    names, _, extra_names = SPEC[name.removesuffix("_f32")]

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        for x in (*args, *kwargs.values()):
            t = type(x)
            if t is float or t is int:
                continue
            if is_uncertain(x):
                break
            if t is sdof and (
                is_uncertain(getattr(x, "omega", None)) or is_uncertain(getattr(x, "zeta", None))
            ):
                break
        else:
            return plain(*args, **kwargs)
        bound = signature.bind(*args, **kwargs).arguments
        inputs: list = []
        for n in names:
            if n == "sys":
                inputs += [bound[n].omega, bound[n].zeta]
            else:
                inputs.append(bound[n])
        return propagate(
            name.removesuffix("_f32"),
            precision,
            inputs,
            [bound[n] for n in extra_names],
        )

    # Keep the public function one step from the pyo3 function, as before this wrapper.
    call.__wrapped__ = getattr(plain, "__wrapped__", plain)  # type: ignore[attr-defined]
    return call
