# Copyright (C) 2026 Kevin J. Rice
"""Private ctypes ABI declarations; no shared mutable call storage."""

import ctypes as ct
import importlib.util
import os
import sys
from enum import IntEnum
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The requested or repository native library could not be loaded."""


class Detail(ct.Structure):
    """The C diagnostic record: presence bits, numeric fields and two text fields."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


SYSTEMS = tuple(
    type("System", (ct.Structure,), {"_fields_": [("omega", t), ("zeta", t)]})
    for t in (ct.c_double, ct.c_float)
)
# C export order, paired precisions; r=real, s=system, p=input, o=output, n=size, i=u32.
DECLARATIONS = """
newmark s:sys r:gamma r:beta r:dt p:p n:n p:init o:out
central_difference s:sys r:dt p:p n:n p:init o:out
piecewise_exact s:sys r:dt p:p n:n p:init o:out
piecewise_peak s:sys r:dt p:p n:n o:out
response_spectrum p:ag n:ag_len r:dt r:zeta p:periods n:periods_len o:out
modes p:k p:m n:n o:omega2 o:phi o:work
participation p:m n:n p:phi p:iota o:out
srss p:r n:n o:out
cqc p:r n:r_len p:omega n:omega_len r:zeta o:out
sdof_new r:omega r:zeta s:out
sdof_from_period r:period r:zeta s:out
sdof_from_mass_stiffness r:m r:k r:c s:out
harmonic_response r:zeta r:r o:out
resonance_peak r:zeta o:out
rayleigh_coefficients r:omega_i r:omega_j r:zeta_i r:zeta_j o:out
rayleigh_ratio r:a0 r:a1 r:omega o:out
zeta_from_decay r:u_first r:u_last i:cycles o:out
zeta_from_half_power r:f1 r:f2 o:out
cqc_correlation r:beta r:zeta o:out
sdof_period s:sys o:out
sdof_damped_omega s:sys o:out
free_response s:sys r:u0 r:v0 r:t o:out
step_response s:sys r:t o:out
rectangular_pulse_response s:sys r:td r:t o:out
ramp_step_response s:sys r:tr r:t o:out
rayleigh_damping_matrix r:a0 r:a1 p:m p:k n:n o:c
modal_damping_matrix p:m p:phi p:omega2 p:zeta n:n o:work o:c
modal_damping_ratios p:c p:phi p:omega2 n:n o:zeta
newmark_bilinear s:sys r:yield_force r:hardening r:dt p:p n:samples o:out
newmark_mdof p:m p:c p:k n:n r:dt p:p n:p_len p:u0 p:v0 o:work o:out
energy_history s:sys r:dt p:ag n:samples o:out
input_energy_spectrum p:ag n:samples r:dt r:zeta p:periods n:periods_len o:out
modal_time_history p:omega2 p:phi n:n p:gamma r:zeta p:ag n:samples r:dt n:dof o:work o:out
modal_force_frf p:omega2 p:phi n:n r:zeta p:force r:w o:out
modal_ground_frf p:omega2 p:phi n:n p:gamma r:zeta r:w o:out
response_spectrum_total p:ag n:samples r:dt r:zeta p:periods n:periods_len o:work o:out
ductility_demand s:sys r:yield_force r:hardening r:dt p:ag n:samples o:work o:out
yield_strength_for_ductility s:sys r:mu r:hardening r:dt p:ag n:samples o:work o:out
constant_ductility_spectrum p:ag n:samples r:dt r:zeta r:mu r:hardening\
 p:periods n:periods_len o:work o:out
half_sine_pulse_response s:sys r:td r:t o:out
triangular_pulse_response s:sys r:td r:t o:out
"""
PROTOTYPES = {}
for declaration in DECLARATIONS.splitlines():
    if not declaration:
        continue
    name, *params = declaration.split()
    for precision, scalar in enumerate((ct.c_double, ct.c_float)):
        kinds = {
            "r": scalar,
            "s": ct.POINTER(SYSTEMS[precision]),
            "p": ct.POINTER(scalar),
            "o": ct.POINTER(scalar),
            "n": ct.c_size_t,
            "i": ct.c_uint32,
        }
        key = name + ("_f32" if precision else "")
        PROTOTYPES[key] = (
            ct.c_int32,
            [kinds[p[0]] for p in params] + [ct.POINTER(Detail)],
        )
