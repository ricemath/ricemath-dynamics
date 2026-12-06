"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/, values from tools/oracle.

Run from the repository root: python3 tools/sverif/fresh_points.py [--upstream-src PATH]
Inputs are rounded to f32 first, so one row serves the f32 and the f64 test.
"""

import argparse
import datetime
import importlib
import os
import random
import struct
import sys

import mpmath as mp

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "tools", "oracle"))
F = importlib.import_module("formulas")


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


def fmt(v):
    return f"{float(v):.17g}"


def fixture_inputs():
    """Return the set of (function, rounded args) of both fixture files, f64 and f32 rounding."""
    seen = set()
    for name in ("cases.tsv", "cases_f32.tsv"):
        with open(os.path.join(ROOT, "tests", "fixtures", name)) as fh:
            for line in fh:
                if line.startswith(("#", "function")):
                    continue
                c = line.rstrip("\n").split("\t")
                try:
                    a = tuple(float(v) for v in c[3].split(","))
                except ValueError:
                    continue
                seen.add((c[0], a))
                seen.add((c[0], tuple(f32(v) for v in a)))
    return seen


def load_upstream(path):
    """Return (name, scipy.linalg, numpy) or (none, None, None)."""
    if not path:
        return "none", None, None
    sys.path.insert(0, path)
    try:
        sl = importlib.import_module("scipy.linalg")
        np = importlib.import_module("numpy")
    except ImportError:
        print("SKIPPED: scipy/numpy not importable from the upstream path")
        return "none", None, None
    return "scipy-expm", sl, np


class Collector:
    def __init__(self, seen, rng, sl, np):
        self.seen = seen
        self.rng = rng
        self.sl = sl
        self.np = np
        self.rows = []

    def u(self, lo, hi):
        return self.rng.uniform(lo, hi)

    def add(self, fn, args, vals, upv="-"):
        args = tuple(f32(a) for a in args)
        if (fn, args) in self.seen:
            return
        self.rows.append((fn, args, vals(*[mp.mpf(a) for a in args]), upv))

    def upstream_free(self, a32):
        if self.sl is None:
            return "-"
        w, zz, u0, v0, t = a32
        np = self.np
        x = self.sl.expm(np.array([[0, 1], [-w * w, -2 * zz * w]]) * t) @ np.array([u0, v0])
        return ",".join(fmt(v) for v in (x[0], x[1], -2 * zz * w * x[1] - w * w * x[0]))

    def free(self):
        # (omega, zeta, u0, v0, t): both sides of zeta = 1, zero and large damping.
        for z in (0.0, 0.05, 1.0 - 2.0**-24, 1.0, 1.0 + 1e-6, 2.0, 50.0):
            for _ in range(2):
                args = (self.u(0.3, 40), z, self.u(-2, 2), self.u(-3, 3), self.u(0.01, 6))
                upv = self.upstream_free(tuple(f32(a) for a in args))
                self.add("free_response", args, F.free, upv)

    def simple(self):
        for z, r in ((0.02, 0.9137), (0.3, 1.0), (0.7, 0.4321), (0.01, 1.0001), (0.0, 0.5), (1.0, 7.25)):
            self.add("harmonic_response", (z, r), F.harmonic)
        for z in (0.0123, 0.2718, 0.7070, 0.7072, 1.5):
            self.add("resonance_peak", (z,), F.peak)
        for z in (0.0, 0.07, 1.0, 3.0):
            self.add("step_response", (self.u(0.5, 30), z, self.u(0.01, 5)), F.step_r)

    def identification(self):
        for _ in range(4):
            args = (self.u(0, 2), self.u(0, 0.02), self.u(0.5, 60))
            self.add("rayleigh_ratio", args, lambda a0, a1, w: [a0 / (2 * w) + a1 * w / 2])
        for c in (1, 3, 8, 20):
            u1 = self.u(0.5, 4)
            self.add("zeta_from_decay", (u1, u1 * self.u(0.05, 0.95), float(c)), lambda a, b, n: [F.decay(a, b, int(n))])
        for _ in range(4):
            f1 = self.u(0.5, 30)
            self.add("zeta_from_half_power", (f1, f1 * self.u(1.0005, 1.9)), lambda a, b: [F.half_power(a, b)])
        for _ in range(4):
            w1 = self.u(0.5, 10)
            args = (w1, self.u(0.005, 0.1), w1 * self.u(1.2, 8), self.u(0.005, 0.1))
            self.add("rayleigh_coefficients", args, lambda wi, zi, wj, zj: F.rayleigh(wi, wj, zi, zj))


def write(path, rows, up):
    with open(path, "w") as fh:
        fh.write(f"# generator: tools/sverif/fresh_points.py {datetime.date.today().isoformat()} mpmath {mp.__version__} upstream {up}\n")
        fh.write("# function<TAB>inputs (f32 exact)<TAB>oracle values (17 digits)<TAB>upstream values or -\n")
        fh.writelines(
            f"{fn}\t{','.join(fmt(a) for a in args)}\t{','.join(fmt(v) for v in vals)}\t{upv}\n"
            for fn, args, vals, upv in rows
        )


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=os.path.join(ROOT, "tests", "sverif", "generated", "fresh_points.tsv"))
    opt = ap.parse_args()
    up, sl, np = load_upstream(opt.upstream_src)
    col = Collector(fixture_inputs(), random.Random(20261206), sl, np)
    with mp.workdps(60):
        col.free()
        col.simple()
        col.identification()
    write(opt.out, col.rows, up)
    print("rows:", len(col.rows))


main()
