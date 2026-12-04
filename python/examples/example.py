#!/usr/bin/env python3
# Copyright (C) 2026 Kevin J. Rice
"""Compute the C example's responses through the public Python package."""

import sys

import ricemath_dynamics as dynamics


def error_line(error: dynamics.DynamicsError) -> None:
    """Print the C example's error code, kind, name and argument position."""
    position = "none" if error.position is None else str(error.position)
    sys.stdout.write(
        f"error: code={error.status} kind={error.kind} "
        f"name={error.kind_name} position={position}\n",
    )


def main() -> None:
    """Compute responses in consistent units and print the checked output."""
    # Numerical functions are installed in the public namespace at import time.
    api = vars(dynamics)
    system = dynamics.Sdof(20.0, 0.05)  # m=2, k=800, c=4 gives omega=20, zeta=0.05.
    sys.stdout.write(f"sdof: omega={system.omega:.15g} zeta={system.zeta:.15g}\n")
    u, v, a = api["free_response"](system, 0.01, 0.0, 0.1)
    sys.stdout.write(f"free: u={u:.15g} v={v:.15g} a={a:.15g}\n")
    rd, phase, *_ = api["harmonic_response"](0.05, 1.0)
    sys.stdout.write(f"harmonic: rd={rd:.15g} phase={phase:.15g}\n")
    ag = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0]
    periods = [0.1, 0.5]
    spectrum = [0.0] * 6
    api["response_spectrum"](ag, 0.01, 0.05, periods, spectrum)
    for j, period in enumerate(periods):
        sd, psv, psa = spectrum[3 * j : 3 * j + 3]
        sys.stdout.write(
            f"spectrum: T={period:.15g} SD={sd:.15g} PSV={psv:.15g} PSA={psa:.15g}\n",
        )
    omega2, phi = [0.0] * 2, [0.0] * 4
    work = [0.0] * api["modes_work_len"](2)
    api["modes"]([2.0, -1.0, -1.0, 1.0], [1.0, 0.0, 0.0, 1.0], 2, omega2, phi, work)
    sys.stdout.write(f"modes: omega2={omega2[0]:.15g} {omega2[1]:.15g}\n")
    sys.stdout.write(f"srss: {api['srss']([3.0, 4.0]):.15g}\n")
    u, v, a = api["free_response_f32"](system, 0.01, 0.0, 0.1)
    sys.stdout.write(f"free_f32: u={u:.6g} v={v:.6g} a={a:.6g}\n")
    try:
        api["central_difference"](
            dynamics.Sdof(400.0, 0.05),
            0.01,
            ag[:2],
            [0.01, 0.0],
            [0.0] * 6,
        )
    except dynamics.UnstableError as error:
        error_line(error)
        sys.stdout.write(f"stable limit: {vars(error)['expected_value']:.15g}\n")
    try:
        api["free_response"](dynamics.Sdof(0.0, 0.05), 0.01, 0.0, 0.1)
    except dynamics.InvalidInputError as error:
        error_line(error)


if __name__ == "__main__":
    main()
