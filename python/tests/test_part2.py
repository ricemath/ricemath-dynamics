# Copyright (C) 2026 Kevin J. Rice
"""Given valid inputs, when wrappers run, then match direct Rust bits and C errors."""

import inspect
import struct

import pyrmathdynamics as dynamics
import pytest
from pyrmathdynamics._native import LIB, PROTOTYPES

# Hex bit patterns from one direct Rust core run, independently of the C wrappers.
# f32 comparison rounds Python values with struct.pack("<f", value).
BITS = [
    "participation",
    "00000000000000400000000000000040",
    "721cc7711cc7f13f8ee3388ee3380640",
    "0000004000000040",
    "e4388e3f1dc73140",
    "srss",
    "0000000000001440",
    "408cb5781daf1544",
    "0000a040",
    "ec78ad60",
    "cqc_correlation",
    "fa21a1468433c53f",
    "000000000000f03f",
    "259c293e",
    "0000803f",
    "cqc",
    "6c3034853b2d1440",
    "408cb5781daf1544",
    "dc69a140",
    "ec78ad60",
    "modal_time_history",
    "00000000000000000046b508363754bfc0624537581e5dbfd8f8810653b965bf",
    "0000000000000000c00ab02ddd446d3f80df35741714503f60d606006e0c593ff0c8a802845e59bf",
    "0000000000baa1ba00f3e8bad0ca2dbb",
    "0000000000276a3b00a1803a8063c83a40f4caba",
    "modal_force_frf",
    "b2d2530b2b3de53f587a6a61a5a7a6bf",
    "53c1ea53c1eac3bf15ac3e15ac3ea5bf4602708c04e0c8bf05528708a40ec1bf",
    "58e9293f2c3d35bd",
    "0b561fbe61f529bd230047be1f7508be",
    "modal_ground_frf",
    "b2d2530b2b3dc5bf587a6a61a5a7863f",
    "53c1ea53c1eaa33f15ac3e15ac3e853f4602708c04e0a83f05528708a40ea13f",
    "58e929be2c3d353c",
    "0b561f3d61f5293c2300473d1f75083d",
    "response_spectrum",
    "6f669258d1a0643f14ded1688b33903fd6bc3ea1f272b93f",
    "1c04fa00f86e773f8ad4a23c9467b23f7c294f5aeee8ec3f90c8a3b078fd7c3f66e7f75ecfc4963fff4fbbcbefe1b13f",
    "9106253b609c813c9d97cb3d",
    "c077bb3ba23c933d7347673f90ebe73b5126b63c5e0f8f3d",
    "response_spectrum_total",
    "009437c30710943fb8e44d11bea6ba3f",
    "9f8b3d504da1a83f8a926e3bd697f03f42a73565d021b13fd871c60cce69be3f",
    "4080a03ce835d53d",
    "6c0a453db2be843f7e0e893d804ef33d",
    "constant_ductility_spectrum",
    "92b16b0ea7ccba3f6d87f51609b9653f000000000000f03f",
    "104eafdbde7ac03f133c241460b74a3f07bd0f820e9ff83f8cd48fc95a5d913f35647c9989265c3fb48abf3ea7fefb3f",
    "3465d63d44c82d3b0000803f",
    "f8d6033e02bb553a71f8c43fdcea8a3c5534e13a35f5df3f",
    "step_response",
    "c0906197c946943fd543a82b542dd93f",
    "4dece0145f05f33ff0bc29332373fc3f",
    "6036a23ca26ac93e",
    "f92a983f1899e33f",
    "rectangular_pulse_response",
    "c0906197c946943fd543a82b542dd93f",
    "cec0f2c0023feb3f40fd62e17316c9bf",
    "6036a23ca26ac93e",
    "16f8593f98b348be",
    "ramp_step_response",
    "c0791288d11d5b3fc0f439fd7b58a93f",
    "354aab0400a9e83f80b897b861070140",
    "40eed83a00c44a3d",
    "fe47453f0f3b0840",
    "half_sine_pulse_response",
    "78513af9efa5743f3611184839e6c23f",
    "d6d164691dcbe13fd0c4930eb8a0c2bf",
    "802fa53bc631173e",
    "eb580e3fbc0515be",
    "triangular_pulse_response",
    "c0791288d11d6b3fc0f439fd7b58b93f",
    "f833320ddf0fdc3f60d8b7e952eebdbf",
    "40ee583b00c4ca3d",
    "fb7ee03e4872efbd",
    "ductility_demand",
    "22b0031bf694d73f",
    "6be06db481e6e13f",
    "afa7bc3e",
    "0f340f3f",
    "yield_strength_for_ductility",
    "822636af91dd923f",
    "0891decf8a8c903f",
    "8cec963c",
    "4e64843c",
]
CASES = list(zip(*[iter(BITS)] * 5, strict=True))


