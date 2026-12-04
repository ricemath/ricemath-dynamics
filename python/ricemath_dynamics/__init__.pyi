# Copyright (C) 2026 Kevin J. Rice
from collections.abc import MutableSequence, Sequence
from dataclasses import dataclass
from typing import TypeAlias

from ._errors import DynamicsError as DynamicsError
from ._errors import ErrorKind as ErrorKind
from ._native import LibraryNotFoundError as LibraryNotFoundError

_F: TypeAlias = float
_I: TypeAlias = Sequence[_F]
_O: TypeAlias = MutableSequence[_F]

class InvalidInputError(DynamicsError, ValueError): ...
class UnstableError(DynamicsError, ArithmeticError): ...
class NotPositiveDefiniteError(DynamicsError, ArithmeticError): ...
class NotConvergedError(DynamicsError, ArithmeticError): ...
class NullPointerError(DynamicsError, ValueError): ...
class PanicError(DynamicsError, ArithmeticError): ...
class UnknownError(DynamicsError, ArithmeticError): ...

@dataclass(frozen=True)
class Sdof:
    omega: _F
    zeta: _F

@dataclass(frozen=True)
class MdofMatrices:
    m: _I
    c: _I
    k: _I

@dataclass(frozen=True)
class ModalBasis:
    omega2: _I
    phi: _I
    n: int
    gamma: _I

__all__ = [
    "DynamicsError",
    "ErrorKind",
    "LibraryNotFoundError",
    "MdofMatrices",
    "ModalBasis",
    "Sdof",
    "__version__",
]
__version__: str

def participation(m: _I, n: int, phi: _I, iota: _I) -> tuple[_F, _F]: ...
def srss(r: _I) -> _F: ...
def cqc_correlation(beta: _F, zeta: _F) -> _F: ...
def cqc(r: _I, omega: _I, zeta: _F) -> _F: ...
def modal_time_history(
    basis: ModalBasis,
    zeta: _F,
    ag: _I,
    dt: _F,
    dof: int,
    work: _O,
    out: _O,
) -> None: ...
def modal_force_frf(omega2: _I, phi: _I, n: int, zeta: _F, force: _I, w: _F, out: _O) -> None: ...
def modal_ground_frf(basis: ModalBasis, zeta: _F, w: _F, out: _O) -> None: ...
def response_spectrum(ag: _I, dt: _F, zeta: _F, periods: _I, out: _O) -> None: ...
def response_spectrum_total(ag: _I, dt: _F, zeta: _F, periods: _I, work: _O, out: _O) -> None: ...
def constant_ductility_spectrum(
    ag: _I,
    dt: _F,
    zeta: _F,
    mu: _F,
    hardening: _F,
    periods: _I,
    work: _O,
    out: _O,
) -> None: ...
def step_response(sys: Sdof, t: _F) -> tuple[_F, _F]: ...
def rectangular_pulse_response(sys: Sdof, td: _F, t: _F) -> tuple[_F, _F]: ...
def ramp_step_response(sys: Sdof, tr: _F, t: _F) -> tuple[_F, _F]: ...
def half_sine_pulse_response(sys: Sdof, td: _F, t: _F) -> tuple[_F, _F]: ...
def triangular_pulse_response(sys: Sdof, td: _F, t: _F) -> tuple[_F, _F]: ...
def ductility_demand(sys: Sdof, yield_force: _F, hardening: _F, dt: _F, ag: _I, work: _O) -> _F: ...
def yield_strength_for_ductility(
    sys: Sdof,
    mu: _F,
    hardening: _F,
    dt: _F,
    ag: _I,
    work: _O,
) -> _F: ...

participation_f32 = participation
srss_f32 = srss
cqc_correlation_f32 = cqc_correlation
cqc_f32 = cqc
modal_time_history_f32 = modal_time_history
modal_force_frf_f32 = modal_force_frf
modal_ground_frf_f32 = modal_ground_frf
response_spectrum_f32 = response_spectrum
response_spectrum_total_f32 = response_spectrum_total
constant_ductility_spectrum_f32 = constant_ductility_spectrum
step_response_f32 = step_response
rectangular_pulse_response_f32 = rectangular_pulse_response
ramp_step_response_f32 = ramp_step_response
half_sine_pulse_response_f32 = half_sine_pulse_response
triangular_pulse_response_f32 = triangular_pulse_response
ductility_demand_f32 = ductility_demand
yield_strength_for_ductility_f32 = yield_strength_for_ductility
