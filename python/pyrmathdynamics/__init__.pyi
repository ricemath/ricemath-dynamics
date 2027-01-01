# Copyright (C) 2026 Kevin J. Rice
from collections.abc import MutableSequence, Sequence
from dataclasses import dataclass
from fractions import Fraction
from typing import Protocol, SupportsFloat, TypeAlias, overload

from ._native import DynamicsError as DynamicsError
from ._native import ErrorKind as ErrorKind
from ._native import LibraryNotFoundError as LibraryNotFoundError

_F: TypeAlias = float | SupportsFloat
_I: TypeAlias = Sequence[_F]
_O: TypeAlias = MutableSequence[_F]

BACKEND: str

class Measured(Protocol):
    @property
    def nominal(self) -> _F: ...
    @property
    def std_dev(self) -> _F: ...
    def __sub__(self, other: _F, /) -> Measured: ...
    def __radd__(self, other: _F, /) -> Measured: ...
    def __rmul__(self, other: _F, /) -> Measured: ...

class MeasuredSdof(Protocol):
    @property
    def omega(self) -> _F | Measured: ...
    @property
    def zeta(self) -> _F | Measured: ...

class UncertainResult(tuple[Measured | None, ...]):
    unavailable: dict[str, str]

class NearLimitWarning(UserWarning): ...
class BadStdDevError(DynamicsError, ValueError): ...
class BadCorrelationError(DynamicsError, ValueError): ...
class UnavailableError(DynamicsError, ArithmeticError): ...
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

__version__: str

@overload
def free_response(sys: Sdof, u0: _F, v0: _F, t: _F) -> tuple[_F, _F, _F]: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def free_response(
    sys: MeasuredSdof,
    u0: _F | Measured,
    v0: _F | Measured,
    t: _F | Measured,
) -> UncertainResult: ...
def central_difference(sys: Sdof, dt: _F, p: _I, init: _I, out: _O) -> None: ...
@overload
def rayleigh_coefficients(  # pyright: ignore[reportOverlappingOverload]
    omega_i: _F,
    omega_j: _F,
    zeta_i: _F,
    zeta_j: _F,
) -> tuple[_F, _F]: ...
@overload
def rayleigh_coefficients(
    omega_i: _F | Measured,
    omega_j: _F | Measured,
    zeta_i: _F | Measured,
    zeta_j: _F | Measured,
) -> UncertainResult: ...
@overload
def rayleigh_ratio(a0: _F, a1: _F, omega: _F) -> _F: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def rayleigh_ratio(
    a0: _F | Measured,
    a1: _F | Measured,
    omega: _F | Measured,
) -> Measured: ...
@overload
def zeta_from_decay(u_first: _F, u_last: _F, cycles: int) -> _F: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def zeta_from_decay(
    u_first: _F | Measured,
    u_last: _F | Measured,
    cycles: int,
) -> Measured: ...
@overload
def zeta_from_half_power(f1: _F, f2: _F) -> _F: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def zeta_from_half_power(f1: _F | Measured, f2: _F | Measured) -> Measured: ...
def rayleigh_damping_matrix(a0: _F, a1: _F, m: _I, k: _I, n: int, c: _O) -> None: ...
def modal_damping_matrix(
    m: _I,
    phi: _I,
    omega2: _I,
    zeta: _I,
    n: int,
    work: _O,
    c: _O,
) -> None: ...
def modal_damping_ratios(c: _I, phi: _I, omega2: _I, n: int, zeta: _O) -> None: ...
@overload
def harmonic_response(zeta: _F, r: _F) -> tuple[_F, _F, _F, _F, _F]: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def harmonic_response(zeta: _F | Measured, r: _F | Measured) -> UncertainResult: ...
@overload
def resonance_peak(zeta: _F) -> tuple[_F, _F]: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def resonance_peak(zeta: _F | Measured) -> UncertainResult: ...
def modes_work_len(n: int) -> int: ...
def modes(k: _I, m: _I, n: int, omega2: _O, phi: _O, work: _O) -> None: ...
def newmark(
    sys: Sdof,
    gamma: _F,
    beta: _F,
    dt: _F,
    p: _I,
    init: _I,
    out: _O,
) -> None: ...
def newmark_bilinear(
    sys: Sdof,
    yield_force: _F,
    hardening: _F,
    dt: _F,
    p: _I,
    out: _O,
) -> None: ...
def newmark_mdof_work_len(n: int) -> int: ...
def newmark_mdof(
    matrices: MdofMatrices,
    n: int,
    dt: _F,
    p: _I,
    init: Sequence[_I],
    work: _O,
    out: _O,
) -> None: ...
def piecewise_exact(sys: Sdof, dt: _F, p: _I, init: _I, out: _O) -> None: ...
def piecewise_peak(sys: Sdof, dt: _F, p: _I) -> _F: ...
def energy_history(sys: Sdof, dt: _F, ag: _I, out: _O) -> None: ...
def input_energy_spectrum(ag: _I, dt: _F, zeta: _F, periods: _I, out: _O) -> None: ...
def participation(m: _I, n: int, phi: _I, iota: _I) -> tuple[_F, _F]: ...
def srss(r: _I) -> _F: ...
@overload
def cqc_correlation(beta: _F, zeta: _F) -> _F: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def cqc_correlation(beta: _F | Measured, zeta: _F | Measured) -> Measured: ...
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
def modal_force_frf(
    omega2: _I,
    phi: _I,
    n: int,
    zeta: _F,
    force: _I,
    w: _F,
    out: _O,
) -> None: ...
def modal_ground_frf(basis: ModalBasis, zeta: _F, w: _F, out: _O) -> None: ...
def response_spectrum(ag: _I, dt: _F, zeta: _F, periods: _I, out: _O) -> None: ...
def response_spectrum_total(
    ag: _I,
    dt: _F,
    zeta: _F,
    periods: _I,
    work: _O,
    out: _O,
) -> None: ...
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
@overload
def step_response(sys: Sdof, t: _F) -> tuple[_F, _F]: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def step_response(sys: MeasuredSdof, t: _F | Measured) -> UncertainResult: ...
@overload
def rectangular_pulse_response(sys: Sdof, td: _F, t: _F) -> tuple[_F, _F]: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def rectangular_pulse_response(
    sys: MeasuredSdof,
    td: _F | Measured,
    t: _F | Measured,
) -> UncertainResult: ...
@overload
def ramp_step_response(sys: Sdof, tr: _F, t: _F) -> tuple[_F, _F]: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def ramp_step_response(
    sys: MeasuredSdof,
    tr: _F | Measured,
    t: _F | Measured,
) -> UncertainResult: ...
@overload
def half_sine_pulse_response(sys: Sdof, td: _F, t: _F) -> tuple[_F, _F]: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def half_sine_pulse_response(
    sys: MeasuredSdof,
    td: _F | Measured,
    t: _F | Measured,
) -> UncertainResult: ...
@overload
def triangular_pulse_response(sys: Sdof, td: _F, t: _F) -> tuple[_F, _F]: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def triangular_pulse_response(
    sys: MeasuredSdof,
    td: _F | Measured,
    t: _F | Measured,
) -> UncertainResult: ...
def ductility_demand(
    sys: Sdof,
    yield_force: _F,
    hardening: _F,
    dt: _F,
    ag: _I,
    work: _O,
) -> _F: ...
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