for name in ("modes_work_len", "newmark_mdof_work_len"):
    PROTOTYPES[name] = (ct.c_size_t, [ct.c_size_t])
PROTOTYPES.update(
    error_kind=(ct.c_int32, [ct.c_int32]),
    error_kind_name=(ct.c_char_p, [ct.c_int32]),
    version=(ct.c_char_p, []),
)


def load() -> ct.CDLL:
    """Load the environment path, else `_lib/`, else the repository library, else the module file.

    The last place is the file of the pyo3 module (found without an import): the source package
    builds it with the exported C functions inside, and has no `_lib/`.

    An explicit `RICEMATH_DYNAMICS_LIB` is the only candidate when it is set.
    """
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    filename = ("" if sys.platform == "win32" else "lib") + "ricemath_dynamics_capi" + suffix
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    fallback = here.parent.parent / "target" / "release" / filename
    requested = os.environ.get("RICEMATH_DYNAMICS_LIB")
    spec = importlib.util.find_spec(f"{__package__}._native_pyo3") if __package__ else None
    module_file = Path(spec.origin).resolve() if spec and spec.origin else None
    if requested:
        candidates = [Path(requested).resolve()]
    else:
        candidates = [path for path in (bundled, fallback) if path.is_file()]
        if not candidates and module_file is not None:
            candidates = [module_file]
        candidates = candidates or [fallback]
    errors = []
    for candidate in candidates:
        try:
            library = ct.CDLL(str(candidate))
            break
        except OSError as error:
            errors.append(f"{candidate}: {error}")
    else:
        message = (
            f"RICEMATH_DYNAMICS_LIB={requested!r}; wheel library: {bundled}; "
            f"repository library: {fallback}; pyo3 module file: {module_file}: {'; '.join(errors)}"
        )
        raise LibraryNotFoundError(message)
    for name, (result, arguments) in PROTOTYPES.items():
        function = getattr(library, "rm_dynamics_" + name)
        function.restype, function.argtypes = result, arguments
    return library


LIB = load()


class ErrorKind(IntEnum):
    """The status kinds of the C library; the value is the low byte of a status."""

    OK = 0
    INVALID_INPUT = 1
    UNSTABLE = 2
    NOT_POSITIVE_DEFINITE = 3
    NOT_CONVERGED = 4
    NULL_POINTER = 5
    PANIC = 6
    UNKNOWN_ERROR = 7


class DynamicsError(Exception):
    """A native failure with copied, call-local diagnostic fields."""

    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None

    def __init__(self, status: int | str, detail: Detail | None = None) -> None:
        """Copy only numeric fields whose presence bits are set.

        The pyo3 module calls the class with the message only and then sets the fields itself.
        """
        if detail is None:
            super().__init__(status)
            return
        status = int(status)
        self.status, self.kind = status, status & 255
        self.kind_name = LIB.rm_dynamics_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, field in enumerate(
            ("expected", "found", "index", "expected_value", "found_value"),
        ):
            if detail.set & (1 << bit):
                setattr(self, field, getattr(detail, field))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


_ERROR_CLASSES = (
    (ErrorKind.INVALID_INPUT, "InvalidInputError", ValueError),
    (ErrorKind.UNSTABLE, "UnstableError", ArithmeticError),
    (ErrorKind.NOT_POSITIVE_DEFINITE, "NotPositiveDefiniteError", ArithmeticError),
    (ErrorKind.NOT_CONVERGED, "NotConvergedError", ArithmeticError),
    (ErrorKind.NULL_POINTER, "NullPointerError", ValueError),
    (ErrorKind.PANIC, "PanicError", ArithmeticError),
    (ErrorKind.UNKNOWN_ERROR, "UnknownError", ArithmeticError),
)
ERRORS = {}
for kind, name, base in _ERROR_CLASSES:
    ERRORS[kind] = type(
        name,
        (DynamicsError, base),
        {"__module__": "pyrmathdynamics", "__doc__": f"Native {name} failure."},
    )
globals().update({error.__name__: error for error in ERRORS.values()})


def check(code: int, detail: Detail) -> None:
    """Raise the native kind's exception with this call's detail."""
    if code & 255 != ErrorKind.OK or code >> 8:
        raise ERRORS.get(code & 255, ERRORS[ErrorKind.UNKNOWN_ERROR])(code, detail)
