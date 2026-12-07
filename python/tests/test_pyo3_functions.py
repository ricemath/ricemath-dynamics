# Copyright (C) 2026 Kevin J. Rice
"""The public functions of pyrmdynamics._native_pyo3 against the ctypes layer.

Plain pytest (this project has no pytest-bdd). The gate builds the pyo3 module and gives its
path in RICEMATH_DYNAMICS_PYO3. Each test states its Given / When / Then in its docstring.
"""

import array
import importlib
import inspect
import os
import shutil
import struct
import threading
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

import pyrmdynamics as dynamics
import pytest

from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]
SYS = dynamics.Sdof(omega=6.0, zeta=0.05)
# The functions of the pyo3 module, by source module of the crate, with one valid call each.
CALLS: dict[str, tuple[object, ...]] = {
    "free_response": (SYS, 0.01, 0.2, 0.3),
    "harmonic_response": (0.05, 0.8),
    "resonance_peak": (0.05,),
    "rayleigh_coefficients": (2.0, 9.0, 0.05, 0.04),
    "rayleigh_ratio": (0.2, 0.003, 4.0),
    "zeta_from_decay": (1.0, 0.4, 3),
    "zeta_from_half_power": (1.9, 2.1),
    "step_response": (SYS, 0.4),
    "rectangular_pulse_response": (SYS, 0.2, 0.5),
    "ramp_step_response": (SYS, 0.2, 0.5),
    "half_sine_pulse_response": (SYS, 0.2, 0.5),
    "triangular_pulse_response": (SYS, 0.2, 0.5),
    "participation": ([2.0, 0.0, 0.0, 1.0], 2, [0.5, 0.5], [1.0, 1.0]),
    "srss": ([3.0, 4.0, 1.5],),
    "cqc_correlation": (0.8, 0.05),
    "cqc": ([1.0, 0.5], [1.0, 2.0], 0.05),
    "piecewise_peak": (SYS, 0.01, [0.0, 1.0, 0.5, -0.2, 0.0]),
}


@pytest.fixture(scope="module")
def native(tmp_path_factory: pytest.TempPathFactory) -> ModuleType:
    """Import the built pyo3 module as pyrmdynamics._native_pyo3 (development mode)."""
    built = os.environ.get("RICEMATH_DYNAMICS_PYO3")
    if not built:
        pytest.fail("RICEMATH_DYNAMICS_PYO3 names no built pyo3 module")
    folder = tmp_path_factory.mktemp("pyo3functions") / "pyrmdynamics"
    folder.mkdir()
    shutil.copy(built, folder / "_native_pyo3.abi3.so")
    dynamics.__path__.append(str(folder))
    try:
        return importlib.import_module("pyrmdynamics._native_pyo3")
    finally:
        dynamics.__path__.remove(str(folder))


def bits(value: object) -> object:
    """Return the IEEE 754 bits of a float or of each float of a tuple."""
    if isinstance(value, tuple):
        return tuple(bits(item) for item in value)
    return struct.pack("<d", value)


def raised(function: Callable[..., object], *arguments: object) -> type[BaseException]:
    """Return the class of the exception that a call raises."""
    with pytest.raises(Exception) as info:  # noqa: PT011 - the class is the result
        function(*arguments)
    return info.type


def names() -> list[str]:
    """Return the f64 and f32 names of the functions of CALLS."""
    return [name + suffix for name in CALLS for suffix in ("", "_f32")]


def test_all_functions_present(native: ModuleType) -> None:
    """Given the ctypes layer and the pyo3 module, when the names are compared, then each.

    function of CALLS exists in both, in the f64 and the f32 form.
    """
    for name in names():
        require(hasattr(dynamics, name), f"ctypes {name}")
        require(callable(getattr(native, name, None)), f"pyo3 {name}")


def test_signatures_equal(native: ModuleType) -> None:
    """Given each function, when inspect.signature is compared, then names, order and defaults.

    are equal.
    """
    for name in names():
        ctypes_parameters = inspect.signature(getattr(dynamics, name)).parameters
        pyo3_parameters = inspect.signature(getattr(native, name)).parameters
        require(
            [(p.name, p.default) for p in ctypes_parameters.values()]
            == [(p.name, p.default) for p in pyo3_parameters.values()],
            f"signature of {name}",
        )


