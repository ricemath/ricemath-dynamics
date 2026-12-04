# Copyright (C) 2026 Kevin J. Rice
"""Replay Rust fixture results through the public Python package with equal bits."""

import os
import struct
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from unittest.mock import patch

import ricemath_dynamics as dynamics

FIELD_COUNT = 8
HEX_WIDTH = 16
DIFFERENCE_LIMIT = 10

# In Rust FUNCTION_NAMES order: public function, integer positions, wire layout,
# caller buffers. Buffer extents use n (dimension), h (history), q (period count).
CALLS = {
    "free_response": (getattr(dynamics, "free_response"), (), "sys u0 v0 t", ""),
    "central_difference": (getattr(dynamics, "central_difference"), (), "sys dt init:2 p:*", "out:3h"),
    "rayleigh_coefficients": (
        getattr(dynamics, "rayleigh_coefficients"),
        (),
        "omega_i omega_j zeta_i zeta_j",
        "",
    ),
    "rayleigh_ratio": (getattr(dynamics, "rayleigh_ratio"), (), "a0 a1 omega", ""),
    "zeta_from_decay": (getattr(dynamics, "zeta_from_decay"), (2,), "u_first u_last cycles", ""),
    "zeta_from_half_power": (getattr(dynamics, "zeta_from_half_power"), (), "f1 f2", ""),
    "rayleigh_damping_matrix": (
        getattr(dynamics, "rayleigh_damping_matrix"),
        (2,),
        "a0 a1 n m:nn k:nn",
        "c:nn",
    ),
    "modal_damping_matrix": (
        getattr(dynamics, "modal_damping_matrix"),
        (0,),
        "n m:nn phi:nn omega2:n zeta:n",
        "c:nn work:nn",
    ),
    "modal_damping_ratios": (
        getattr(dynamics, "modal_damping_ratios"),
        (0,),
        "n c:nn phi:nn omega2:n",
        "zeta:n",
    ),
    "harmonic_response": (getattr(dynamics, "harmonic_response"), (), "zeta r", ""),
    "resonance_peak": (getattr(dynamics, "resonance_peak"), (), "zeta", ""),
    "modes_work_len": (getattr(dynamics, "modes_work_len"), (0,), "n", ""),
    "modes": (getattr(dynamics, "modes"), (0,), "n k:nn m:nn", "omega2:n phi:nn work:3nn"),
    "newmark": (getattr(dynamics, "newmark"), (), "sys gamma beta dt init:2 p:*", "out:3h"),
    "newmark_bilinear": (
        getattr(dynamics, "newmark_bilinear"),
        (),
        "sys yield_force hardening dt p:*",
        "out:4h",
    ),
    "newmark_mdof_work_len": (getattr(dynamics, "newmark_mdof_work_len"), (0,), "n", ""),
    "newmark_mdof": (
        getattr(dynamics, "newmark_mdof"),
        (0,),
        "n dt m:nn c:nn k:nn u0:n v0:n p:*",
        "out:3h work:mdof",
    ),
    "piecewise_exact": (getattr(dynamics, "piecewise_exact"), (), "sys dt init:2 p:*", "out:3h"),
    "piecewise_peak": (getattr(dynamics, "piecewise_peak"), (), "sys dt p:*", ""),
    "energy_history": (getattr(dynamics, "energy_history"), (), "sys dt ag:*", "out:4h"),
    "input_energy_spectrum": (
        getattr(dynamics, "input_energy_spectrum"),
        (2,),
        "dt zeta q periods:q ag:*",
        "out:2q",
    ),
    "participation": (getattr(dynamics, "participation"), (0,), "n m:nn phi:n iota:n", ""),
    "srss": (getattr(dynamics, "srss"), (), "r:*", ""),
    "cqc_correlation": (getattr(dynamics, "cqc_correlation"), (), "beta zeta", ""),
    "cqc": (getattr(dynamics, "cqc"), (1,), "zeta n r:n omega:n", ""),
    "modal_time_history": (
        getattr(dynamics, "modal_time_history"),
        (2, 3),
        "zeta dt n dof omega2:n phi:nn gamma:n ag:*",
        "out:h work:3h",
    ),
    "modal_force_frf": (
        getattr(dynamics, "modal_force_frf"),
        (2,),
        "zeta w n omega2:n phi:nn force:n",
        "out:2n",
    ),
    "modal_ground_frf": (
        getattr(dynamics, "modal_ground_frf"),
        (2,),
        "zeta w n omega2:n phi:nn gamma:n",
        "out:2n",
    ),
    "step_response": (getattr(dynamics, "step_response"), (), "sys t", ""),
    "rectangular_pulse_response": (getattr(dynamics, "rectangular_pulse_response"), (), "sys td t", ""),
    "ramp_step_response": (getattr(dynamics, "ramp_step_response"), (), "sys tr t", ""),
    "half_sine_pulse_response": (getattr(dynamics, "half_sine_pulse_response"), (), "sys td t", ""),
    "triangular_pulse_response": (getattr(dynamics, "triangular_pulse_response"), (), "sys td t", ""),
    "response_spectrum": (getattr(dynamics, "response_spectrum"), (2,), "dt zeta q periods:q ag:*", "out:3q"),
    "response_spectrum_total": (
        getattr(dynamics, "response_spectrum_total"),
        (2,),
        "dt zeta q periods:q ag:*",
        "out:2q work:3h",
    ),
    "ductility_demand": (
        getattr(dynamics, "ductility_demand"),
        (),
        "sys yield_force hardening dt ag:*",
        "work:4h",
    ),
    "yield_strength_for_ductility": (
        getattr(dynamics, "yield_strength_for_ductility"),
        (),
        "sys mu hardening dt ag:*",
        "work:4h",
    ),
    "constant_ductility_spectrum": (
        getattr(dynamics, "constant_ductility_spectrum"),
        (4,),
        "dt zeta mu hardening q periods:q ag:*",
        "out:3q work:4h",
    ),
}


