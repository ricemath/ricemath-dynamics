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
