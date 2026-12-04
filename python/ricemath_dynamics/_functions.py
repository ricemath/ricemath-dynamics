# Copyright (C) 2026 Kevin J. Rice
"""Table-driven wrappers retaining the core parameter names and caller buffers."""

import ctypes as ct
import inspect
from collections.abc import Callable
from dataclasses import make_dataclass

from ._errors import check
from ._native import DECLARATIONS, LIB, SYSTEMS, Detail

Sdof = make_dataclass("Sdof", [("omega", float), ("zeta", float)], frozen=True)
MdofMatrices = make_dataclass("MdofMatrices", [(p, object) for p in ("m", "c", "k")], frozen=True)
ModalBasis = make_dataclass(
    "ModalBasis",
    [(p, object) for p in ("omega2", "phi", "n", "gamma")],
    frozen=True,
)
FUNCTIONS = """
free_response sys u0 v0 t
central_difference sys dt p init out
rayleigh_coefficients omega_i omega_j zeta_i zeta_j
rayleigh_ratio a0 a1 omega
zeta_from_decay u_first u_last cycles
zeta_from_half_power f1 f2
rayleigh_damping_matrix a0 a1 m k n c
modal_damping_matrix m phi omega2 zeta n work c
modal_damping_ratios c phi omega2 n zeta
harmonic_response zeta r
resonance_peak zeta
modes_work_len n
modes k m n omega2 phi work
newmark sys gamma beta dt p init out
newmark_bilinear sys yield_force hardening dt p out
newmark_mdof_work_len n
newmark_mdof matrices n dt p init work out
piecewise_exact sys dt p init out
piecewise_peak sys dt p
energy_history sys dt ag out
input_energy_spectrum ag dt zeta periods out
participation m n phi iota
srss r
cqc_correlation beta zeta
cqc r omega zeta
modal_time_history basis zeta ag dt dof work out
modal_force_frf omega2 phi n zeta force w out
modal_ground_frf basis zeta w out
step_response sys t
rectangular_pulse_response sys td t
ramp_step_response sys tr t
half_sine_pulse_response sys td t
triangular_pulse_response sys td t
response_spectrum ag dt zeta periods out
response_spectrum_total ag dt zeta periods work out
ductility_demand sys yield_force hardening dt ag work
yield_strength_for_ductility sys mu hardening dt ag work
constant_ductility_spectrum ag dt zeta mu hardening periods work out
"""
C_PARAMS = dict(line.split(" ", 1) for line in DECLARATIONS.splitlines() if line)


def buffers(name: str, values: dict) -> dict:
    """Determine safe native buffer extents before crossing the C boundary."""
    n = values.get("n", len(values.get("p", values.get("ag", ()))))
    square = n * n
    history = len(values.get("p", values.get("ag", ())))
    sizes = dict.fromkeys(("m", "c", "k", "phi"), square)
    sizes.update(
        omega2=n,
        zeta=n,
        init=2,
        u0=n,
        v0=n,
        p=history,
        ag=history,
        periods=len(values.get("periods", ())),
        work=square,
    )
    sizes["work"] = {
        "modes": 3 * square,
        "newmark_mdof": LIB.rm_dynamics_newmark_mdof_work_len(n),
    }.get(name, square)
    sizes["out"] = {
        "free_response": 3,
        "harmonic_response": 5,
        "resonance_peak": 2,
        "rayleigh_coefficients": 2,
        "newmark_bilinear": 4 * history,
        "energy_history": 4 * history,
        "input_energy_spectrum": 2 * sizes["periods"],
    }.get(name, 3 * history)
    sizes.update(
        r=len(values.get("r", ())),
        omega=len(values.get("omega", ())),
        iota=n,
        gamma=n,
        force=n,
    )
    if name == "participation":
        sizes["phi"], sizes["out"] = n, 2
    if name in (
        "srss",
        "cqc",
        "cqc_correlation",
        "ductility_demand",
        "yield_strength_for_ductility",
    ):
        sizes["out"] = 1
    if name.endswith("pulse_response") or name in ("step_response", "ramp_step_response"):
        sizes["out"] = 2
    if name in ("modal_force_frf", "modal_ground_frf"):
        sizes["out"] = 2 * n
    if name == "modal_time_history":
        sizes["out"], sizes["work"] = history, 3 * history
    if name in ("response_spectrum", "constant_ductility_spectrum"):
        sizes["out"] = 3 * sizes["periods"]
    if name == "response_spectrum_total":
        sizes["out"] = 2 * sizes["periods"]
        sizes["work"] = 3 * history
    if name in ("ductility_demand", "yield_strength_for_ductility", "constant_ductility_spectrum"):
        sizes["work"] = 4 * history
    return sizes


