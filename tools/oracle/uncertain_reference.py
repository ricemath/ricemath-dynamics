"""Reference derivatives for the uncertain (`_u`, `_propagate`) forms.

Computes each partial derivative at 50 digits with mpmath (`mp.diff`, an adaptive numerical
derivative of the formula) from the formulas of `spec/damping.yaml`, `spec/harmonic.yaml` and
`spec/modal.yaml`. It was written from the formulas only, without reading the Rust derivatives.

Usage (from the repository root):  python3 tools/oracle/uncertain_reference.py

Writes tests/data/uncertain_reference.tsv. Columns: function, output index, inputs (comma list,
each an exact decimal), value, gradient (comma list). The test `tests/uncertain.rs` replays it.
"""

from __future__ import annotations

import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any

from mpmath import atan2, hypot, log, mp, mpf, pi, sin, sqrt, workprec

if TYPE_CHECKING:
    from collections.abc import Callable

Num = Any


def rayleigh_a0(wi: Num, wj: Num, zi: Num, zj: Num) -> Num:
    """Mass coefficient of Rayleigh damping."""
    return 2 * wi * wj * (zi * wj - zj * wi) / ((wj - wi) * (wj + wi))


def rayleigh_a1(wi: Num, wj: Num, zi: Num, zj: Num) -> Num:
    """Stiffness coefficient of Rayleigh damping."""
    return 2 * (zj * wj - zi * wi) / ((wj - wi) * (wj + wi))


def rayleigh_ratio(a0: Num, a1: Num, w: Num) -> Num:
    """Damping ratio of a Rayleigh model at one frequency."""
    return a0 / (2 * w) + a1 * w / 2


def decay(cycles: Num) -> Callable[..., Num]:
    """Return the log decrement formula for a number of cycles."""

    def f(uf: Num, ul: Num) -> Num:
        """Damping ratio from the first and last peak."""
        delta = log(uf / ul) / cycles
        return delta / hypot(2 * pi, delta)

    return f


def half_power(f1: Num, f2: Num) -> Num:
    """Damping ratio from the half-power frequencies."""
    return sin(atan2((f2 - f1) * (f2 + f1), f1 * f1 + f2 * f2) / 2)


def _hd(z: Num, r: Num) -> tuple[Num, Num]:
    return (1 - r) * (1 + r), 2 * z * r


def rd(z: Num, r: Num) -> Num:
    """Displacement amplification."""
    d, q = _hd(z, r)
    return 1 / hypot(d, q)


def phase(z: Num, r: Num) -> Num:
    """Phase angle."""
    d, q = _hd(z, r)
    return atan2(q, d)


def rv(z: Num, r: Num) -> Num:
    """Velocity amplification."""
    return r * rd(z, r)


def ra(z: Num, r: Num) -> Num:
    """Acceleration amplification."""
    return r * r * rd(z, r)


def tr(z: Num, r: Num) -> Num:
    """Transmissibility."""
    d, q = _hd(z, r)
    return hypot(1, q) / hypot(d, q)


def peak_ratio(z: Num) -> Num:
    """Frequency ratio of the resonance peak."""
    return sqrt(1 - 2 * z * z)


def peak_amp(z: Num) -> Num:
    """Amplitude at the resonance peak."""
    return 1 / (2 * z * sqrt(1 - z * z))


def cqc(b: Num, z: Num) -> Num:
    """CQC modal correlation."""
    d = (1 - b) * (1 + b)
    return 8 * z * z * (1 + b) * b * sqrt(b) / (d * d + 4 * z * z * b * (1 + b) * (1 + b))


# (name, [(output name, function)], [input points])
CASES = [
    (
        "rayleigh_coefficients",
        [("a0", rayleigh_a0), ("a1", rayleigh_a1)],
        ["6,20,0.05,0.03", "2.5,9,0.02,0.08", "30,31,0.05,0.05"],
    ),
    ("rayleigh_ratio", [("z", rayleigh_ratio)], ["0.5,0.002,10", "1.5,0.01,3.5", "0,0.004,25"]),
    ("zeta_from_decay_3", [("z", decay(3))], ["1,0.5", "2.5,1.1", "1,0.999"]),
    ("zeta_from_half_power", [("z", half_power)], ["9,11", "49.5,50.5", "1,30"]),
    (
        "harmonic_response",
        [("rd", rd), ("phase", phase), ("rv", rv), ("ra", ra), ("tr", tr)],
        ["0.05,0.5", "0.2,1.7", "0.7,1.0", "0.01,3"],
    ),
    ("resonance_peak", [("ratio", peak_ratio), ("amp", peak_amp)], ["0.05", "0.3", "0.6"]),
    ("cqc_correlation", [("rho", cqc)], ["1.2,0.05", "0.4,0.1", "3,0.02"]),
]


def main() -> None:
    """Write the reference table."""
    out = Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"
    lines = ["# written by tools/oracle/uncertain_reference.py (mpmath, 50 digits); do not edit"]
    with workprec(169):  # about 50 decimal digits
        for name, outputs, points in CASES:
            for point in points:
                xs = [mpf(s) for s in point.split(",")]
                for k, (_, f) in enumerate(outputs):
                    n = len(xs)
                    grad = []
                    for i in range(n):
                        orders = tuple(1 if j == i else 0 for j in range(n))
                        grad.append(mp.diff(f, tuple(xs), orders))
                    lines.append(
                        "\t".join(
                            [
                                name,
                                str(k),
                                point,
                                str(mp.nstr(f(*xs), 30)),
                                ",".join(str(mp.nstr(g, 30)) for g in grad),
                            ],
                        ),
                    )
    out.write_text("\n".join(lines) + "\n")
    print("wrote", out)


if __name__ == "__main__":
    sys.exit(main())
