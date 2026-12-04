# Copyright (C) 2026 Kevin J. Rice

from collections.abc import MutableSequence, Sequence
from dataclasses import dataclass
from typing import TypeAlias

from ._errors import DynamicsError as DynamicsError
from ._errors import ErrorKind as ErrorKind
from ._native import LibraryNotFoundError as LibraryNotFoundError

_In: TypeAlias = Sequence[float]
_Out: TypeAlias = MutableSequence[float]

@dataclass(frozen=True)
class Sdof:
    omega: float
    zeta: float

@dataclass(frozen=True)
class MdofMatrices:
    m: _In
    c: _In
    k: _In

@dataclass(frozen=True)
class ModalBasis:
    omega2: _In
    phi: _In
    n: int
    gamma: _In

__version__: str

def participation(m: _In, n: int, phi: _In, iota: _In) -> tuple[float, float]: ...

participation_f32 = participation

def srss(r: _In) -> float: ...

srss_f32 = srss

def cqc_correlation(beta: float, zeta: float) -> float: ...

cqc_correlation_f32 = cqc_correlation

def cqc(r: _In, omega: _In, zeta: float) -> float: ...

cqc_f32 = cqc

def modal_time_history(
    basis: ModalBasis,
    zeta: float,
    ag: _In,
    dt: float,
    dof: int,
    work: _Out,
    out: _Out,
) -> None: ...

modal_time_history_f32 = modal_time_history

def modal_force_frf(
    omega2: _In,
    phi: _In,
    n: int,
    zeta: float,
    force: _In,
    w: float,
    out: _Out,
) -> None: ...

modal_force_frf_f32 = modal_force_frf

def modal_ground_frf(basis: ModalBasis, zeta: float, w: float, out: _Out) -> None: ...

modal_ground_frf_f32 = modal_ground_frf

def response_spectrum(
    ag: _In,
    dt: float,
    zeta: float,
    periods: _In,
    out: _Out,
) -> None: ...

response_spectrum_f32 = response_spectrum

def response_spectrum_total(
    ag: _In,
    dt: float,
    zeta: float,
    periods: _In,
    work: _Out,
    out: _Out,
) -> None: ...

response_spectrum_total_f32 = response_spectrum_total

def constant_ductility_spectrum(
    ag: _In,
    dt: float,
    zeta: float,
    mu: float,
    hardening: float,
    periods: _In,
    work: _Out,
    out: _Out,
) -> None: ...

constant_ductility_spectrum_f32 = constant_ductility_spectrum

def step_response(sys: Sdof, t: float) -> tuple[float, float]: ...

step_response_f32 = step_response

def rectangular_pulse_response(sys: Sdof, td: float, t: float) -> tuple[float, float]: ...

rectangular_pulse_response_f32 = rectangular_pulse_response

def ramp_step_response(sys: Sdof, tr: float, t: float) -> tuple[float, float]: ...

ramp_step_response_f32 = ramp_step_response

def half_sine_pulse_response(sys: Sdof, td: float, t: float) -> tuple[float, float]: ...

half_sine_pulse_response_f32 = half_sine_pulse_response

def triangular_pulse_response(sys: Sdof, td: float, t: float) -> tuple[float, float]: ...

triangular_pulse_response_f32 = triangular_pulse_response

def ductility_demand(
    sys: Sdof,
    yield_force: float,
    hardening: float,
    dt: float,
    ag: _In,
    work: _Out,
) -> float: ...

ductility_demand_f32 = ductility_demand

def yield_strength_for_ductility(
    sys: Sdof,
    mu: float,
    hardening: float,
    dt: float,
    ag: _In,
    work: _Out,
) -> float: ...

yield_strength_for_ductility_f32 = yield_strength_for_ductility
