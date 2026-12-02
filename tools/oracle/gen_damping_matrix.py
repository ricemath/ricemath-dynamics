"""Generate damping matrix O/X fixtures and numpy mirror bounds; no crate calls."""

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy


def values(f: type, n: int) -> tuple:
    """Return rounded mass, stiffness, mass-normalized modes and squared frequencies."""
    mass = mp.matrix(n)
    stiff = mp.matrix(n)
    for i in range(n):
        for j in range(n):
            mass[i, j] = i + 2 if i == j else mp.mpf(1) / 10
            stiff[i, j] = 5 + i if i == j else mp.mpf(-1) / 3
    lower = mp.cholesky(mass)
    w, v = mp.eigsy(lower**-1 * stiff * (lower.T) ** -1)
    phi = (lower.T) ** -1 * v
    for j in range(n):
        peak = max(abs(phi[i, j]) for i in range(n))
        sign = next(phi[i, j] for i in range(n) if 2 * abs(phi[i, j]) >= peak)
        if sign < 0:
            for i in range(n):
                phi[i, j] = -phi[i, j]
    return (
        *(np.array(a.tolist(), dtype=f) for a in (mass, stiff, phi)),
        np.array(list(w), dtype=f),
    )


def mirror(
    f: type, inputs: tuple, state: tuple
) -> tuple:
    """Evaluate ordered scalar products in the target type."""
    m, p, w, z = inputs
    mirrors, oracle = state
    n = len(w)
    work = np.zeros((n, n), dtype=f)
    for i in range(n):
        for j in range(n):
            for r in range(n):
                work[i, j] += m[i, r] * p[r, j]
    for i in range(n):
        for col in range(n):
            for j in range(n):
                mirrors[1][i, col] += work[i, j] * (f(2) * z[j] * np.sqrt(w[j])) * work[col, j]
    mirrors[1] = (mirrors[1] + mirrors[1].T) / f(2)
    ratios = []
    for j in range(n):
        total = f(0)
        for i in range(n):
            cp = f(0)
            for col in range(n):
                cp += f(float(oracle[1][i, col])) * p[col, j]
            total += p[i, j] * cp
        ratios.append(total / (f(2) * np.sqrt(w[j])))
    return mirrors, ratios


def generate(f: type) -> list:
    """Return rows; bounds are four times mirror error, rounded up to a power of two."""
    rows = []
    for n in range(1, 5):
        m, k, p, w = values(f, n)
        z = np.array([0.02 * j for j in range(n)], dtype=f)
        a, b = f(-0.1), f(0.03)
        mm, kk, pp = (mp.matrix(x.astype(float).tolist()) for x in (m, k, p))
        d = mp.diag(
            [2 * mp.mpf(float(zz)) * mp.sqrt(float(ww)) for zz, ww in zip(z, w, strict=True)]
        )
        oracle = [mp.mpf(float(a)) * mm + mp.mpf(float(b)) * kk, mm * pp * d * pp.T * mm.T]
        mirrors = [a * m + b * k, np.zeros((n, n), dtype=f)]
        mirrors, ratios = mirror(f, (m, p, w, z), (mirrors, oracle))
        cross = [
            float(a) * m.astype(float) + float(b) * k.astype(float),
            m.astype(float)
            @ p.astype(float)
            @ np.diag(2 * z.astype(float) * np.sqrt(w.astype(float)))
            @ p.astype(float).T
            @ m.astype(float).T,
        ]
        ratio_c = np.array(oracle[1].tolist(), dtype=f)
        # Ratios use the rounded damping matrix as input, independently evaluated at 60 digits.
        ratio_o = pp.T * mp.matrix(ratio_c.astype(float).tolist()) * pp
        inputs = [
            np.concatenate(([a, b], m.flat, k.flat)),
            np.concatenate((m.flat, p.T.flat, w, z)),
            np.concatenate((ratio_c.flat, p.T.flat, w)),
        ]
        names = ["rayleigh_damping_matrix", "modal_damping_matrix", "modal_damping_ratios"]
        for t, name in enumerate(names):
            out = (
                [ratio_o[j, j] / (2 * mp.sqrt(float(w[j]))) for j in range(n)]
                if t == 2
                else list(oracle[t])
            )
            measured = ratios if t == 2 else list(mirrors[t].flat)
            x = (
                list(
                    np.diag(p.astype(float).T @ ratio_c.astype(float) @ p.astype(float))
                    / (2 * np.sqrt(w.astype(float)))
                )
                if t == 2
                else list(cross[t].flat)
            )
            scale = float(max(z) + 1) if t == 2 else max(float(abs(v)) for v in out) or 1.0
            err = max(abs(float(v) - float(o)) for v, o in zip(measured, out, strict=True)) / (
                np.finfo(f).eps * scale
            )
            bound = max(16, 2 ** math.ceil(math.log2(4 * err))) if err else 16
            args = ",".join(str(float(v)) for v in inputs[t])
            rows.extend(
                [
                    name,
                    "-",
                    str(n),
                    args,
                    "-",
                    str(index),
                    "-",
                    str(float(out[index])),
                    str(scale),
                    str(bound),
                    str(float(x[index])),
                ]
                for index in sorted({0, len(out) - 1})
            )
    return rows


def main() -> None:
    """Write both types with reproducible metadata and explicit generation date."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    root = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    for f, suffix in ((np.float64, ""), (np.float32, "_f32")):
        header = (f"# gen_damping_matrix.py v1; {date}; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                  f"scipy {scipy.__version__}; precision 60 digits\n")
        header += ("# O: rounded inputs; X: numpy float64 matmul; scale=max abs C (zero:1), "
                   "ratios=max zeta+1; k=power2 >= max(16,4 mirror error/(eps scale))\n")
        text = header + "function\tmethod\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx\n"
        (root / f"damping_matrix{suffix}.tsv").write_text(
            text + "\n".join("\t".join(row) for row in generate(f)) + "\n"
        )


if __name__ == "__main__":
    main()