def expand(values: dict, name: str) -> None:
    """Expand compound core inputs to the flat native arguments."""
    if "matrices" in values:
        values.update((p, getattr(values["matrices"], p)) for p in ("m", "c", "k"))
        values["u0"], values["v0"] = values["init"]
    if "basis" in values:
        values.update((p, getattr(values["basis"], p)) for p in ("omega2", "phi", "n", "gamma"))
    if name == "srss":
        values["n"] = len(values["r"])


def integer(kind: str, field: str, values: dict) -> int:
    """Validate a size or count before entering native code."""
    source = {"periods_len": "periods", "r_len": "r", "omega_len": "omega"}.get(
        field,
        "p" if "p" in values else "ag",
    )
    value = values.get(field, len(values.get(source, ())))
    if (
        not isinstance(value, int)
        or not 0 <= value <= (1 << (32 if kind == "i" else ct.sizeof(ct.c_size_t) * 8)) - 1
    ):
        message = f"{field} must fit its unsigned C integer type"
        raise ValueError(message)
    return value


def invoke(name: str, precision: int, values: dict) -> object:
    """Marshal independently owned buffers and copy successful outputs back."""
    if name.endswith("work_len"):
        return getattr(LIB, "rm_dynamics_" + name)(values["n"])
    values = values.copy()
    expand(values, name)
    sizes = buffers(name, values)
    scalar, system = (ct.c_double, ct.c_float)[precision], SYSTEMS[precision]
    arrays, args, outputs = {}, [], []
    for token in C_PARAMS[name].split():
        kind, field = token.split(":")
        if kind in ("n", "i"):
            value = integer(kind, field, values)
            args.append(value)
        elif kind == "s":
            args.append(ct.byref(system(values[field].omega, values[field].zeta)))
        elif kind == "r":
            args.append(values[field])
        else:
            data = values.get(field, [0.0] * sizes.get(field, 1))
            wanted = sizes.get(field, 1)
            if len(data) < wanted:
                message = f"{field} requires at least {wanted} scalar elements"
                raise ValueError(message)
            arrays[field] = (scalar * max(1, wanted))(*data[:wanted])
            args.append(arrays[field])
            if kind == "o":
                outputs.append(field)
    detail = Detail()
    check(
        getattr(LIB, "rm_dynamics_" + name + ("_f32" if precision else ""))(
            *args,
            ct.byref(detail),
        ),
        detail,
    )
    return copy_outputs(values, sizes, arrays, outputs)


def copy_outputs(values: dict, sizes: dict, arrays: dict, outputs: list) -> object:
    """Copy successful native outputs to caller storage or a return value."""
    for field in outputs:
        if field in values:
            values[field][: sizes.get(field, 1)] = arrays[field][: sizes.get(field, 1)]
    if "out" not in values and "out" in arrays:
        result = tuple(arrays["out"][: sizes.get("out", 1)])
        return result[0] if len(result) == 1 else result
    return None


def factory(name: str, parameters: list[str], precision: int) -> Callable[..., object]:
    """Create one wrapper with an inspectable core signature."""
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in parameters],
    )

    def function(*args: object, **kwargs: object) -> object:
        return invoke(name, precision, signature.bind(*args, **kwargs).arguments)

    function.__name__ = name + ("_f32" if precision else "")
    function.__doc__ = (
        f"Call {name} in {'f32' if precision else 'f64'} precision; buffers are flat."
    )
    function.__signature__ = signature
    return function


EXPORTS = {}
for line in FUNCTIONS.splitlines():
    if line:
        name, *parameters = line.split()
        for precision in (0, 1):
            function = factory(name, parameters, precision)
            EXPORTS[function.__name__] = function
