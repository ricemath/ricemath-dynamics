# Copyright (C) 2026 Kevin J. Rice
"""Uncertain numbers in the plain functions: a small test class stands in for the real type."""

import math
import sys
import warnings

import pytest

import pyrmathdynamics as d


class U:
    """A linear uncertain number: nominal plus a sum of independent unit noises."""

    def __init__(self, nominal, terms):
        self.nominal, self.terms = float(nominal), dict(terms)

    @classmethod
    def new(cls, nominal, std_dev, tag):
        return cls(nominal, {tag: std_dev})

    @property
    def std_dev(self):
        return math.sqrt(sum(v * v for v in self.terms.values()))

    def covariance(self, other):
        return sum(v * other.terms.get(k, 0.0) for k, v in self.terms.items())

    def _lift(self, o):
        return o if isinstance(o, U) else U(o, {})

    def __add__(self, o):
        o = self._lift(o)
        keys = self.terms.keys() | o.terms.keys()
        return U(
            self.nominal + o.nominal,
            {k: self.terms.get(k, 0) + o.terms.get(k, 0) for k in keys},
        )

    __radd__ = __add__

    def __neg__(self):
        return U(-self.nominal, {k: -v for k, v in self.terms.items()})

    def __sub__(self, o):
        return self + (-self._lift(o))

    def __rsub__(self, o):
        return self._lift(o) - self

    def __mul__(self, c):
        return U(self.nominal * c, {k: v * c for k, v in self.terms.items()})

    __rmul__ = __mul__


def test_plain_call_unchanged_and_no_uncertainty_import():
    assert "pyrmathuncertain" not in sys.modules
    value = d.rayleigh_ratio(0.5, 0.002, 10.0)
    assert type(value) is float
    assert value == pytest.approx(0.035)


def test_uncertain_value_has_plain_bits_and_gradient():
    plain = d.rayleigh_ratio(0.5, 0.002, 10.0)
    a0, a1, w = U.new(0.5, 0.01, "a0"), U.new(0.002, 0.0001, "a1"), U.new(10.0, 0.1, "w")
    r = d.rayleigh_ratio(a0, a1, w)
    assert r.nominal == plain
    g = (0.05, 5.0, -0.0015)
    expected = math.sqrt(sum((gi * s) ** 2 for gi, s in zip(g, (0.01, 0.0001, 0.1), strict=True)))
    assert r.std_dev == pytest.approx(expected, rel=1e-12)


def test_mixed_plain_and_exact_uncertain_input():
    r = d.rayleigh_ratio(0.5, U.new(0.002, 0.0, "a1"), 10.0)
    assert r.std_dev == 0.0
    assert r.nominal == d.rayleigh_ratio(0.5, 0.002, 10.0)


def test_same_input_in_two_calls_keeps_the_correlation():
    z = U.new(0.05, 0.01, "z")
    a = d.resonance_peak(z).amplification
    b = d.resonance_peak(z).amplification
    assert (a - b).std_dev == pytest.approx(0.0, abs=1e-12)
    other = d.resonance_peak(U.new(0.05, 0.01, "z2")).amplification
    assert (a - other).std_dev > 0.0


def test_multi_field_result_and_sdof_input():
    sdof = d.Sdof(U.new(6.0, 0.01, "w"), U.new(0.05, 0.002, "z"))
    r = d.step_response(sdof, 0.3)
    assert r.u.std_dev > 0.0
    assert r.v.std_dev > 0.0
    assert r.unavailable == {}
    plain = d.step_response(d.Sdof(6.0, 0.05), 0.3)
    assert tuple(f.nominal for f in r) == plain


def test_near_limit_warns_with_the_input_name():
    with pytest.warns(d.NearLimitWarning, match="zeta"):
        r = d.resonance_peak(U.new(0.01, 0.006, "z"))
    assert r.amplification.nominal > 0.0


def test_error_names_the_input():
    with pytest.raises(d.BadStdDevError) as info:
        d.rayleigh_ratio(U(0.5, {"a": float("nan")}), 0.002, 10.0)
    assert info.value.name == "a0"
    with pytest.raises(d.InvalidInputError) as info:
        d.rayleigh_ratio(U.new(0.5, 0.01, "a"), 0.002, -1.0)
    assert info.value.name == "omega"


def test_nothing_is_warned_for_a_plain_call():
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        d.resonance_peak(0.05)