@dataclass(frozen=True)
class Row:
    """One independently generated native call, with its expected wire result."""

    precision: str
    number: int
    label: str
    args: tuple[float, ...]
    expected: str
    status: int
    field: str


def require(condition: object, message: str) -> None:
    """Fail a replay invariant with a concise diagnostic."""
    if not condition:
        raise AssertionError(message)


def decode_line(line: str) -> Row:
    """Decode one R line; retain expected bits without float conversion."""
    fields = line.rstrip("\n").split("\t")
    require(len(fields) == FIELD_COUNT, f"Expected eight fields: {line!r}")
    tag, precision, number, label, args, expected, status, field = fields
    require(tag == "R" and precision in ("f64", "f32"), f"Invalid row: {line!r}")
    values = () if args == "-" else tuple(decode_bits(value) for value in args.split(","))
    return Row(precision, int(number), label, values, expected, int(status), field)


def decode_bits(value: str) -> float:
    """Decode exactly sixteen hexadecimal digits as an IEEE binary64 value."""
    require(len(value) == HEX_WIDTH and all(c in "0123456789abcdef" for c in value), value)
    return struct.unpack(">d", bytes.fromhex(value))[0]


def read_results() -> tuple[list[Row], int]:
    """Require an explicit fixture stream and one terminal END count."""
    path = os.environ.get("RICEMATH_DYNAMICS_RESULTS")
    if not path:
        message = "RICEMATH_DYNAMICS_RESULTS must name the Rust fixture results"
        raise AssertionError(message)
    rows = []
    end = None
    with Path(path).open(encoding="utf-8") as stream:
        for line in stream:
            require(end is None, "END must be the last line")
            if line.startswith("END "):
                end = int(line[4:])
            else:
                rows.append(decode_line(line))
    if end is None:
        message = "Missing END count"
        raise AssertionError(message)
    return rows, end


def extent(descriptor: str, values: dict) -> int:
    """Resolve a protocol extent independently of the binding's buffer sizing."""
    n = values.get("n", 0)
    h = len(values.get("p", values.get("ag", ())))
    q = values.get("q", 0)
    sizes = {"n": n, "nn": n * n, "h": h, "q": q, "2": 2}
    sizes.update(
        {
            f"{factor}{key}": factor * size
            for key, size in sizes.copy().items()
            for factor in (2, 3, 4)
        },
    )
    if descriptor == "mdof":
        return getattr(dynamics, "newmark_mdof_work_len")(n)
    return sizes[descriptor]


