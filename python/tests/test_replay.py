# Copyright (C) 2026 Kevin J. Rice
"""Replay Rust fixture results through the public Python package with equal bits."""

import ast
import inspect
import math
import os
import struct
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from pathlib import Path
from unittest.mock import patch

import pyrmathdynamics as dynamics
import pytest
from pyrmathdynamics._functions import EXPORTS

FIELD_COUNT = 8
HEX_WIDTH = 16
DIFFERENCE_LIMIT = 10


def public_function(name: str) -> Callable:
    """Resolve a public function exported dynamically by the package."""
    return getattr(dynamics, name)


# In Rust FUNCTION_NAMES order: public function, integer positions, wire layout,
# caller buffers. Buffer extents use n (dimension), h (history), q (period count).
CALLS = {
    "free_response": (public_function("free_response"), (), "sys u0 v0 t", ""),
    "central_difference": (
        public_function("central_difference"),
        (),
        "sys dt init:2 p:*",
        "out:3h",
    ),
    "rayleigh_coefficients": (
        public_function("rayleigh_coefficients"),
        (),
        "omega_i omega_j zeta_i zeta_j",
        "",
    ),
    "rayleigh_ratio": (public_function("rayleigh_ratio"), (), "a0 a1 omega", ""),
    "zeta_from_decay": (
        public_function("zeta_from_decay"),
        (2,),
        "u_first u_last cycles",
        "",
    ),
    "zeta_from_half_power": (public_function("zeta_from_half_power"), (), "f1 f2", ""),
    "rayleigh_damping_matrix": (
        public_function("rayleigh_damping_matrix"),
        (2,),
        "a0 a1 n m:nn k:nn",
        "c:nn",
    ),
    "modal_damping_matrix": (
        public_function("modal_damping_matrix"),
        (0,),
        "n m:nn phi:nn omega2:n zeta:n",
        "c:nn work:nn",
    ),
    "modal_damping_ratios": (
        public_function("modal_damping_ratios"),
        (0,),
        "n c:nn phi:nn omega2:n",
        "zeta:n",
    ),
    "harmonic_response": (public_function("harmonic_response"), (), "zeta r", ""),
    "resonance_peak": (public_function("resonance_peak"), (), "zeta", ""),
    "modes_work_len": (public_function("modes_work_len"), (0,), "n", ""),
    "modes": (
        public_function("modes"),
        (0,),
        "n k:nn m:nn",
        "omega2:n phi:nn work:3nn",
    ),
    "newmark": (
        public_function("newmark"),
        (),
        "sys gamma beta dt init:2 p:*",
        "out:3h",
    ),
    "newmark_bilinear": (
        public_function("newmark_bilinear"),
        (),
        "sys yield_force hardening dt p:*",
        "out:4h",
    ),
    "newmark_mdof_work_len": (public_function("newmark_mdof_work_len"), (0,), "n", ""),
    "newmark_mdof": (
        public_function("newmark_mdof"),
        (0,),
        "n dt m:nn c:nn k:nn u0:n v0:n p:*",
        "out:3h work:mdof",
    ),
    "piecewise_exact": (
        public_function("piecewise_exact"),
        (),
        "sys dt init:2 p:*",
        "out:3h",
    ),
    "piecewise_peak": (public_function("piecewise_peak"), (), "sys dt p:*", ""),
    "energy_history": (public_function("energy_history"), (), "sys dt ag:*", "out:4h"),
    "input_energy_spectrum": (
        public_function("input_energy_spectrum"),
        (2,),
        "dt zeta q periods:q ag:*",
        "out:2q",
    ),
    "participation": (
        public_function("participation"),
        (0,),
        "n m:nn phi:n iota:n",
        "",
    ),
    "srss": (public_function("srss"), (), "r:*", ""),
    "cqc_correlation": (public_function("cqc_correlation"), (), "beta zeta", ""),
    "cqc": (public_function("cqc"), (1,), "zeta n r:n omega:n", ""),
    "modal_time_history": (
        public_function("modal_time_history"),
        (2, 3),
        "zeta dt n dof omega2:n phi:nn gamma:n ag:*",
        "out:h work:3h",
    ),
    "modal_force_frf": (
        public_function("modal_force_frf"),
        (2,),
        "zeta w n omega2:n phi:nn force:n",
        "out:2n",
    ),
    "modal_ground_frf": (
        public_function("modal_ground_frf"),
        (2,),
        "zeta w n omega2:n phi:nn gamma:n",
        "out:2n",
    ),
    "step_response": (public_function("step_response"), (), "sys t", ""),
    "rectangular_pulse_response": (
        public_function("rectangular_pulse_response"),
        (),
        "sys td t",
        "",
    ),
    "ramp_step_response": (public_function("ramp_step_response"), (), "sys tr t", ""),
    "half_sine_pulse_response": (
        public_function("half_sine_pulse_response"),
        (),
        "sys td t",
        "",
    ),
    "triangular_pulse_response": (
        public_function("triangular_pulse_response"),
        (),
        "sys td t",
        "",
    ),
    "response_spectrum": (
        public_function("response_spectrum"),
        (2,),
        "dt zeta q periods:q ag:*",
        "out:3q",
    ),
    "response_spectrum_total": (
        public_function("response_spectrum_total"),
        (2,),
        "dt zeta q periods:q ag:*",
        "out:2q work:3h",
    ),
    "ductility_demand": (
        public_function("ductility_demand"),
        (),
        "sys yield_force hardening dt ag:*",
        "work:4h",
    ),
    "yield_strength_for_ductility": (
        public_function("yield_strength_for_ductility"),
        (),
        "sys mu hardening dt ag:*",
        "work:4h",
    ),
    "constant_ductility_spectrum": (
        public_function("constant_ductility_spectrum"),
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
    values = (
        () if args == "-" else tuple(decode_bits(value) for value in args.split(","))
    )
    return Row(precision, int(number), label, values, expected, int(status), field)


def decode_bits(value: str) -> float:
    """Decode exactly sixteen hexadecimal digits as an IEEE binary64 value."""
    require(
        len(value) == HEX_WIDTH and all(c in "0123456789abcdef" for c in value), value
    )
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
        return public_function("newmark_mdof_work_len")(n)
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
        count = (
            len(args) - offset if size == "*" else extent(size, values) if size else 1
        )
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
    if function is public_function("newmark_mdof"):
        values["matrices"] = dynamics.MdofMatrices(
            *(values.pop(key) for key in ("m", "c", "k"))
        )
        values["init"] = [values.pop("u0"), values.pop("v0")]
    if function in (
        public_function("modal_time_history"),
        public_function("modal_ground_frf"),
    ):
        values["basis"] = dynamics.ModalBasis(
            *(values.pop(key) for key in ("omega2", "phi", "n", "gamma")),
        )
    if function is public_function("cqc"):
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
    require(
        count == 0,
        f"{count} fixture differences (first ten):\n" + "\n".join(differences),
    )


def test_every_function_covered() -> None:
    """Given the stream, when checked, then cover every twin and match END."""
    rows, end = read_results()
    require(len(rows) == end, f"R count {len(rows)} != END {end}")
    seen = {(row.precision, row.number) for row in rows}
    expected = {
        (precision, number)
        for precision in ("f64", "f32")
        for number in range(len(CALLS))
    }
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


# Return layouts are part of the Python contract, independently of the factory.
RETURNS = {
    "free_response": "tuple[_F, _F, _F]",
    "harmonic_response": "tuple[_F, _F, _F, _F, _F]",
    "resonance_peak": "tuple[_F, _F]",
    "rayleigh_coefficients": "tuple[_F, _F]",
    "participation": "tuple[_F, _F]",
    **dict.fromkeys(
        (
            "step_response",
            "rectangular_pulse_response",
            "ramp_step_response",
            "half_sine_pulse_response",
            "triangular_pulse_response",
        ),
        "tuple[_F, _F]",
    ),
    **dict.fromkeys(
        (
            "rayleigh_ratio",
            "zeta_from_decay",
            "zeta_from_half_power",
            "piecewise_peak",
            "srss",
            "cqc_correlation",
            "cqc",
            "ductility_demand",
            "yield_strength_for_ductility",
        ),
        "_F",
    ),
    "modes_work_len": "int",
    "newmark_mdof_work_len": "int",
}


def argument_type(name: str, field: str) -> str:
    """Describe public inputs and mutable flat buffers independently of the stub."""
    fixed = {
        "sys": "Sdof",
        "matrices": "MdofMatrices",
        "basis": "ModalBasis",
        "n": "int",
        "cycles": "int",
        "dof": "int",
        "out": "_O",
        "work": "_O",
    }
    if field in fixed:
        return fixed[field]
    if field == "init":
        return "Sequence[_I]" if name == "newmark_mdof" else "_I"
    special = {
        "zeta": {"modal_damping_matrix": "_I", "modal_damping_ratios": "_O"}.get(
            name, "_F"
        ),
        "c": "_O"
        if name in ("rayleigh_damping_matrix", "modal_damping_matrix")
        else "_I",
        "phi": "_O" if name == "modes" else "_I",
        "omega2": "_O" if name == "modes" else "_I",
        "r": "_I" if name in ("srss", "cqc") else "_F",
        "omega": "_I" if name == "cqc" else "_F",
    }
    if field in special:
        return special[field]
    return "_I" if field in ("m", "k", "p", "ag", "periods", "force", "iota") else "_F"


def test_declaration_inventory() -> None:
    """Given every factory twin, when inspecting the stub, then signatures and layouts agree."""
    stub = Path(dynamics.__file__).with_suffix(".pyi")
    tree = ast.parse(stub.read_text(encoding="utf-8"))
    declarations = {
        node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)
    }
    aliases = {
        node.targets[0].id: node.value.id
        for node in tree.body
        if isinstance(node, ast.Assign)
        and isinstance(node.targets[0], ast.Name)
        and isinstance(node.value, ast.Name)
    }
    require(
        set(declarations) == set(CALLS),
        f"Stub inventory differs: {set(CALLS) ^ set(declarations)}",
    )
    twins = {name + "_f32": name for name in declarations}
    require(
        aliases == twins,
        f"Incorrect precision aliases: {aliases.keys() ^ twins.keys()}",
    )
    require(set(EXPORTS) == set(declarations) | set(twins), "Factory inventory differs")
    for name, node in declarations.items():
        returns = node.returns if node.returns is not None else ast.Constant(None)
        require(
            ast.unparse(returns) == RETURNS.get(name, "None"), f"Return layout: {name}"
        )
        for suffix in ("", "_f32"):
            signature = inspect.signature(public_function(name + suffix))
            require(
                list(signature.parameters) == [arg.arg for arg in node.args.args], name
            )
            require(
                not node.args.defaults and not node.args.kw_defaults,
                f"Defaults: {name}",
            )
            require(node.args.vararg is node.args.kwarg is None, f"Variadic: {name}")
        for arg in node.args.args:
            annotation = (
                arg.annotation if arg.annotation is not None else ast.Constant(None)
            )
            require(arg.annotation is not None, f"Untyped argument: {name}.{arg.arg}")
            require(
                ast.unparse(annotation) == argument_type(name, arg.arg),
                f"Argument type: {name}.{arg.arg}",
            )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_real_not_converged(suffix: str) -> None:
    """Given a zero record, when yield search runs, then preserve native nonconvergence detail."""
    function = public_function("yield_strength_for_ductility" + suffix)
    with pytest.raises(dynamics.NotConvergedError) as caught:
        function(dynamics.Sdof(3.25, 0.125), 2.0, 0.25, 0.0625, [0.0] * 7, [0.0] * 28)
    error = caught.value
    require(
        (
            error.status,
            error.kind,
            error.kind_name,
            error.position,
            error.name,
            error.reason,
            getattr(error, "found", None),
        )
        == (4, dynamics.ErrorKind.NOT_CONVERGED, "not_converged", None, "", "", 0),
        f"Incorrect nonconvergence payload: {vars(error)}",
    )
    require(
        all(
            not hasattr(error, key)
            for key in ("expected", "index", "expected_value", "found_value")
        ),
        "Unexpected numeric detail fields",
    )
    public_function("srss" + suffix)([5.0, 12.0])
    require(
        getattr(error, "found", None) == 0
        and error.status == dynamics.ErrorKind.NOT_CONVERGED,
        "Later call changed saved native error",
    )


def close_values(actual: Sequence[float], expected: tuple | list, suffix: str) -> None:
    """Compare independent formulas with a precision-scaled bound, including zeros."""
    require(isinstance(actual, (tuple, list)), f"Expected a flat result: {actual!r}")
    require(
        len(actual) == len(expected), f"Result extent: {len(actual)} != {len(expected)}"
    )
    epsilon = 2.0 ** (-23 if suffix else -52)
    for index, (found, wanted) in enumerate(zip(actual, expected, strict=True)):
        require(
            math.isfinite(found)
            and abs(found - wanted) <= 128 * epsilon * max(1.0, abs(wanted)),
            f"{suffix or 'f64'} component {index}: {found} != {wanted}",
        )


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("time", [0.1875, 0.8125])
def test_independent_free_and_harmonic(suffix: str, time: float) -> None:
    """Given fresh binary-exact inputs, when called, then match closed forms in both precisions."""
    omega, u0, v0 = 3.25, 0.375, -0.625
    angle = omega * time
    u = u0 * math.cos(angle) + v0 / omega * math.sin(angle)
    v = v0 * math.cos(angle) - omega * u0 * math.sin(angle)
    close_values(
        public_function("free_response" + suffix)(
            dynamics.Sdof(omega, 0.0), u0, v0, time
        ),
        (u, v, -omega * omega * u),
        suffix,
    )
    zeta, ratio = 0.1875, 1.375
    # Complex dynamic stiffness gives displacement, velocity, acceleration and transmission.
    transfer = 1 / complex(1 - ratio**2, 2 * zeta * ratio)
    close_values(
        public_function("harmonic_response" + suffix)(zeta, ratio),
        (
            abs(transfer),
            -math.atan2(transfer.imag, transfer.real),
            ratio * abs(transfer),
            ratio**2 * abs(transfer),
            abs((1 + 2j * zeta * ratio) * transfer),
        ),
        suffix,
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_independent_modal_values(suffix: str) -> None:
    """Given uncoupled unequal masses, when modes and damping run, then match analytic matrices."""
    m, k = [4.0, 0.0, 0.0, 1.0], [9.0, 0.0, 0.0, 25.0]
    omega2, phi, work = [0.0] * 2, [0.0] * 4, [0.0] * 12
    result = public_function("modes" + suffix)(k, m, 2, omega2, phi, work)
    require(result is None, "modes must write caller buffers")
    close_values(omega2, [2.25, 25.0], suffix)
    close_values(phi, [0.5, 0.0, 0.0, 1.0], suffix)
    c = [0.0] * 4
    public_function("rayleigh_damping_matrix" + suffix)(0.125, 0.0625, m, k, 2, c)
    expected_c = [
        0.125 * mass + 0.0625 * stiff for mass, stiff in zip(m, k, strict=True)
    ]
    close_values(c, expected_c, suffix)
    damping = [0.0] * 2
    public_function("modal_damping_ratios" + suffix)(c, phi, omega2, 2, damping)
    expected_zeta = [(0.125 / w + 0.0625 * w) / 2 for w in (1.5, 5.0)]
    close_values(damping, expected_zeta, suffix)
    public_function("modal_damping_matrix" + suffix)(
        m, phi, omega2, expected_zeta, 2, work, c
    )
    close_values(c, expected_c, suffix)
    close_values(
        public_function("participation" + suffix)(m, 2, [0.5, 0.0], [1.0, 1.0]),
        (2.0, 4.0),
        suffix,
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", ["newmark", "central_difference", "piecewise_exact"])
def test_independent_equilibrium_history(name: str, suffix: str) -> None:
    """Given equilibrium, when integrating, then flat rows preserve displacement and tails."""
    # Nonzero damping, initial displacement and constant load give exactly zero acceleration.
    values = {
        "sys": dynamics.Sdof(2.5, 0.125),
        "dt": 0.0625,
        "p": [3.125] * 9,
        "init": [0.5, 0.0],
        "gamma": 0.5,
        "beta": 0.25,
        "out": [71.0] * 29,
    }
    function = public_function(name + suffix)
    result = function(
        **{key: values[key] for key in inspect.signature(function).parameters}
    )
    require(result is None, f"{name} must return None")
    close_values(values["out"], [0.5, 0.0, 0.0] * 9 + [71.0, 71.0], suffix)
