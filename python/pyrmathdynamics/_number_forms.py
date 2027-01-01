# Copyright (C) 2026 Kevin J. Rice
"""Private number dispatch and caller-owned batch buffers; no numpy import."""

import ctypes as ct
import functools
import inspect
import math
import sys
from array import array
from collections.abc import Callable, Iterable, Iterator
from fractions import Fraction
from itertools import chain
from typing import cast

from ._native import LIB, Detail, check


class _Ratio(ct.Structure):
    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _leaves(value: object) -> Iterator[object]:
    """Visit real inputs, including the fields of existing binding structures."""
    if getattr(value, "ndim", None) == 0:
        yield value
    elif hasattr(value, "omega") and hasattr(value, "zeta"):
        for field in ("omega", "zeta"):
            yield getattr(value, field)
    elif hasattr(value, "m") and hasattr(value, "k"):
        for field in ("m", "c", "k"):
            yield from _leaves(getattr(value, field))
    elif hasattr(value, "omega2") and hasattr(value, "phi"):
        for field in ("omega2", "phi", "gamma"):
            yield from _leaves(getattr(value, field))
    elif isinstance(value, (list, tuple, memoryview, array)) or hasattr(value, "__array__"):
        items: Iterable[object] = cast("Iterable[object]", value)
        for item in items:
            yield from _leaves(item)
    else:
        yield value


def _float32(value: object) -> bool:
    """Recognize numpy's scalar only when numpy is already loaded by the caller."""
    numpy = sys.modules.get("numpy")
    kind = getattr(numpy, "float32", None)
    return kind is not None and isinstance(value, kind)


def _checked(value: object, *, narrow: bool = False) -> None:
    """Refuse bool, lost integer bits and overflow before crossing the native boundary."""
    if isinstance(value, bool):
        message = "bool is not a real argument"
        raise TypeError(message)
    if isinstance(value, int) or (isinstance(value, Fraction) and value.denominator == 1):
        try:
            converted = float(value)
        except OverflowError as error:
            message = "integer cannot be represented exactly as float"
            raise ValueError(message) from error
        if converted != value:
            message = "integer cannot be represented exactly as float"
            raise ValueError(message)
    if narrow and isinstance(value, (float, int, Fraction)):
        number = float(value)
        if math.isfinite(number) and math.isinf(ct.c_float(number).value):
            message = "value is above the range of f32"
            raise ValueError(message)


def _dispatch(functions: dict, name: str, fields: tuple[str, ...]) -> None:
    """Extend both existing names while retaining backend signatures and float bits."""
    for suffix in ("", "_f32"):
        key = name + suffix
        if key in functions:
            functions[key] = _wrapper(functions[key], functions[name + "_f32"], fields, suffix)


def _wrapper(
    plain: Callable,
    narrow: Callable,
    fields: tuple[str, ...],
    suffix: str,
) -> Callable:
    """Return a type dispatcher for a function whose ratio form is absent in the index."""
    signature = inspect.signature(plain)

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        leaves = [x for field in fields for x in _leaves(bound.arguments[field])]
        use_narrow = bool(suffix) or (bool(leaves) and all(_float32(x) for x in leaves))
        mixed = any(isinstance(x, float) or _float32(x) for x in leaves)
        for value in leaves:
            _checked(value, narrow=use_narrow)
            if isinstance(value, Fraction) and not mixed:
                message = "ratio form is absent in docs/number-forms.tsv for this function"
                raise TypeError(message)
        return (narrow if use_narrow else plain)(*args, **kwargs)

    call.__wrapped__ = getattr(plain, "__wrapped__", plain)
    return call


def _ratio(value: object) -> _Ratio:
    """Encode an exact input in the signed 64-bit ratio ABI without rounding."""
    if not isinstance(value, (int, float, Fraction)):
        message = "ratio input must be an integer, float or Fraction"
        raise TypeError(message)
    exact = Fraction(value)
    if not (-(2**63) <= exact.numerator < 2**63 and 0 < exact.denominator < 2**63):
        message = "ratio numerator and denominator must fit signed 64-bit integers"
        raise ValueError(message)
    return _Ratio(exact.numerator, exact.denominator)


def _batch(functions: dict, name: str, fields: tuple[str, ...], *, f32: bool, ratio: bool) -> None:
    """Install batch forms using one shared marshaler, including the present suffix pattern."""
    for suffix in ("", "_f32") if f32 else ("",):
        functions[name + suffix] = _batch_wrapper(name, fields, suffix, ratio=ratio)


def _batch_wrapper(name: str, fields: tuple[str, ...], suffix: str, *, ratio: bool) -> Callable:
    """Build an inspectable wrapper for one allocation-free native batch export."""
    signature = inspect.Signature(
        [
            inspect.Parameter(field, inspect.Parameter.POSITIONAL_OR_KEYWORD)
            for field in (*fields, "out")
        ],
    )

    def call(*args: object, **kwargs: object) -> None:
        bound = signature.bind(*args, **kwargs).arguments
        out = bound["out"]
        n = len(bound[fields[-1]])
        if len(out) < n:
            message = "out is shorter than the input"
            raise ValueError(message)
        lanes = []
        for field in fields:
            value = bound[field]
            lane = (
                [value] * n
                if isinstance(value, (float, int, Fraction)) or _float32(value)
                else list(value)
            )
            if len(lane) != n:
                message = "batch inputs must have equal lengths"
                raise ValueError(message)
            lanes.append(lane)
        leaves = list(chain.from_iterable(lanes))
        narrow = bool(suffix) or (bool(leaves) and all(_float32(x) for x in leaves))
        exact = not narrow and any(isinstance(x, (int, Fraction)) for x in leaves)
        mixed = any(isinstance(x, float) or _float32(x) for x in leaves)
        for value in leaves:
            _checked(value, narrow=narrow)
        use_ratio = exact and not mixed and ratio
        scalar = ct.c_float if narrow else ct.c_double
        source = _Ratio if use_ratio else scalar
        convert = _ratio if use_ratio else float
        inputs = [(source * max(1, n))(*(convert(x) for x in lane)) for lane in lanes]
        result = (scalar * max(1, n))()
        native_suffix = "_ratio" if use_ratio else "_f32" if narrow else ""
        function = getattr(LIB, "rm_dynamics_" + name + native_suffix)
        function.argtypes = [
            *[ct.POINTER(source)] * len(fields),
            ct.c_size_t,
            ct.POINTER(scalar),
            ct.POINTER(Detail),
        ]
        function.restype = ct.c_int32
        detail = Detail()
        check(function(*inputs, n, result, ct.byref(detail)), detail)
        out[:n] = result[:n]

    call.__name__ = name + suffix
    call.__doc__ = f"Call {name} with caller-owned output storage."
    call.__dict__["__signature__"] = signature
    return call
