# Copyright (C) 2026 Kevin J. Rice
"""Given indexed number forms, when called, then dispatch without silent integer loss."""

import ast
import copy
import csv
import inspect
import re
import subprocess
import sys
from fractions import Fraction
from itertools import starmap
from pathlib import Path

import pyrmathdynamics as dynamics
import pytest
from pyrmathdynamics._functions import EXPORTS

from .test_replay import require


def test_batch_ratio_and_integer() -> None:
    """Given exact inputs, when a rounded batch runs, then match the plain call."""
    out = [0.0]
    dynamics.rayleigh_ratio_batch(Fraction(1, 10), Fraction(1, 5), [1], out)
    require(out == [dynamics.rayleigh_ratio(0.1, 0.2, 1.0)], "rounded ratio")
    dynamics.cqc_correlation_batch([1], [Fraction(1, 20)], out)
    require(out == [1.0], "correlation")


def test_large_integer() -> None:
    """Given 2^53 + 1, when rounded or mixed with float, then reject loss."""
    with pytest.raises(ValueError, match="exactly"):
        dynamics.rayleigh_ratio_batch(2**53 + 1, 1, [1], [0.0])
    with pytest.raises(ValueError, match="exactly"):
        dynamics.rayleigh_ratio(2**53 + 1, 0.1, 1.0)


def test_bool_and_zero_denominator() -> None:
    """Given bool or a zero denominator, when converted, then refuse it."""
    with pytest.raises(TypeError, match="bool"):
        dynamics.harmonic_response(zeta=True, r=1.0)
    with pytest.raises(ZeroDivisionError):
        dynamics.cqc_correlation_batch([Fraction(1, 0)], [1], [0.0])


def test_numpy_dispatch() -> None:
    """Given numpy f32 inputs, when using the plain name, then match explicit f32 bits."""
    np = pytest.importorskip("numpy")
    expected = dynamics.harmonic_response_f32(0.05, 0.8)
    actual = dynamics.harmonic_response(np.float32(0.05), np.float32(0.8))
    require(actual == expected, "automatic f32 scalar result")
    out = [0.0]
    dynamics.rayleigh_ratio_batch(np.float32(0.1), np.float32(0.2), [np.float32(1)], out)
    require(out == [dynamics.rayleigh_ratio_f32(0.1, 0.2, 1.0)], "automatic batch f32")


def test_f32_range() -> None:
    """Given a finite value above f32 range, when narrowed, then report an error."""
    with pytest.raises(ValueError, match="range of f32"):
        dynamics.harmonic_response_f32(0.05, 1e40)
    with pytest.raises(ValueError, match="range of f32"):
        dynamics.rayleigh_ratio_batch_f32(1e40, 1.0, [1.0], [0.0])


def test_mixed_fraction() -> None:
    """Given float beside a fraction, when dispatched, then use checked plain inputs."""
    out = [0.0]
    dynamics.rayleigh_ratio_batch(Fraction(1, 10), 0.2, [1], out)
    require(out == [dynamics.rayleigh_ratio(0.1, 0.2, 1.0)], "mixed result")


def test_no_numpy_import() -> None:
    """Given a fresh interpreter, when the package loads, then it does not import numpy."""
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathdynamics; import sys; print('numpy' in sys.modules)"],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    require(result.stdout == "False\n", "numpy was imported")


def _example(text: str) -> object:
    """Translate only the literal Rust examples used by the shared number index."""
    text = re.sub(r"_(?:f64|f32|i64|u32)\b", "", text).strip()
    text = text.removeprefix("&mut ").removeprefix("&")
    if text.startswith("crate::Sdof::new"):
        return dynamics.Sdof(
            *ast.literal_eval(text.removeprefix("crate::Sdof::new").removesuffix(".unwrap()")),
        )
    if "{" in text:
        name, body = text.split("{", 1)
        fields = {}
        for part in _split(body.rsplit("}", 1)[0]):
            key, value = part.split(":", 1)
            fields[key.strip()] = _example(value)
        kind = dynamics.ModalBasis if "ModalBasis" in name else dynamics.MdofMatrices
        return kind(**fields)
    if text.startswith("["):
        body = text[1:-1]
        if ";" in body and body.rsplit(";", 1)[1].strip().isdigit():
            item, count = body.rsplit(";", 1)
            result = [_example(item) for _ in range(int(count))]
        else:
            result = [_example(part) for part in _split(body)]
        return result
    return ast.literal_eval(text)


def _split(text: str) -> list[str]:
    """Split example arguments while retaining nested Rust lists and structures."""
    depth, start, result = 0, 0, []
    for index, char in enumerate(text):
        if char in "([{":
            depth += 1
        elif char in ")]}":
            depth -= 1
        elif char == "," and depth == 0:
            result.append(text[start:index].strip())
            start = index + 1
    if text[start:].strip():
        result.append(text[start:].strip())
    return result


