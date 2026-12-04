# Copyright (C) 2026 Kevin J. Rice
"""Given valid inputs, when wrappers run, then match direct Rust bits and C errors."""

import struct

import pytest
import ricemath_dynamics as dynamics

# Hex bit patterns from one direct Rust core run, independently of the C wrappers.
# f32 comparison rounds Python values with struct.pack("<f", value).
CASES = [
    (
        "participation",
        "m n phi iota",
        (
            "4000000000000000 4000000000000000 / "
            "3ff1c71c71c71c72 400638e38e38e38e / "
            "40000000 40000000 / "
            "3f8e38e4 4031c71d / "
        ),
    ),
    ("srss", "r", "4014000000000000 / 4415af1d78b58c40 / 40a00000 / 60ad78ec / "),
    (
        "cqc_correlation",
        "beta zeta",
        "3fc5338446a121fa / 3ff0000000000000 / 3e299c25 / 3f800000 / ",
    ),
    ("cqc", "r omega zeta", "40142d3b8534306c / 4415af1d78b58c40 / 40a169dc / 60ad78ec / "),
    (
        "modal_time_history",
        "basis zeta ag dt dof work out",
        (
            "0 bf54373608b54600 bf5d1e58374562c0 bf65b9530681f8d8 / "
            "0 3f6d44dd2db00ac0 3f5014177435df80 3f590c6e0006d660 bf595e8402a8c8f0 / "
            "0 baa1ba00 bae8f300 bb2dcad0 / "
            "0 3b6a2700 3a80a100 3ac86380 bacaf440 / "
        ),
    ),
    (
        "modal_force_frf",
        "omega2 phi n zeta force w out",
        (
            "3fe53d2b0b53d2b2 bfa6a7a5616a7a58 / "
            "bfc3eac153eac153 bfa53eac153eac15 bfc8e0048c700246 bfc10ea408875205 / "
            "3f29e958 bd353d2c / "
            "be1f560b bd29f561 be470023 be08751f / "
        ),
    ),
    (
        "modal_ground_frf",
        "basis zeta w out",
        (
            "bfc53d2b0b53d2b2 3f86a7a5616a7a58 / "
            "3fa3eac153eac153 3f853eac153eac15 3fa8e0048c700246 3fa10ea408875205 / "
            "be29e958 3c353d2c / "
            "3d1f560b 3c29f561 3d470023 3d08751f / "
        ),
    ),
    (
        "response_spectrum",
        "ag dt zeta periods out",
        (
            "3f64a0d15892666f 3f90338b68d1de14 3fb972f2a13ebcd6 / "
            "3f776ef800fa041c 3fb267943ca2d48a 3fece8ee5a4f297c 3f7cfd78b0a3c890 3f96c4cf5ef7e766 "
            "3fb1e1efcbbb4fff /"
            "3b250691 3c819c60 3dcb979d / "
            "3bbb77c0 3d933ca2 3f674773 3be7eb90 3cb62651 3d8f0f5e / "
        ),
    ),
    (
        "response_spectrum_total",
        "ag dt zeta periods work out",
        (
            "3f941007c3379400 3fbaa6be114de4b8 / "
            "3fa8a14d503d8b9f 3ff097d63b6e928a 3fb121d06535a742 3fbe69ce0cc671d8 / "
            "3ca08040 3dd535e8 / "
            "3d450a6c 3f84beb2 3d890e7e 3df34e80 / "
        ),
    ),
    (
        "constant_ductility_spectrum",
        "ag dt zeta mu hardening periods work out",
        (
            "3fbacca70e6bb192 3f65b90916f5876d 3ff0000000000000 / "
            "3fc07adedbaf4e10 3f4ab76014243c13 3ff89f0e820fbd07 3f915d5ac98fd48c 3f5c2689997c6435 "
            "3ffbfea73ebf8ab4 /"
            "3dd66534 3b2dc844 3f800000 / "
            "3e03d6f8 3a55bb02 3fc4f871 3c8aeadc 3ae13455 3fdff535 / "
        ),
    ),
    (
        "step_response",
        "sys t",
        (
            "3f9446c9976190c0 3fd92d542ba843d5 / "
            "3ff3055f14e0ec4d 3ffc73233329bcf0 / "
            "3ca23660 3ec96aa2 / "
            "3f982af9 3fe39918 / "
        ),
    ),
    (
        "rectangular_pulse_response",
        "sys td t",
        (
            "3f9446c9976190c0 3fd92d542ba843d5 / "
            "3feb3f02c0f2c0ce bfc91673e162fd40 / "
            "3ca23660 3ec96aa2 / "
            "3f59f816 be48b398 / "
        ),
    ),
    (
        "ramp_step_response",
        "sys tr t",
        (
            "3f5b1dd1881279c0 3fa9587bfd39f4c0 / "
            "3fe8a90004ab4a35 40010761b897b880 / "
            "3ad8ee40 3d4ac400 / "
            "3f4547fe 40083b0f / "
        ),
    ),
    (
        "half_sine_pulse_response",
        "sys td t",
        (
            "3f74a5eff93a5178 3fc2e63948181136 / "
            "3fe1cb1d6964d1d6 bfc2a0b80e93c4d0 / "
            "3ba52f80 3e1731c6 / "
            "3f0e58eb be1505bc / "
        ),
    ),
    (
        "triangular_pulse_response",
        "sys td t",
        (
            "3f6b1dd1881279c0 3fb9587bfd39f4c0 / "
            "3fdc0fdf0d3233f8 bfbdee52e9b7d860 / "
            "3b58ee40 3dcac400 / "
            "3ee07efb bdef7248 / "
        ),
    ),
    (
        "ductility_demand",
        "sys yield_force hardening dt ag work",
        "3fd794f61b03b022 / 3fe1e681b46de06b / 3ebca7af / 3f0f340f / ",
    ),
    (
        "yield_strength_for_ductility",
        "sys mu hardening dt ag work",
        "3f92dd91af362682 / 3f908c8acfde9108 / 3c96ec8c / 3c84644e / ",
    ),
]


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
        in ("ductility_demand", "yield_strength_for_ductility", "constant_ductility_spectrum")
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
    name, params, expected = row
    values = inputs(name, case)
    result = getattr(dynamics, name + ("_f32" if precision else ""))(
        **{key: values[key] for key in params.split()},
    )
    result = values["out"] if "out" in params.split() else result
    result = result if isinstance(result, (tuple, list)) else [result]
    packed = "<f" if precision else "<d"
    actual = [int.from_bytes(struct.pack(packed, value), "little") for value in result]
    wanted = [int(value, 16) for value in expected.split("/")[2 * precision + case].split()]
    if actual != wanted:
        pytest.fail(f"{name}: {actual!r} != {wanted!r}")


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "bad", "expected"),
    [
        ("cqc_correlation", {"beta": 0.0}, (257, "beta", "must be finite and greater than 0", 0)),
        ("step_response", {"t": -1.0}, (513, "t", "must be finite and not negative", 1)),
        ("response_spectrum", {"dt": 0.0}, (769, "dt", "must be finite and greater than 0", 2)),
    ],
)
def test_errors(suffix: str, name: str, bad: dict, expected: tuple) -> None:
    """Given each module's error, when called, then preserve C class and detail."""
    params = next(row[1] for row in CASES if row[0] == name)
    values = inputs(name, 0)
    values.update(bad)
    with pytest.raises(dynamics.InvalidInputError) as caught:
        getattr(dynamics, name + suffix)(**{key: values[key] for key in params.split()})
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
    params = next(row[1] for row in CASES if row[0] == name)
    values = inputs(name, 1)
    field = "work" if "work" in params.split() else "out" if "out" in params.split() else "phi"
    values[field] = []
    with pytest.raises(ValueError, match=field + " requires at least"):
        getattr(dynamics, name + suffix)(**{key: values[key] for key in params.split()})