def inputs(name: str, case: int) -> dict:
    """Build distinct inputs with one/two modes and unequal record/period counts."""
    n = case + 1
    phi = [1.0] if case == 0 else [1.0, 0.0, 0.0, 1.0]
    omega2 = [4.0] if case == 0 else [4.0, 9.0]
    ag = [1.0, -0.5, 0.25, 0.0] if case == 0 else [-1.0, 0.75, -0.5, 0.25, 0.5]
    periods = [1.0] if case == 0 else [0.5, 2.0]
    zeta = 0.05 if case == 0 else 0.2
    out_size = {
        "modal_time_history": len(ag),
        "modal_force_frf": 2 * n,
        "modal_ground_frf": 2 * n,
        "response_spectrum": 3 * len(periods),
        "response_spectrum_total": 2 * len(periods),
        "constant_ductility_spectrum": 3 * len(periods),
    }.get(name, 1)
    work_width = (
        4
        if name
        in (
            "ductility_demand",
            "yield_strength_for_ductility",
            "constant_ductility_spectrum",
        )
        else 3
    )
    return {
        "sys": dynamics.Sdof(2.0 + case, zeta),
        "n": n,
        "m": [2.0] if case == 0 else [2.0, 0.0, 0.0, 1.0],
        "phi": ([0.5] if case == 0 else [1.0, 0.5]) if name == "participation" else phi,
        "iota": [1.0] * n,
        "r": [3.0, 4.0] if case == 0 else [1e20, 1e-25],
        "omega": [1.0, 2.0],
        "beta": 0.8 if case == 0 else 1.0,
        "zeta": zeta,
        "basis": dynamics.ModalBasis(omega2, phi, n, [0.5] * n),
        "omega2": omega2,
        "force": [2.0] * n,
        "ag": ag,
        "dt": 0.1 if case == 0 else 0.2,
        "dof": case,
        "w": 1.0 if case == 0 else 4.0,
        "t": 0.1 if case == 0 else 0.7,
        "td": 0.4,
        "tr": 0.4,
        "periods": periods,
        "yield_force": 0.05,
        "hardening": 0.1,
        "mu": 1.0 + case,
        "work": [0.0] * (work_width * len(ag)),
        "out": [0.0] * out_size,
    }


@pytest.mark.parametrize("row", CASES, ids=[row[0] for row in CASES])
@pytest.mark.parametrize("case", [0, 1])
@pytest.mark.parametrize("precision", [0, 1])
def test_core_bits(row: tuple, case: int, precision: int) -> None:
    """Given two valid inputs, when each twin runs, then match direct core bits."""
    name, *expected = row
    function = getattr(dynamics, name + ("_f32" if precision else ""))
    native = getattr(LIB, "rm_dynamics_" + function.__name__)
    result_type, arguments = PROTOTYPES[function.__name__]
    metadata = (
        function.__name__ in vars(dynamics)["__all__"],
        name in (function.__doc__ or ""),
        function.__signature__,
        native.restype,
        native.argtypes,
    )
    if metadata != (True, True, inspect.signature(function), result_type, arguments):
        pytest.fail(f"Incorrect wrapper or ABI metadata for {function.__name__}")
    params = inspect.signature(function).parameters
    values = inputs(name, case)
    result = getattr(dynamics, name + ("_f32" if precision else ""))(
        **{key: values[key] for key in params},
    )
    result = values["out"] if "out" in params else result
    result = result if isinstance(result, (tuple, list)) else [result]
    packed = "<f" if precision else "<d"
    actual = "".join(struct.pack(packed, value).hex() for value in result)
    wanted = expected[2 * precision + case]
    if actual != wanted:
        pytest.fail(f"{name}: {actual!r} != {wanted!r}")


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "bad", "expected"),
    [
        (
            "cqc_correlation",
            {"beta": 0.0},
            (257, "beta", "must be finite and greater than 0", 0),
        ),
        (
            "step_response",
            {"t": -1.0},
            (513, "t", "must be finite and not negative", 1),
        ),
        (
            "response_spectrum",
            {"dt": 0.0},
            (769, "dt", "must be finite and greater than 0", 2),
        ),
    ],
)
def test_errors(suffix: str, name: str, bad: dict, expected: tuple) -> None:
    """Given each module's error, when called, then preserve C class and detail."""
    params = inspect.signature(getattr(dynamics, name)).parameters
    values = inputs(name, 0)
    values.update(bad)
    with pytest.raises(dynamics.InvalidInputError) as caught:
        getattr(dynamics, name + suffix)(**{key: values[key] for key in params})
    error = caught.value
    actual = (error.status, error.name, error.reason, error.position)
    if actual != expected:
        pytest.fail(f"Unexpected C error detail: {actual!r}")
    saved = actual
    dynamics.cqc_correlation(1.0, 0.05)
    if (error.status, error.name, error.reason, error.position) != saved:
        pytest.fail("A later native call changed the saved error")


@pytest.mark.parametrize(
    "name",
    [
        "participation",
        "modal_time_history",
        "modal_force_frf",
        "modal_ground_frf",
        "response_spectrum",
        "response_spectrum_total",
        "ductility_demand",
        "yield_strength_for_ductility",
        "constant_ductility_spectrum",
    ],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_short_buffers(name: str, suffix: str) -> None:
    """Given short caller storage, when invoked, then reject before entering C."""
    params = inspect.signature(getattr(dynamics, name)).parameters
    values = inputs(name, 1)
    field = "work" if "work" in params else "out" if "out" in params else "phi"
    values[field] = []
    with pytest.raises(ValueError, match=field + " requires at least"):
        getattr(dynamics, name + suffix)(**{key: values[key] for key in params})