def test_index_examples() -> None:
    """Given each indexed example, when both float forms run, then match existing bindings."""
    path = Path(__file__).resolve().parents[2] / "docs/number-forms.tsv"
    with path.open(encoding="utf-8") as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    for row in rows:
        if row["f64"] == "-":
            continue
        name = row["function"]
        arguments = [_example(part) for part in _split(row["example"])]
        parameters = inspect.signature(getattr(dynamics, name)).parameters
        arguments = [
            _flat(value)
            if isinstance(value, list) and not (name == "newmark_mdof" and field == "init")
            else value
            for field, value in zip(parameters, arguments, strict=True)
        ]
        for suffix in ("", "_f32"):
            if suffix and row["f32"] == "-":
                continue
            function = getattr(dynamics, name + suffix, None)
            if not callable(function):
                message = f"missing indexed form {name}{suffix}"
                raise TypeError(message)
            actual = copy.deepcopy(arguments)
            if row["module"] == "batch":
                function(*actual)
                plain = getattr(dynamics, name.removesuffix("_batch") + suffix)
                lane = actual[-2]
                if not isinstance(lane, list):
                    message = "batch example must contain a lane list"
                    raise TypeError(message)
                expected = (
                    [plain(*actual[:2], x) for x in lane]
                    if name.startswith("rayleigh")
                    else list(starmap(plain, zip(*actual[:2], strict=True)))
                )
                require(actual[-1] == expected, f"batch example {name}{suffix}")
            else:
                expected = copy.deepcopy(arguments)
                left = function(*actual)
                right = EXPORTS[name + suffix](*expected)
                require(
                    left == right and actual == expected,
                    f"plain bits or output {name}{suffix}",
                )
        if row["ratio"] != "-":
            require(row["module"] == "batch", f"missing ratio marshaler for {name}")
            exact = [_ratio_example(value) for value in arguments[:-1]]
            actual = copy.deepcopy(arguments)
            getattr(dynamics, name)(*exact, actual[-1])
            plain = copy.deepcopy(arguments)
            getattr(dynamics, name)(*plain)
            require(actual[-1] == plain[-1], f"rounded ratio outputs {name}")


def _ratio_example(value: object) -> Fraction | list[Fraction]:
    """Convert a numeric example after validating its scalar or lane shape."""
    if isinstance(value, list):
        return [Fraction(x) for x in value]
    if not isinstance(value, (int, float, Fraction)):
        message = "ratio example must contain numeric values"
        raise TypeError(message)
    return Fraction(value)


def _flat(value: list) -> list:
    """Flatten native buffer examples while preserving their numeric values."""
    return [x for item in value for x in (_flat(item) if isinstance(item, list) else [item])]


@pytest.mark.parametrize("name", ["rayleigh_ratio_batch", "cqc_correlation_batch"])
def test_batch_errors_preserve_output(name: str) -> None:
    """Given invalid lanes, when conversion or calculation fails, then preserve every output."""
    out = [7.0, 8.0]
    call = getattr(dynamics, name)
    args = (0, 1, [1, 0]) if name.startswith("rayleigh") else ([1, -1], [Fraction(1, 20)] * 2)
    with pytest.raises(ValueError, match=r"\w"):
        call(*args, out)
    require(out == [7.0, 8.0], "partial batch output")
    args = (0, 1, [1, 2]) if name.startswith("rayleigh") else ([1], [Fraction(1, 20)] * 2)
    with pytest.raises(ValueError, match=r"shorter|equal lengths"):
        call(*args, [0.0])


def test_integral_fraction_precision() -> None:
    """Given an integral fraction above exact float precision, when mixed, then reject it."""
    with pytest.raises(ValueError, match="exactly"):
        dynamics.rayleigh_ratio_batch(Fraction(2**53 + 1), 0.1, [1.0], [0.0])


@pytest.mark.parametrize("name", ["rayleigh_ratio_batch", "cqc_correlation_batch"])
def test_integer_form(name: str) -> None:
    """Given integer lanes, when each indexed integer form runs, then match scalar results."""
    out = [0.0]
    args = (0, 1, [1]) if name.startswith("rayleigh") else ([1], [1])
    getattr(dynamics, name)(*args, out)
    require(out == ([0.5] if name.startswith("rayleigh") else [1.0]), "integer form")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_mixed_fraction_scalar(suffix: str) -> None:
    """Given a fraction beside a float, when a scalar runs, then use its plain form."""
    function = getattr(dynamics, "rayleigh_ratio" + suffix)
    actual = function(Fraction(1, 10), 0.2, 1.0)
    require(actual == function(0.1, 0.2, 1.0), "mixed scalar result")
