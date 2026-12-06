"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/, values from tools/oracle.

Run from the repository root: python3 tools/sverif/fresh_points.py [--upstream-src PATH]
Inputs are rounded to f32 first, so one row serves the f32 and the f64 test.
"""
import argparse
import datetime
import os
import random
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "tools", "oracle"))
import mpmath as mp  # noqa: E402
import formulas as F  # noqa: E402

mp.mp.dps = 60


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


def fixture_inputs():
    """Return the set of (function, rounded args) of both fixture files, f64 and f32 rounding."""
    seen = set()
    for name in ("cases.tsv", "cases_f32.tsv"):
        with open(os.path.join(ROOT, "tests", "fixtures", name)) as fh:
            for line in fh:
                if line.startswith("#") or line.startswith("function"):
                    continue
                c = line.rstrip("\n").split("\t")
                try:
                    a = tuple(float(v) for v in c[3].split(","))
                except ValueError:
                    continue
                seen.add((c[0], a))
                seen.add((c[0], tuple(f32(v) for v in a)))
    return seen


def fmt(v):
    return "%.17g" % float(v)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=os.path.join(ROOT, "tests", "sverif", "generated", "fresh_points.tsv"))
    opt = ap.parse_args()
    up = "none"
    if opt.upstream_src:
        sys.path.insert(0, opt.upstream_src)
        try:
            import scipy.linalg as sl
            import numpy as np
            up = "scipy-expm"
        except ImportError:
            print("SKIPPED: scipy/numpy not importable from the upstream path")
    rng = random.Random(20261206)
    seen = fixture_inputs()
    rows = []

    def add(fn, args, vals, upv="-"):
        args = tuple(f32(a) for a in args)
        if (fn, args) in seen:
            return
        rows.append((fn, args, vals(*[mp.mpf(a) for a in args]), upv))

    u = lambda lo, hi: rng.uniform(lo, hi)
    # free_response (omega, zeta, u0, v0, t): both sides of zeta = 1, zero and large damping.
    for z in (0.0, 0.05, 1.0 - 2.0**-24, 1.0, 1.0 + 1e-6, 2.0, 50.0):
        for _ in range(2):
            args = (u(0.3, 40), z, u(-2, 2), u(-3, 3), u(0.01, 6))
            a32 = tuple(f32(a) for a in args)
            upv = "-"
            if up == "scipy-expm":
                w, zz, u0, v0, t = a32
                x = sl.expm(np.array([[0, 1], [-w * w, -2 * zz * w]]) * t) @ np.array([u0, v0])
                upv = ",".join(fmt(v) for v in (x[0], x[1], -2 * zz * w * x[1] - w * w * x[0]))
            add("free_response", args, lambda w, z, u0, v0, t: F.free(w, z, u0, v0, t), upv)
    # harmonic_response (zeta, r): inside, near r = 1, r = 0, large r.
    for z, r in [(0.02, 0.9137), (0.3, 1.0), (0.7, 0.4321), (0.01, 1.0001), (0.0, 0.5), (1.0, 7.25)]:
        add("harmonic_response", (z, r), F.harmonic)
    # resonance_peak (zeta): both sides of 1/sqrt(2).
    for z in (0.0123, 0.2718, 0.7070, 0.7072, 1.5):
        add("resonance_peak", (z,), F.peak)
    # step_response (omega, zeta, t).
    for z in (0.0, 0.07, 1.0, 3.0):
        add("step_response", (u(0.5, 30), z, u(0.01, 5)), F.step_r)
    # rayleigh_ratio (a0, a1, omega) = a0 / (2 omega) + a1 omega / 2.
    for _ in range(4):
        add("rayleigh_ratio", (u(0, 2), u(0, 0.02), u(0.5, 60)), lambda a0, a1, w: [a0 / (2 * w) + a1 * w / 2])
    # zeta_from_decay (u_first, u_last, cycles); the cycles column is an integer.
    for c in (1, 3, 8, 20):
        u1 = u(0.5, 4)
        add("zeta_from_decay", (u1, u1 * u(0.05, 0.95), float(c)), lambda a, b, n: [F.decay(a, b, int(n))])
    # zeta_from_half_power (f1, f2).
    for _ in range(4):
        f1 = u(0.5, 30)
        add("zeta_from_half_power", (f1, f1 * u(1.0005, 1.9)), lambda a, b: [F.half_power(a, b)])
    # rayleigh_coefficients (w1, z1, w2, z2) -> a0, a1.
    for _ in range(4):
        w1 = u(0.5, 10)
        add("rayleigh_coefficients", (w1, u(0.005, 0.1), w1 * u(1.2, 8), u(0.005, 0.1)),
            lambda wi, zi, wj, zj: F.rayleigh(wi, wj, zi, zj))
    with open(opt.out, "w") as fh:
        fh.write("# generator: tools/sverif/fresh_points.py %s mpmath %s upstream %s\n"
                 % (datetime.date.today().isoformat(), mp.__version__, up))
        fh.write("# function<TAB>inputs (f32 exact)<TAB>oracle values (17 digits)<TAB>upstream values or -\n")
        for fn, args, vals, upv in rows:
            fh.write("%s\t%s\t%s\t%s\n" % (fn, ",".join(fmt(a) for a in args), ",".join(fmt(v) for v in vals), upv))
    print("rows:", len(rows))


main()
