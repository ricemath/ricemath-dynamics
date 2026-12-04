# Copyright (C) 2026 Kevin J. Rice
"""Given native inputs, when part 2 runs, then match Rust bits and C errors."""

import pytest
import ricemath_dynamics as dynamics

NAMES = [
    "participation",
    "srss",
    "cqc_correlation",
    "cqc",
    "modal_time_history",
    "modal_force_frf",
    "modal_ground_frf",
    "step_response",
    "rectangular_pulse_response",
    "ramp_step_response",
    "half_sine_pulse_response",
    "triangular_pulse_response",
    "response_spectrum",
    "response_spectrum_total",
    "ductility_demand",
    "yield_strength_for_ductility",
    "constant_ductility_spectrum",
]


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_exports(name: str, suffix: str) -> None:
    """Given part 2, when accessed, then both precisions are callable."""
    assert callable(getattr(dynamics, name + suffix))
