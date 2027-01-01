# Copyright (C) 2026 Kevin J. Rice
"""Given indexed number forms, when called, then dispatch without silent integer loss."""

from fractions import Fraction

import pyrmathdynamics as dynamics
import pytest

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
    import subprocess
    import sys

    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathdynamics; import sys; print('numpy' in sys.modules)"],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    require(result.stdout == "False\n", "numpy was imported")
