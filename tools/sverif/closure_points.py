"""Supplement core checks without changing the historical 400-row fresh file.

References are computed from the registered mpmath/numpy/scipy value sources only.
Run with --check to regenerate and compare; no crate is called by this generator.
"""

import argparse
import importlib
import math
import sys
from collections.abc import Iterable
from itertools import chain
from pathlib import Path
from typing import SupportsFloat

import mpmath as mp
import numpy as np
from mpmath.ctx_mp_python import _mpf
from scipy import linalg

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
F = importlib.import_module("formulas")
M = importlib.import_module("mirror")
OUT = ROOT / "tests/sverif/generated/closure_points.tsv"


def csv(values: Iterable[SupportsFloat]) -> str:
    """Serialize a vector with round-trip binary64 precision."""
    return ",".join(format(float(v), ".17g") for v in values)


def factors(want: list, actual: list, scales: list, dtype: type) -> list:
    """Use the existing mirror rule: power-of-two k >= 16 and >= four mirror errors."""
    units = [
        abs(float(a) - float(b)) / (float(np.finfo(dtype).eps) * float(s))
        for a, b, s in zip(want, actual, scales, strict=True)
    ]
    return [max(16, 2 ** math.ceil(math.log2(max(1, 4 * u)))) for u in units]


def row(
    name: str,
    args: list,
    want: list,
    scales: list,
    measured: list,
    **evidence: str,
) -> str:
    """Record independent values, spec scales and separate mirror factors per type."""
    precision, route = evidence.get("precision", "both"), evidence.get("route", "O")
    ks = [
        factors(want, m, scales, t) for m, t in zip(measured, (np.float32, np.float64), strict=True)
    ]
    return "\t".join(
        [name, csv(args), csv(want), csv(scales), csv(ks[0]), csv(ks[1]), route, precision]
    )


def scalar_rows(rng: np.random.Generator) -> list[str]:
    """Ten fresh constructor and modal-combination points, and exact damping offsets."""
    rows = []
    for _ in range(10):
        a = [float(np.float32(v)) for v in rng.uniform(0.5, 4, 8)]
        a[2] /= 8
        m, k, c = map(mp.mpf, a[:3])
        w, z, period, wd = F.sdof(m, k, c)
        want = [w, z, period, wd, w]
        mirrors = [M.Mirror(t) for t in (np.float32, np.float64)]
        measured = [[*q.sdof(*a[:3]), q.omega_from_period(q.sdof(*a[:3])[2])] for q in mirrors]
        rows.append(
            row(
                "system",
                a[:3],
                want,
                [abs(w), abs(z), abs(period), max(abs(wd), w * w / wd), abs(w)],
                measured,
            )
        )
        mass = [a[0] + 4, a[1] / 8, a[1] / 8, a[2] + 4]
        # Round matrix sums before reference evaluation, so both types receive identical inputs.
        mass = [float(np.float32(v)) for v in mass]
        args = mass + a[3:7]
        want = F.participation(
            list(map(mp.mpf, mass)), 2, list(map(mp.mpf, a[3:5])), list(map(mp.mpf, a[5:7]))
        )
        rows.append(
            row(
                "participation",
                args,
                want,
                [max(map(abs, want))] * 2,
                [q.participation(mass, 2, a[3:5], a[5:7]) for q in mirrors],
            )
        )
        want = [mp.sqrt(mp.fsum(mp.mpf(v) ** 2 for v in a))]
        rows.append(row("srss", a, want, want, [[q.srss(a)] for q in mirrors]))
        args = [a[0] / 16, *a[1:7]]
        want = [F.cqc(list(map(mp.mpf, args[1:4])), list(map(mp.mpf, args[4:])), mp.mpf(args[0]))]
        rows.append(
            row("cqc", args, want, want, [[q.cqc(args[1:4], args[4:], args[0])] for q in mirrors])
        )
        args = [a[0], a[1] / 16]
        want = [F.cqc_rho(*map(mp.mpf, args))]
        rows.append(
            row("cqc_correlation", args, want, [mp.mpf(1)], [[q.rho(*args)] for q in mirrors])
        )
    for precision, dtype in (("f32", np.float32), ("f64", np.float64)):
        for zeta in (1 - 2**-40, 1.0, 1 + 1e-9):
            for _ in range(10):
                args = [
                    float(dtype(v))
                    for v in (
                        rng.uniform(0.5, 8),
                        zeta,
                        rng.uniform(-2, 2),
                        rng.uniform(-2, 2),
                        rng.uniform(0.01, 2),
                    )
                ]
                w, z, u, v, t = map(mp.mpf, args)
                want = F.free_s(w, z, u, v, t)
                base = (abs(u) + abs(v) / w) * (1 + w * t)
                scales = [base, base * (w + 2 * z * w), base * (w * w + 2 * z * w * w)]
                # The irrelevant type's factors are still valid estimates, not crate measurements.
                measured = [M.Mirror(q).free(*args) for q in (np.float32, np.float64)]
                rows.append(
                    row(
                        "free_response",
                        args,
                        want,
                        scales,
                        measured,
                        precision=precision,
                        route="S",
                    )
                )
    return rows


