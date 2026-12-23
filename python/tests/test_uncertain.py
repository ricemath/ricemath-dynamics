# Copyright (C) 2026 Kevin J. Rice
"""Uncertain numbers in the plain functions: a small test class stands in for the real type."""

from __future__ import annotations

import math
import sys
import warnings
from pathlib import Path
from typing import Any

import pyrmathdynamics
import pytest

from .test_replay import require

d: Any = pyrmathdynamics

REFERENCE = Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"


class U:
    """A linear uncertain number: a nominal value plus independent noise terms by tag."""

    def __init__(self, nominal: float, terms: dict[str, float]) -> None:
        """Keep the nominal value and the noise terms."""
        self.nominal, self.terms = float(nominal), dict(terms)

    @classmethod
    def new(cls, nominal: float, std_dev: float, tag: str) -> U:
        """Make a number with one noise term."""
        return cls(nominal, {tag: std_dev})

    @property
    def std_dev(self) -> float:
        """Return the standard deviation."""
        return math.sqrt(sum(v * v for v in self.terms.values()))

    def covariance(self, other: U) -> float:
        """Return the covariance with another number."""
        return sum(v * other.terms.get(k, 0.0) for k, v in self.terms.items())

    def __add__(self, other: U | float) -> U:
        """Add a number or another uncertain number."""
        o = other if isinstance(other, U) else U(other, {})
        keys = self.terms.keys() | o.terms.keys()
        terms = {k: self.terms.get(k, 0.0) + o.terms.get(k, 0.0) for k in keys}
        return U(self.nominal + o.nominal, terms)

    __radd__ = __add__

    def __neg__(self) -> U:
        """Negate."""
        return U(-self.nominal, {k: -v for k, v in self.terms.items()})

    def __sub__(self, other: U | float) -> U:
        """Subtract."""
        return self + (-other if isinstance(other, U) else U(-other, {}))

    def __mul__(self, c: float) -> U:
        """Scale by a number."""
        return U(self.nominal * c, {k: v * c for k, v in self.terms.items()})

    __rmul__ = __mul__


def test_plain_call_unchanged_and_no_uncertainty_import() -> None:
    """Plain numbers give a float and no uncertainty package is imported."""
    require("pyrmathuncertain" not in sys.modules, "'pyrmathuncertain' not in sys.modules")
    value = d.rayleigh_ratio(0.5, 0.002, 10.0)
    require(type(value) is float, "type(value) is float")
    require(value == pytest.approx(0.035), "value == pytest.approx(0.035)")


def test_uncertain_value_has_plain_bits_and_gradient() -> None:
    """The value keeps the plain bits and the std_dev follows the variance formula."""
    plain = d.rayleigh_ratio(0.5, 0.002, 10.0)
    a0, a1, w = U.new(0.5, 0.01, "a0"), U.new(0.002, 0.0001, "a1"), U.new(10.0, 0.1, "w")
    r = d.rayleigh_ratio(a0, a1, w)
    require(r.nominal == plain, "r.nominal == plain")
    g = (0.05, 5.0, -0.0015)
    parts = zip(g, (0.01, 0.0001, 0.1), strict=True)
    require(
        r.std_dev == pytest.approx(math.sqrt(sum((x * s) ** 2 for x, s in parts)), rel=1e-12),
        "r.std_dev == pytest.approx(math.sqrt(sum((x * s) ** 2 for x,",
    )


def test_mixed_plain_and_exact_uncertain_input() -> None:
    """An exact input gives std_dev 0 and the plain value."""
    r = d.rayleigh_ratio(0.5, U.new(0.002, 0.0, "a1"), 10.0)
    require(r.std_dev == 0.0, "r.std_dev == 0.0")
    require(
        r.nominal == d.rayleigh_ratio(0.5, 0.002, 10.0),
        "r.nominal == d.rayleigh_ratio(0.5, 0.002, 10.0)",
    )


def test_same_input_in_two_calls_keeps_the_correlation() -> None:
    """The difference of two results of one input is exact; of two inputs it is not."""
    z = U.new(0.05, 0.01, "z")
    a = d.resonance_peak(z).amplification
    b = d.resonance_peak(z).amplification
    require(
        (a - b).std_dev == pytest.approx(0.0, abs=1e-12),
        "(a - b).std_dev == pytest.approx(0.0, abs=1e-12)",
    )
    other = d.resonance_peak(U.new(0.05, 0.01, "z2")).amplification
    require((a - other).std_dev > 0.0, "(a - other).std_dev > 0.0")


def test_multi_field_result_and_sdof_input() -> None:
    """A system with uncertain fields gives an uncertain value in each field."""
    sdof = d.Sdof(U.new(6.0, 0.01, "w"), U.new(0.05, 0.002, "z"))
    r = d.step_response(sdof, 0.3)
    require(r.u.std_dev > 0.0, "r.u.std_dev > 0.0")
    require(r.v.std_dev > 0.0, "r.v.std_dev > 0.0")
    require(r.unavailable == {}, "r.unavailable == {}")
    plain = d.step_response(d.Sdof(6.0, 0.05), 0.3)
    require(tuple(f.nominal for f in r) == plain, "tuple(f.nominal for f in r) == plain")


def test_near_limit_warns_with_the_input_name() -> None:
    """Near an input limit the full result comes with a NearLimitWarning."""
    with pytest.warns(d.NearLimitWarning, match="zeta"):
        r = d.resonance_peak(U.new(0.01, 0.006, "z"))
    require(r.amplification.nominal > 0.0, "r.amplification.nominal > 0.0")


def test_error_names_the_input() -> None:
    """A bad std_dev and a bad nominal value raise an error that names the input."""
    with pytest.raises(d.BadStdDevError) as bad:
        d.rayleigh_ratio(U(0.5, {"a": float("nan")}), 0.002, 10.0)
    require(bad.value.name == "a0", "bad.value.name == 'a0'")
    with pytest.raises(d.InvalidInputError) as invalid:
        d.rayleigh_ratio(U.new(0.5, 0.01, "a"), 0.002, -1.0)
    require(invalid.value.name == "omega", "invalid.value.name == 'omega'")


def test_nothing_is_warned_for_a_plain_call() -> None:
    """A plain call gives no warning."""
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        d.resonance_peak(0.05)


def test_reference_rows_value_and_std_dev() -> None:
    """Value and std_dev of each reference row match the mpmath gradient."""
    rows = [
        line.split("\t")
        for line in REFERENCE.read_text().splitlines()
        if line and not line.startswith("#")
    ]
    checked = 0
    for name, index, inputs, value, gradient in rows:
        function = getattr(d, name.removesuffix("_3"), None)
        if function is None or name.startswith("sdof"):
            continue
        x = [float(v) for v in inputs.split(",")]
        g = [float(v) for v in gradient.split(",")]
        tags = [U.new(v, 1e-6 * max(abs(v), 1.0), f"t{i}") for i, v in enumerate(x)]
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            result = function(*tags, 3) if name == "zeta_from_decay_3" else function(*tags)
        field = result if not hasattr(result, "unavailable") else result[int(index)]
        expected = math.sqrt(sum((gi * t.std_dev) ** 2 for gi, t in zip(g, tags, strict=True)))
        require(
            field.nominal == pytest.approx(float(value), rel=1e-9),
            "field.nominal == pytest.approx(float(value), rel=1e-9)",
        )
        require(
            field.std_dev == pytest.approx(expected, rel=1e-6),
            "field.std_dev == pytest.approx(expected, rel=1e-6)",
        )
        checked += 1
    require(checked, "no reference row checked")