def test_result_bits_equal(native: ModuleType) -> None:
    """Given the f64 and f32 forms, when called with the same inputs, then the bits are equal."""
    for name in names():
        arguments = CALLS[name.removesuffix("_f32")]
        expected = bits(getattr(dynamics, name)(*arguments))
        require(bits(getattr(native, name)(*arguments)) == expected, f"bits of {name}")


def test_buffer_inputs(native: ModuleType) -> None:
    """Given array.array, memoryview and non-contiguous buffers, when passed as slices, then.

    the results equal the ctypes results for the same values.
    """
    values = [3.0, 4.0, 1.5, 2.0]
    expected = bits(dynamics.srss(values))
    expected32 = bits(dynamics.srss_f32(values))
    doubles = array.array("d", values)
    require(bits(native.srss(doubles)) == expected, "array d")
    require(bits(native.srss(memoryview(doubles.tobytes()).cast("d"))) == expected, "bytes")
    require(bits(native.srss_f32(array.array("f", values))) == expected32, "array f")
    spread = array.array("d", [v for value in values for v in (value, -9.0)])
    require(bits(native.srss(memoryview(spread)[::2])) == expected, "non-contiguous")
    require(bits(native.srss(array.array("f", values))) == expected, "f to f64 as ctypes")


def test_wrong_buffers_raise_ctypes_classes(native: ModuleType) -> None:
    """Given an empty, wrong-format or short buffer, when passed, then the class equals ctypes."""
    cases: list[tuple[str, tuple[object, ...]]] = [
        ("srss", (array.array("d"),)),
        ("srss_f32", (array.array("f"),)),
        ("srss", (array.array("u", "ab"),)),
        ("cqc", (array.array("d", [1.0, 2.0]), array.array("d", [1.0]), 0.05)),
        ("participation", (array.array("d", [2.0, 0.0, 0.0]), 2, [0.5, 0.5], [1.0, 1.0])),
        ("participation", ([2.0, 0.0, 0.0, 1.0], 2, array.array("d", [0.5]), [1.0, 1.0])),
        ("participation", ([2.0, 0.0, 0.0, 1.0], -1, [0.5, 0.5], [1.0, 1.0])),
        ("zeta_from_decay", (1.0, 0.4, 1 << 32)),
        ("piecewise_peak", (SYS, 0.01, array.array("d"))),
        ("free_response", (dynamics.Sdof(omega=-1.0, zeta=0.05), 0.0, 0.0, 0.0)),
    ]
    for name, arguments in cases:
        expected = raised(getattr(dynamics, name), *arguments)
        require(raised(getattr(native, name), *arguments) is not None, name)
        found = raised(getattr(native, name), *arguments)
        require(found.__name__ == expected.__name__, f"{name}: {found} is not {expected}")
        require(issubclass(found, expected.__mro__[1]), f"{name}: base of {found}")


def test_no_unsafe_and_no_numpy() -> None:
    """Given python/pyo3/src and its manifest, when searched, then no unsafe and no numpy."""
    for path in sorted((ROOT / "python" / "pyo3" / "src").rglob("*.rs")):
        require("unsafe" not in path.read_text(encoding="utf-8"), f"unsafe in {path}")
    manifest = (ROOT / "python" / "pyo3" / "Cargo.toml").read_text(encoding="utf-8")
    require("numpy" not in manifest, "numpy dependency")


def test_two_threads(native: ModuleType) -> None:
    """Given a pure-math function, when two threads run it at once, then the results equal the.

    single-thread results.
    """
    responses = array.array("d", [1.0 / (1 + k) for k in range(400)])
    omega = array.array("d", [1.0 + k for k in range(400)])
    single = bits(native.cqc(responses, omega, 0.05))
    results: list[object] = []

    def work() -> None:
        results.extend(bits(native.cqc(responses, omega, 0.05)) for _ in range(20))

    threads = [threading.Thread(target=work) for _ in range(2)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join(timeout=50)
    require(results == [single] * 40, "two-thread results")