def history_rows(rng: np.random.Generator) -> list[str]:
    """Five independent records per method, including both Newmark parameter pairs."""
    rows = []
    for record in range(5):
        args = [
            float(np.float32(v))
            for v in (
                2 + record / 4,
                record / 8,
                0.0625,
                0.25,
                -0.5,
                0.5,
                0.25,
                *rng.uniform(-1, 1, 11),
            )
        ]
        w, z, step, u, v, g, b, *load = map(mp.mpf, args)
        for name in ("newmark", "central_difference", "piecewise_exact"):
            for beta in (
                [mp.mpf(0.25), mp.mpf(float(np.float32(1 / 6)))] if name == "newmark" else [b]
            ):
                current = args.copy()
                current[6] = float(beta)
                if name == "newmark":
                    history = F.newmark_s((w, z, g, beta), step, load, (u, v))
                elif name == "central_difference":
                    history = F.central_s(w, z, step, load, (u, v))
                else:
                    history = F.piecewise_s(w, z, step, load, (u, v))
                want = list(chain.from_iterable(history))
                scales = [
                    max(abs(r[c]) for r in history) * (1 + w * i * step)
                    for i in range(len(load))
                    for c in range(3)
                ]
                measured = []
                for dtype in (np.float32, np.float64):
                    q = M.Mirror(dtype)
                    if name == "newmark":
                        result = q.newmark(
                            (float(w), float(z), float(g), float(beta)),
                            float(step),
                            list(map(float, load)),
                            (float(u), float(v)),
                        )
                    else:
                        result = getattr(
                            q, "central" if name == "central_difference" else "piecewise"
                        )(
                            float(w),
                            float(z),
                            float(step),
                            list(map(float, load)),
                            (float(u), float(v)),
                        )
                    measured.append(list(chain.from_iterable(result)))
                rows.append(row(name, current, want, scales, measured, route="S"))
    return rows


def mode_rows(rng: np.random.Generator) -> list[str]:
    """1000 SPD systems, n=1..6, scipy eigh values and mass-normalized vectors."""
    rows = []
    for i in range(1000):
        n = i % 6 + 1
        k, m = [
            np.asarray(a.T @ a + np.eye(n) * (n + 1), dtype=np.float32).astype(float)
            for a in (rng.uniform(-1, 1, (n, n)), rng.uniform(-1, 1, (n, n)))
        ]
        values, phi = linalg.eigh(k, m)
        for j in range(n):
            first = next(v for v in phi[:, j] if 2 * abs(v) >= max(abs(phi[:, j])))
            if first < 0:
                phi[:, j] *= -1
        want = list(values) + list(phi.T.flat)
        top = max(values)
        scales = [top] * n
        for j in range(n):
            gap = min((abs(values[j] - v) for q, v in enumerate(values) if q != j), default=top)
            scales += [max(abs(phi[:, j])) * top / gap] * n
        measured = []
        for dtype in (np.float32, np.float64):
            vals, vectors = M.Mirror(dtype).modes(list(k.flat), list(m.flat), n)
            measured.append(list(vals) + list(chain.from_iterable(vectors)))
        rows.append(row("modes", [n, *k.flat, *m.flat], want, scales, measured, route="X"))
    return rows


def pulse_rows(rng: np.random.Generator) -> list[str]:
    """Shape values use Duhamel quadrature, independent of the Rust closed forms."""
    rows = []
    for name in ("half_sine_pulse_response", "triangular_pulse_response"):
        for i in range(10):
            args = [
                float(np.float32(v))
                for v in (
                    rng.uniform(0.5, 5),
                    [0, 0.05, 1, 2][i % 4],
                    rng.uniform(0.1, 2),
                    rng.uniform(0.1, 3),
                )
            ]
            w, z, td, t = map(mp.mpf, args)

            def load(s: _mpf, duration: _mpf = td, shape: str = name) -> _mpf:
                """Unit-static-deflection pulse with zero force after its duration."""
                if s > duration:
                    return mp.mpf(0)
                return (
                    mp.sin(mp.pi * s / duration)
                    if shape == "half_sine_pulse_response"
                    else 1 - abs(mp.fmul(2, s) / duration - 1)
                )

            want = F.duhamel(w, z, load, t, [td / 2, td])
            # No float mirror exists for these shapes. Use the spec's minimum k, not a fitted bound.
            r = mp.pi / (w * td)
            rd = 1 / mp.sqrt((1 - r * r) ** 2 + (2 * z * r) ** 2)
            scale = (1 + min(rd, w * td)) * max(1, w)
            rows.append(row(name, args, want, [scale] * 2, [want, want], route="S"))
    return rows


def main() -> None:
    """Reproduce all supplemental points, or check their committed bytes."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    options = parser.parse_args()
    rng = np.random.default_rng(20261231)
    with mp.workdps(60):
        rows = scalar_rows(rng) + history_rows(rng) + mode_rows(rng) + pulse_rows(rng)
    header = (
        f"# generator: tools/sverif/closure_points.py; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; "
        f"scipy {importlib.import_module('scipy').__version__}; "
        f"Python {sys.version.split()[0]}; 60 digits\n"
        "# function inputs oracle spec-scales k32 k64 route precision (tab-separated)\n"
    )
    content = header + "\n".join(rows) + "\n"
    if options.check:
        if OUT.read_text() != content:
            message = "supplemental independent points differ; regenerate explicitly"
            raise ValueError(message)
    else:
        OUT.write_text(content)
    print(f"supplemental independent points: {len(rows)}; 1000 scipy systems")


if __name__ == "__main__":
    main()