def call_arguments(row: Row) -> tuple[Callable, dict, list[str]]:
    """Translate flat wire arguments to public structs, slices and caller buffers."""
    require(0 <= row.number < len(CALLS), f"Unknown function number: {row.number}")
    function, integers, layout, buffers = list(CALLS.values())[row.number]
    args = list(row.args)
    for position in integers:
        require(args[position].is_integer(), f"Noninteger count: {row.label}")
        args[position] = int(args[position])
    values = {}
    offset = 0
    for descriptor in layout.split():
        name, _, size = descriptor.partition(":")
        count = len(args) - offset if size == "*" else extent(size, values) if size else 1
        if name == "sys":
            values[name] = dynamics.Sdof(*args[offset : offset + 2])
            count = 2
        else:
            values[name] = args[offset : offset + count] if size else args[offset]
        offset += count
    # Core errors return before the wire dispatcher checks unused arguments.
    require(row.status != 0 or offset == len(args), f"Unused arguments: {row.label}")
    outputs = []
    for descriptor in buffers.split():
        name, size = descriptor.split(":")
        values[name] = [0.0] * extent(size, values)
        if name != "work":
            outputs.append(name)
    if function is getattr(dynamics, "newmark_mdof"):
        values["matrices"] = dynamics.MdofMatrices(*(values.pop(key) for key in ("m", "c", "k")))
        values["init"] = [values.pop("u0"), values.pop("v0")]
    if function in (getattr(dynamics, "modal_time_history"), getattr(dynamics, "modal_ground_frf")):
        values["basis"] = dynamics.ModalBasis(
            *(values.pop(key) for key in ("omega2", "phi", "n", "gamma")),
        )
    if function is getattr(dynamics, "cqc"):
        values.pop("n")
    values.pop("q", None)
    if row.precision == "f32":
        function = getattr(dynamics, function.__name__ + "_f32")
    return function, values, outputs


def compare_call(row: Row) -> str | None:
    """Replay one call and return its mismatch, for reuse by concurrent tests."""
    actual, status, field = "-", 0, "-"
    try:
        function, values, outputs = call_arguments(row)
        result = function(**values)
    except dynamics.DynamicsError as error:
        status, field = error.status, error.name or "-"
    except (TypeError, ValueError, OverflowError) as error:
        return f"{row.precision} function {row.number} {row.label}: {type(error).__name__}: {error}"
    else:
        if outputs:
            result = [value for name in outputs for value in values[name]]
        elif not isinstance(result, (tuple, list)):
            result = [result]
        # The Rust stream widens f32 results to f64 before encoding their bits.
        actual = ",".join(struct.pack(">d", value).hex() for value in result) or "-"
    if (actual, status, field) != (row.expected, row.status, row.field):
        return (
            f"{row.precision} function {row.number} {row.label}: "
            f"status {status}/{row.status}, field {field}/{row.field}, "
            f"result bits equal: {actual == row.expected}"
        )
    return None


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when Python replays all, then match bits, status and field."""
    rows, _ = read_results()
    differences = []
    count = 0
    for row in rows:
        difference = compare_call(row)
        if difference is not None:
            count += 1
            if len(differences) < DIFFERENCE_LIMIT:
                differences.append(difference)
    require(count == 0, f"{count} fixture differences (first ten):\n" + "\n".join(differences))


def test_every_function_covered() -> None:
    """Given the stream, when checked, then cover every twin and match END."""
    rows, end = read_results()
    require(len(rows) == end, f"R count {len(rows)} != END {end}")
    seen = {(row.precision, row.number) for row in rows}
    expected = {(precision, number) for precision in ("f64", "f32") for number in range(len(CALLS))}
    require(seen == expected, f"Missing/unknown function numbers: {seen ^ expected}")
    for function, _, _, _ in CALLS.values():
        require(callable(function), "Expected callable wrapper")
        require(
            callable(getattr(dynamics, function.__name__ + "_f32")),
            "Expected callable wrapper",
        )


def test_results_environment_required() -> None:
    """Given no results variable, when reading rows, then fail and name it."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_DYNAMICS_RESULTS", None)
        try:
            read_results()
        except AssertionError as error:
            require("RICEMATH_DYNAMICS_RESULTS" in str(error), str(error))
        else:
            message = "Missing RICEMATH_DYNAMICS_RESULTS must fail"
            raise AssertionError(message)
