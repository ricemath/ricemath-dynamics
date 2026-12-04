# Copyright (C) 2026 Kevin J. Rice
"""Typed public modal, pulse and spectrum bindings."""

from collections.abc import MutableSequence, Sequence
from dataclasses import dataclass

from ._errors import DynamicsError as DynamicsError
from ._errors import ErrorKind as ErrorKind
from ._native import LibraryNotFoundError as LibraryNotFoundError

@dataclass(frozen=True)
class Sdof:
    omega: float
    zeta: float

@dataclass(frozen=True)
class MdofMatrices:
    m: Sequence[float]
    c: Sequence[float]
    k: Sequence[float]

@dataclass(frozen=True)
class ModalBasis:
    omega2: Sequence[float]
    phi: Sequence[float]
    n: int
    gamma: Sequence[float]

__version__: str

def participation(
    m: Sequence[float], n: int, phi: Sequence[float], iota: Sequence[float]
) -> tuple[float, float]: ...
def participation_f32(
    m: Sequence[float], n: int, phi: Sequence[float], iota: Sequence[float]
) -> tuple[float, float]: ...
def srss(r: Sequence[float]) -> float: ...
def srss_f32(r: Sequence[float]) -> float: ...
def cqc_correlation(beta: float, zeta: float) -> float: ...
def cqc_correlation_f32(beta: float, zeta: float) -> float: ...
def cqc(r: Sequence[float], omega: Sequence[float], zeta: float) -> float: ...
def cqc_f32(r: Sequence[float], omega: Sequence[float], zeta: float) -> float: ...
def modal_time_history(
    basis: ModalBasis,
    zeta: float,
    ag: Sequence[float],
    dt: float,
    dof: int,
    work: MutableSequence[float],
    out: MutableSequence[float],
) -> None: ...
def modal_time_history_f32(
    basis: ModalBasis,
    zeta: float,
    ag: Sequence[float],
    dt: float,
    dof: int,
    work: MutableSequence[float],
    out: MutableSequence[float],
) -> None: ...
def modal_force_frf(
    omega2: Sequence[float],
    phi: Sequence[float],
    n: int,
    zeta: float,
    force: Sequence[float],
    w: float,
    out: MutableSequence[float],
) -> None: ...
def modal_force_frf_f32(
    omega2: Sequence[float],
    phi: Sequence[float],
    n: int,
    zeta: float,
    force: Sequence[float],
    w: float,
    out: MutableSequence[float],
) -> None: ...
def modal_ground_frf(
    basis: ModalBasis, zeta: float, w: float, out: MutableSequence[float]
) -> None: ...
def modal_ground_frf_f32(
    basis: ModalBasis, zeta: float, w: float, out: MutableSequence[float]
) -> None: ...
def response_spectrum(
    ag: Sequence[float],
    dt: float,
    zeta: float,
    periods: Sequence[float],
    out: MutableSequence[float],
) -> None: ...
def response_spectrum_f32(
    ag: Sequence[float],
    dt: float,
    zeta: float,
    periods: Sequence[float],
    out: MutableSequence[float],
) -> None: ...
def response_spectrum_total(
    ag: Sequence[float],
    dt: float,
    zeta: float,
    periods: Sequence[float],
    work: MutableSequence[float],
    out: MutableSequence[float],
) -> None: ...
def response_spectrum_total_f32(
    ag: Sequence[float],
    dt: float,
    zeta: float,
    periods: Sequence[float],
    work: MutableSequence[float],
    out: MutableSequence[float],
) -> None: ...
def constant_ductility_spectrum(
    ag: Sequence[float],
    dt: float,
    zeta: float,
    mu: float,
    hardening: float,
    periods: Sequence[float],
    work: MutableSequence[float],
    out: MutableSequence[float],
) -> None: ...
def constant_ductility_spectrum_f32(
    ag: Sequence[float],
    dt: float,
    zeta: float,
    mu: float,
    hardening: float,
    periods: Sequence[float],
    work: MutableSequence[float],
    out: MutableSequence[float],
) -> None: ...
def step_response(sys: Sdof, t: float) -> tuple[float, float]: ...
def step_response_f32(sys: Sdof, t: float) -> tuple[float, float]: ...
def rectangular_pulse_response(sys: Sdof, td: float, t: float) -> tuple[float, float]: ...
def rectangular_pulse_response_f32(sys: Sdof, td: float, t: float) -> tuple[float, float]: ...
def ramp_step_response(sys: Sdof, tr: float, t: float) -> tuple[float, float]: ...
def ramp_step_response_f32(sys: Sdof, tr: float, t: float) -> tuple[float, float]: ...
def half_sine_pulse_response(sys: Sdof, td: float, t: float) -> tuple[float, float]: ...
def half_sine_pulse_response_f32(sys: Sdof, td: float, t: float) -> tuple[float, float]: ...
def triangular_pulse_response(sys: Sdof, td: float, t: float) -> tuple[float, float]: ...
def triangular_pulse_response_f32(sys: Sdof, td: float, t: float) -> tuple[float, float]: ...
def ductility_demand(
    sys: Sdof,
    yield_force: float,
    hardening: float,
    dt: float,
    ag: Sequence[float],
    work: MutableSequence[float],
) -> float: ...
def ductility_demand_f32(
    sys: Sdof,
    yield_force: float,
    hardening: float,
    dt: float,
    ag: Sequence[float],
    work: MutableSequence[float],
) -> float: ...
def yield_strength_for_ductility(
    sys: Sdof,
    mu: float,
    hardening: float,
    dt: float,
    ag: Sequence[float],
    work: MutableSequence[float],
) -> float: ...
def yield_strength_for_ductility_f32(
    sys: Sdof,
    mu: float,
    hardening: float,
    dt: float,
    ag: Sequence[float],
    work: MutableSequence[float],
) -> float: ...