free_response_f32 = free_response
central_difference_f32 = central_difference
rayleigh_coefficients_f32 = rayleigh_coefficients
rayleigh_ratio_f32 = rayleigh_ratio
zeta_from_decay_f32 = zeta_from_decay
zeta_from_half_power_f32 = zeta_from_half_power
rayleigh_damping_matrix_f32 = rayleigh_damping_matrix
modal_damping_matrix_f32 = modal_damping_matrix
modal_damping_ratios_f32 = modal_damping_ratios
harmonic_response_f32 = harmonic_response
resonance_peak_f32 = resonance_peak
modes_work_len_f32 = modes_work_len
modes_f32 = modes
newmark_f32 = newmark
newmark_bilinear_f32 = newmark_bilinear
newmark_mdof_work_len_f32 = newmark_mdof_work_len
newmark_mdof_f32 = newmark_mdof
piecewise_exact_f32 = piecewise_exact
piecewise_peak_f32 = piecewise_peak
energy_history_f32 = energy_history
input_energy_spectrum_f32 = input_energy_spectrum

_Number: TypeAlias = float | int | Fraction | SupportsFloat

def rayleigh_ratio_batch(
    a0: _Number | Sequence[_Number],
    a1: _Number | Sequence[_Number],
    omega: Sequence[_Number],
    out: _O,
) -> None: ...
def rayleigh_ratio_batch_f32(
    a0: _F | Sequence[_F],
    a1: _F | Sequence[_F],
    omega: Sequence[_F],
    out: _O,
) -> None: ...
def cqc_correlation_batch(beta: Sequence[_Number], zeta: Sequence[_Number], out: _O) -> None: ...
def cqc_correlation_batch_f32(beta: Sequence[_F], zeta: Sequence[_F], out: _O) -> None: ...
