"""Write tests/fixtures/cases.tsv, cases_f32.tsv, records.tsv and MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):
    nice -n 10 python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import sys
import warnings

import mpmath as mp
import numpy as np
import scipy
from scipy import linalg as sla
from scipy import optimize, signal
from scipy.integrate import solve_ivp

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "method", "case", "args", "record", "index", "error", "o", "scale", "k",
           "x"]
TAU = 2 * math.pi
DT = 0.01
SAMPLES = (0, 1, 2, 50)


def pow2ceil(v: float) -> float:
    """Return the smallest power of two at least v (v > 0)."""
    return 2.0 ** math.ceil(math.log2(v))


def text(v: float) -> str:
    """Return the shortest round-trip text of a float64 value."""
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


# ---- records -------------------------------------------------------------------------------


def make_records() -> dict[str, list[float]]:
    """Return the input records (mpmath values of the stated formulas, rounded to float64)."""
    recs: dict[str, list[float]] = {}
    q = []
    for i in range(600):
        t = mp.mpf(i) * mp.mpf(DT)
        env = (t / mp.mpf("1.5")) ** 2 * mp.exp(2 * (1 - t / mp.mpf("1.5")))
        s = (mp.sin(2 * mp.pi * mp.mpf("1.3") * t)
             + mp.mpf("0.6") * mp.sin(2 * mp.pi * mp.mpf("3.7") * t + mp.mpf("0.4"))
             + mp.mpf("0.3") * mp.sin(2 * mp.pi * mp.mpf("0.45") * t + mp.mpf("1.1")))
        q.append(float(3 * env * s))
    recs["quake"] = q
    recs["sine"] = [float(mp.sin(2 * mp.pi * mp.mpf(i) * mp.mpf(DT) / mp.mpf("0.8")))
                    for i in range(300)]
    recs["zero"] = [0.0] * 401
    recs["unit"] = [1.0] * 201
    return recs


RECORDS = make_records()


# ---- the writer of one file ----------------------------------------------------------------


class Writer:
    """Collects the rows of one file and the measurements of its header."""

    def __init__(self, dtype: type) -> None:
        """Start an empty file for the type."""
        self.dtype = dtype
        self.m = mi.Mirror(dtype)
        self.eps = float(np.finfo(dtype).eps)
        self.rows: list[list[str]] = []
        self.worst: dict[str, float] = {}
        self.os_diff = 0.0
        self.os_rows = 0
        self.x_dropped = 0

    def r(self, v: float) -> float:
        """Round an input to the type (exact as float64)."""
        return float(self.dtype(v))

    def rec(self, name: str, n: int) -> list[float]:
        """Return the first n values of a record, rounded to the type."""
        return [self.r(v) for v in RECORDS[name][:n]]

    def note_s(self, o: mp.mpf, s: mp.mpf, scale: float, agree: float) -> None:
        """Compare route O with route S; stop when they differ by more than agree * scale."""
        d = float(abs(o - s)) / scale if scale > 0 else float(abs(o - s))
        self.os_diff = max(self.os_diff, d)
        self.os_rows += 1
        if d > agree:
            msg = f"routes O and S differ: {o} {s} (relative {d:.3e})"
            raise ValueError(msg)

    def add(self, key: tuple, args: list[float], o: mp.mpf, scale: float,
            *rest: float | None) -> None:
        """Add one value row: key = (function, method, case, record, index).

        rest is (mirror,) or (mirror, x): the mirror value, then the optional route X value.

        Route X is kept when |x - o| <= 1e-6 (scale + |o|); for newmark and central_difference
        (other methods than route X) when |x - o| <= 0.1 scale.
        """
        function, method, case, record, index = key
        mirror = rest[0]
        x = rest[1] if len(rest) > 1 else None
        of = float(o)
        if not math.isfinite(of):
            msg = f"oracle not finite: {key}"
            raise ValueError(msg)
        scale = float(scale)
        if not scale > 0:
            scale = 1.0
        err = abs(float(mirror or 0.0) - of) / (self.eps * scale)
        if not math.isfinite(err):
            msg = f"mirror not finite: {key} {mirror}"
            raise ValueError(msg)
        tag = f"{function} {method}"
        self.worst[tag] = max(self.worst.get(tag, 0.0), err)
        k = max(16.0, pow2ceil(4 * err)) if err > 0 else 16.0
        xs = "-"
        if x is not None and math.isfinite(x):
            coarse = function in ("newmark", "central_difference")
            limit = 0.1 * scale if coarse else 1e-6 * (scale + abs(of))
            if abs(x - of) <= limit:
                xs = text(x)
            else:
                self.x_dropped += 1
        self.rows.append([function, method, case, ",".join(text(a) for a in args), record,
                          str(index), "-", text(of), text(scale), text(k), xs])

    def error_row(self, key: tuple, args: list[float], error: str) -> None:
        """Add one error row."""
        function, method, case, record = key
        self.rows.append([function, method, case, ",".join(text(a) for a in args), record,
                          "0", error, "nan", "nan", "nan", "-"])


# ---- system and free vibration -------------------------------------------------------------


def gen_system(w: Writer) -> None:
    """Rows of Sdof::from_mass_stiffness (method mks) and Sdof::from_period (method period)."""
    mks = [(1.0, 1.0, 0.0), (2.0, 800.0, 4.0), (1000.0, 4e6, 6000.0), (1e-3, 39.47841760435743,
           0.002), (1.0, 1.0, 2.0), (3.0, 12.0, 50.0), (5e-30, 2e-28, 1e-29), (7.0, 3.0, 9.165)]
    for i, (m, k, c) in enumerate(mks):
        args = [w.r(m), w.r(k), w.r(c)]
        o = fo.sdof(*(fo.mpf(a) for a in args))
        mv = w.m.sdof(*args)
        for j in range(4):
            sc = abs(float(o[j]))
            if j == 3 and o[3] > 0:
                sc = max(sc, float(o[0] ** 2 / o[3]))
            w.add(("sdof", "mks", f"s{i}", "-", j), args, o[j], sc, mv[j])
    for bad, name in [((0.0, 1.0, 0.0), "m"), ((1.0, -1.0, 0.0), "k"),
                      ((1.0, 1.0, math.nan), "c"), ((math.inf, 1.0, 0.0), "m")]:
        w.error_row(("sdof", "mks", f"bad_{name}", "-"), list(bad), f"InvalidInput:{name}")
    for i, (per, z) in enumerate([(0.5, 0.05), (2.0, 0.0), (1e-3, 0.02), (7.3, 1.5)]):
        args = [w.r(per), w.r(z)]
        o = 2 * mp.pi / fo.mpf(args[0])
        w.add(("sdof", "period", f"p{i}", "-", 0), args, o, abs(float(o)),
              w.m.omega_from_period(args[0]))
    w.error_row(("sdof", "period", "bad_period", "-"), [0.0, 0.05], "InvalidInput:period")
    w.error_row(("sdof", "period", "bad_zeta", "-"), [1.0, -0.1], "InvalidInput:zeta")


def free_scale(wv: float, z: float, u0: float, v0: float, t: float) -> list[float]:
    """Return the scales of u, v, a of a free vibration row."""
    big = abs(u0) + abs(v0) / wv
    grow = 1 + wv * t
    return [big * grow, (wv + 2 * z * wv) * big * grow, (wv * wv + 2 * z * wv * wv) * big * grow]


def gen_free(w: Writer) -> None:
    """Rows of free_response."""
    zetas = [0.0, 0.02, 0.3, 0.999999, 1 - 2.0**-40, 1.0, 1 + 1e-9, 1.5, 50.0, 1e4]
    n = 0
    for z0 in zetas:
        for w0, ts in [(TAU, [0.0, 0.01, 0.37, 2.5, 100.0]), (40.0, [0.01, 0.37, 100.0]),
                       (0.3, [0.37, 30.0])]:
            for u0, v0 in [(1.0, 0.0), (0.3, -2.5)]:
                for t0 in ts:
                    args = [w.r(a) for a in (w0, z0, u0, v0, t0)]
                    mpa = [fo.mpf(a) for a in args]
                    o = fo.free(*mpa)
                    s = fo.free_s(*mpa)
                    sc = free_scale(*args)
                    mv = w.m.free(*args)
                    a = np.array([[0.0, 1.0], [-args[0] ** 2, -2 * args[1] * args[0]]])
                    xv = sla.expm(a * args[4]) @ np.array([args[2], args[3]])
                    xs = [xv[0], xv[1], -2 * args[1] * args[0] * xv[1] - args[0] ** 2 * xv[0]]
                    for j in range(3):
                        w.note_s(o[j], s[j], sc[j], 1e-40)
                        w.add(("free_response", "-", f"f{n}", "-", j), args, o[j], sc[j], mv[j],
                              float(xs[j]))
                    n += 1
    for args, name in [([TAU, 0.05, 1.0, 0.0, -1.0], "t"), ([TAU, 0.05, math.nan, 0.0, 1.0], "u0"),
                       ([TAU, 0.05, 1.0, math.inf, 1.0], "v0"), ([0.0, 0.05, 1.0, 0.0, 1.0],
                                                                  "omega"),
                       ([TAU, -0.5, 1.0, 0.0, 1.0], "zeta")]:
        w.error_row(("free_response", "-", f"bad_{name}", "-"), args, f"InvalidInput:{name}")


# ---- harmonic and pulses -------------------------------------------------------------------


def gen_harmonic(w: Writer) -> None:
    """Rows of harmonic_response and resonance_peak."""
    n = 0
    for z0 in [0.0, 0.01, 0.05, 0.2, 0.7071, 1.0, 3.0]:
        for r0 in [0.0, 0.3, 0.99, 1.0, 1.01, 2.5, 100.0, 1e6]:
            args = [w.r(z0), w.r(r0)]
            if args[0] == 0 and args[1] == 1:
                w.error_row(("harmonic_response", "-", "resonance", "-"), args,
                            "InvalidInput:r")
                continue
            mpa = [fo.mpf(a) for a in args]
            o, s = fo.harmonic(*mpa), fo.harmonic_s(*mpa)
            mv = w.m.harmonic(*args)
            h = 1 / complex(1 - args[1] ** 2, 2 * args[0] * args[1])
            xs = [abs(h), -np.angle(h), abs(args[1] * h), abs(args[1] ** 2 * h),
                  abs(complex(1, 2 * args[0] * args[1]) * h)]
            for j in range(5):
                sc = abs(float(o[j])) if j != 1 else math.pi
                w.note_s(o[j], s[j], sc if sc > 0 else 1.0, 1e-45)
                w.add(("harmonic_response", "-", f"h{n}", "-", j), args, o[j], sc, mv[j],
                      float(xs[j]))
            n += 1
    for args, name in [([-0.1, 1.0], "zeta"), ([0.05, -1.0], "r"), ([0.05, math.nan], "r")]:
        w.error_row(("harmonic_response", "-", f"bad_{name}", "-"), args, f"InvalidInput:{name}")
    for i, z0 in enumerate([0.01, 0.05, 0.3, 0.7, 0.70710678, 0.8, 2.0]):
        args = [w.r(z0)]
        o, s = fo.peak(fo.mpf(args[0])), fo.peak_s(fo.mpf(args[0]))
        mv = w.m.peak(args[0])
        zx = args[0]
        res = optimize.minimize_scalar(lambda r, zx=zx: -1 / math.hypot(1 - r * r, 2 * zx * r),
                                       bounds=(0.0, 1.0), method="bounded",
                                       options={"xatol": 1e-10})
        xs = [float(res.x), float(-res.fun)] if o[0] > 0 else [0.0, 1.0]
        for j in range(2):
            sc = abs(float(o[j])) or 1.0
            if j == 0 and o[0] > 0:
                sc = max(sc, 1 / float(o[0]))
            w.note_s(o[j], s[j], sc, 1e-30)
            w.add(("resonance_peak", "-", f"p{i}", "-", j), args, o[j], sc, mv[j], xs[j])
    w.error_row(("resonance_peak", "-", "bad_zeta", "-"), [0.0], "InvalidInput:zeta")


def pulse_x(kind: str, args: list[float]) -> list[float]:
    """Return route X of a pulse row: solve_ivp (DOP853, rtol 1e-12) of the equation."""
    wv, z, *rest = args
    t = rest[-1]
    if t == 0:
        return [0.0, 0.0]

    def load(x: float) -> float:
        if kind == "step_response":
            return 1.0
        if kind == "rectangular_pulse_response":
            return 1.0 if x <= rest[0] else 0.0
        return min(x / rest[0], 1.0)

    def rhs(x: float, y: list[float]) -> list[float]:
        return [y[1], wv * wv * (load(x) - y[0]) - 2 * z * wv * y[1]]

    sol = solve_ivp(rhs, (0.0, t), [0.0, 0.0], method="DOP853", rtol=1e-12, atol=1e-14,
                    max_step=min(rest[0] if len(rest) > 1 else t, t) / 4)
    return [float(sol.y[0, -1]), float(sol.y[1, -1])]


def gen_pulses(w: Writer) -> None:
    """Rows of step_response, rectangular_pulse_response, ramp_step_response."""
    times = [0.0, 1e-4, 0.3, 0.5, 1.7, 20.0]
    n = 0
    for z0 in [0.0, 0.05, 1.0, 2.0]:
        for kind, extras in [("step_response", [None]), ("rectangular_pulse_response",
                                                         [0.25, 1.2]),
                             ("ramp_step_response", [0.1, 2.0])]:
            for e in extras:
                for t0 in times:
                    raw = [TAU, z0] + ([] if e is None else [e]) + [t0]
                    args = [w.r(a) for a in raw]
                    mpa = [fo.mpf(a) for a in args]
                    wv, t = args[0], args[-1]
                    if kind == "step_response":
                        o = fo.step_r(*mpa)
                        mv = w.m.step_r(*args)
                        cuts: list[float] = []
                    elif kind == "rectangular_pulse_response":
                        o = fo.rect_r(*mpa)
                        mv = w.m.rect_r(*args)
                        cuts = [args[2]]
                    else:
                        o = fo.ramp_r(*mpa)
                        mv = w.m.ramp_r(*args)
                        cuts = [args[2]]
                    sc = [1 + wv * t, max(wv, 1 / args[2] if e else wv) * (1 + wv * t)]
                    if w.dtype is np.float64 and t > 0:
                        td = mpa[2] if e else None
                        load = pulse_load(kind, td)
                        grid = [mp.mpf(j) / 2 for j in range(1, int(2 * t) + 1)]
                        with mp.workdps(40):
                            s = fo.duhamel(mpa[0], mpa[1], load, mpa[-1], cuts + grid)
                        for j in range(2):
                            w.note_s(o[j], s[j], sc[j], 1e-25)
                    xs = pulse_x(kind, args)
                    for j in range(2):
                        w.add((kind, "-", f"q{n}", "-", j), args, o[j], sc[j], mv[j], xs[j])
                    n += 1
    w.error_row(("step_response", "-", "bad_t", "-"), [TAU, 0.05, -1.0], "InvalidInput:t")
    w.error_row(("rectangular_pulse_response", "-", "bad_td", "-"), [TAU, 0.05, 0.0, 1.0],
                "InvalidInput:td")
    w.error_row(("ramp_step_response", "-", "bad_tr", "-"), [TAU, 0.05, -1.0, 1.0],
                "InvalidInput:tr")


def pulse_load(kind: str, td: mp.mpf | None) -> object:
    """Return the load function of a pulse (per unit static force)."""
    if kind == "step_response":
        return lambda _x: mp.mpf(1)
    if kind == "rectangular_pulse_response":
        return lambda x: mp.mpf(1) if x <= td else mp.mpf(0)
    return lambda x: min(x / td, mp.mpf(1))


# ---- time stepping -------------------------------------------------------------------------

# Each time-history case holds: the case name, omega, zeta, u0, v0, the record name, n.
HISTORY = [
    ("free0", TAU, 0.0, 1.0, 0.0, "zero", 401),
    ("free5", TAU, 0.05, 1.0, -0.5, "zero", 401),
    ("sine", TAU * 1.25, 0.02, 0.0, 0.0, "sine", 300),
    ("quake05", TAU / 0.5, 0.05, 0.0, 0.0, "quake", 600),
    ("quake2", TAU / 2.0, 0.05, 0.01, 0.0, "quake", 600),
    ("unit", 10.0, 0.1, 0.0, 0.0, "unit", 201),
]
STIFF = ("stiff", TAU / 0.005, 0.05, 0.0, 0.0, "quake", 200)
EXTRA_EXACT = [("long", TAU / 10.0, 0.05, 0.0, 0.0, "quake", 600),
               ("over", 10.0, 1.5, 0.2, 0.0, "unit", 201)]


def history_rows(w: Writer, label: tuple, case: tuple, routes: tuple, args: list[float]) -> None:
    """Add the rows of one time history: SAMPLES, n/2 and n-1, each component."""
    fname, method = label
    name, wv, _z, _u0, _v0, record, n = case
    o_route, s_route, mirror, xs = routes
    idx = sorted({*SAMPLES, n // 2, n - 1})
    sc = []
    for c in range(3):
        big = max(abs(float(r[c])) for r in o_route)
        sc.append(big)
    for i in idx:
        grow = 1 + wv * i * args_dt(args, fname)
        for c in range(3):
            scale = sc[c] * grow
            if s_route is not None:
                w.note_s(o_route[i][c], s_route[i][c], scale, 1e-40)
            x = None if xs is None or c == 2 else float(xs[i][c])
            w.add((fname, method, name, record, 3 * i + c), args, o_route[i][c], scale,
                  mirror[i][c], x)


def args_dt(args: list[float], fname: str) -> float:
    """Return the dt argument of a time history row."""
    return args[4] if fname == "newmark" else args[2]


def lsim(wv: float, z: float, dt: float, p: list[float], init: tuple) -> list[list[float]]:
    """Return route X of a time history: scipy.signal.lsim (linear interpolation of p)."""
    sys_ = signal.StateSpace([[0.0, 1.0], [-wv * wv, -2 * z * wv]], [[0.0], [1.0]],
                             np.eye(2), [[0.0], [0.0]])
    t = np.arange(len(p)) * dt
    _, y, _ = signal.lsim(sys_, np.array(p), t, X0=np.array(init), interp=True)
    return [[float(y[i, 0]), float(y[i, 1])] for i in range(len(p))]


def gen_newmark(w: Writer) -> None:
    """Rows of newmark (method average: gamma 1/2, beta 1/4; linear: gamma 1/2, beta 1/6)."""
    for method, g, be in [("average", 0.5, 0.25), ("linear", 0.5, 1.0 / 6.0)]:
        cases = [*HISTORY, STIFF] if method == "average" else HISTORY
        for case in cases:
            name, wv, z, u0, v0, record, n = case
            args = [w.r(a) for a in (wv, z, g, be, DT, u0, v0)] + [float(n)]
            mpa = [fo.mpf(a) for a in args[:7]]
            p = w.rec(record, n)
            pm = [fo.mpf(v) for v in p]
            o = fo.newmark(mpa[:4], mpa[4], pm, (mpa[5], mpa[6]))
            s = fo.newmark_s(mpa[:4], mpa[4], pm, (mpa[5], mpa[6]))
            mv = w.m.newmark(args[:4], args[4], p, (args[5], args[6]))
            xs = lsim(args[0], args[1], args[4], p, (args[5], args[6]))
            history_rows(w, ("newmark", method), (name, *case[1:]), (o, s, mv, xs), args)
    base = [TAU, 0.05, 0.5, 0.25, DT, 0.0, 0.0, 10.0]
    for i, name, val in [(4, "dt", 0.0), (2, "gamma", -1.0), (3, "beta", 0.0),
                         (5, "u0", math.nan), (7, "p", 0.0)]:
        args = list(base)
        args[i] = val
        w.error_row(("newmark", "average", f"bad_{name}", "quake"), args, f"InvalidInput:{name}")
    w.error_row(("newmark", "average", "short_out", "quake"), base, "InvalidInput:out")


def gen_central(w: Writer) -> None:
    """Rows of central_difference."""
    nyq = ("nyquist", 1.99 / DT, 0.0, 1.0, 0.0, "zero", 401)
    for case in [*HISTORY, nyq]:
        _name, wv, z, u0, v0, record, n = case
        args = [w.r(a) for a in (wv, z, DT, u0, v0)] + [float(n)]
        mpa = [fo.mpf(a) for a in args[:5]]
        p = w.rec(record, n)
        pm = [fo.mpf(v) for v in p]
        o = fo.central(*mpa[:3], pm, (mpa[3], mpa[4]))
        s = fo.central_s(*mpa[:3], pm, (mpa[3], mpa[4]))
        mv = w.m.central(*args[:3], p, (args[3], args[4]))
        xs = lsim(args[0], args[1], args[2], p, (args[3], args[4]))
        history_rows(w, ("central_difference", "-"), case, (o, s, mv, xs), args)
    w.error_row(("central_difference", "-", "unstable", "quake"),
                [TAU / 0.005, 0.05, DT, 0.0, 0.0, 10.0], "Unstable")
    w.error_row(("central_difference", "-", "bad_dt", "quake"),
                [TAU, 0.05, -DT, 0.0, 0.0, 10.0], "InvalidInput:dt")
    w.error_row(("central_difference", "-", "short_out", "quake"),
                [TAU, 0.05, DT, 0.0, 0.0, 10.0], "InvalidInput:out")


def gen_piecewise(w: Writer) -> None:
    """Rows of piecewise_exact and piecewise_peak."""
    for case in [*HISTORY, STIFF, *EXTRA_EXACT]:
        name, wv, z, u0, v0, record, n = case
        args = [w.r(a) for a in (wv, z, DT, u0, v0)] + [float(n)]
        mpa = [fo.mpf(a) for a in args[:5]]
        p = w.rec(record, n)
        pm = [fo.mpf(v) for v in p]
        o = fo.piecewise(*mpa[:3], pm, (mpa[3], mpa[4]))
        s = fo.piecewise_s(*mpa[:3], pm, (mpa[3], mpa[4]))
        mv = w.m.piecewise(*args[:3], p, (args[3], args[4]))
        xs = lsim(args[0], args[1], args[2], p, (args[3], args[4]))
        history_rows(w, ("piecewise_exact", "-"), case, (o, s, mv, xs), args)
        if u0 == 0 and v0 == 0:
            pk = max(abs(r[0]) for r in o)
            mpk = max(abs(r[0]) for r in mv)
            xpk = max(abs(r[0]) for r in xs)
            pargs = [args[0], args[1], args[2], float(n)]
            w.add(("piecewise_peak", "-", name, record, 0), pargs, pk,
                  float(pk) * (1 + args[0] * DT * n), mpk, xpk)
    w.error_row(("piecewise_exact", "-", "bad_dt", "quake"), [TAU, 0.05, 0.0, 0.0, 0.0, 10.0],
                "InvalidInput:dt")
    w.error_row(("piecewise_exact", "-", "bad_p", "quake"), [TAU, 0.05, DT, 0.0, 0.0, 0.0],
                "InvalidInput:p")
    w.error_row(("piecewise_exact", "-", "short_out", "quake"), [TAU, 0.05, DT, 0.0, 0.0, 10.0],
                "InvalidInput:out")
    w.error_row(("piecewise_peak", "-", "bad_p", "quake"), [TAU, 0.05, DT, 0.0],
                "InvalidInput:p")


def gen_spectrum(w: Writer) -> None:
    """Rows of response_spectrum (record quake, 600 samples)."""
    n = 600
    ag = w.rec("quake", n)
    agm = [fo.mpf(v) for v in ag]
    for z0 in [0.02, 0.05]:
        for per in [0.02, 0.1, 0.3, 0.5, 1.0, 2.0, 5.0, 10.0]:
            args = [w.r(DT), w.r(z0), float(n), w.r(per)]
            dt, z, pr = fo.mpf(args[0]), fo.mpf(args[1]), fo.mpf(args[3])
            o = fo.spectrum(agm, dt, z, pr, "O")
            s = fo.spectrum(agm, dt, z, pr, "S")
            mv = w.m.spectrum(ag, args[0], args[1], args[3])
            wv = TAU / args[3]
            xs0 = max(abs(r[0]) for r in lsim(wv, args[1], args[0], ag, (0.0, 0.0)))
            xs = [xs0, wv * xs0, wv * wv * xs0]
            for j in range(3):
                sc = abs(float(o[j])) * (1 + wv * n * args[0])
                w.note_s(o[j], s[j], sc, 1e-40)
                w.add(("response_spectrum", "-", f"z{z0}_T{per}", "quake", j), args, o[j], sc,
                      mv[j], xs[j])
    for args, name in [([DT, 0.05, 600.0, 0.0], "periods"), ([DT, -1.0, 600.0, 1.0], "zeta"),
                       ([0.0, 0.05, 600.0, 1.0], "dt"), ([DT, 0.05, 0.0, 1.0], "ag")]:
        w.error_row(("response_spectrum", "-", f"bad_{name}", "quake"), args,
                    f"InvalidInput:{name}")
    w.error_row(("response_spectrum", "-", "short_out", "quake"), [DT, 0.05, 600.0, 1.0],
                "InvalidInput:out")


# ---- damping -------------------------------------------------------------------------------


def gen_damping(w: Writer) -> None:
    """Rows of rayleigh_coefficients, rayleigh_ratio, zeta_from_decay, zeta_from_half_power."""
    for i, raw in enumerate([(TAU, 3 * TAU, 0.05, 0.05), (10.0, 60.0, 0.02, 0.05),
                             (1.0, 1.001, 0.05, 0.05), (3.0, 1.0, 0.02, 0.03),
                             (100.0, 1000.0, 0.0, 0.05)]):
        args = [w.r(a) for a in raw]
        mpa = [fo.mpf(a) for a in args]
        o, s = fo.rayleigh(*mpa), fo.rayleigh_s(*mpa)
        mv = w.m.rayleigh(*args)
        wi, wj, zi, zj = args
        d = abs((wj - wi) * (wj + wi))
        sc = [2 * wi * wj * (abs(zi * wj) + abs(zj * wi)) / d,
              2 * (abs(zj * wj) + abs(zi * wi)) / d]
        xs = np.linalg.solve(np.array([[1 / (2 * wi), wi / 2], [1 / (2 * wj), wj / 2]]),
                             np.array([zi, zj]))
        for j in range(2):
            w.note_s(o[j], s[j], sc[j], 1e-45)
            w.add(("rayleigh_coefficients", "-", f"r{i}", "-", j), args, o[j], sc[j], mv[j],
                  float(xs[j]))
    for args, name in [([1.0, 1.0, 0.05, 0.05], "omega_j"), ([0.0, 2.0, 0.05, 0.05], "omega_i"),
                       ([1.0, 2.0, -0.05, 0.05], "zeta_i"), ([1.0, 2.0, 0.05, math.nan],
                                                             "zeta_j")]:
        w.error_row(("rayleigh_coefficients", "-", f"bad_{name}", "-"), args,
                    f"InvalidInput:{name}")
    for i, raw in enumerate([(0.3, 0.004, TAU), (0.0, 0.01, 50.0), (5.0, 0.0, 0.5)]):
        args = [w.r(a) for a in raw]
        a0, a1, wv = (fo.mpf(a) for a in args)
        o = a0 / (2 * wv) + a1 * wv / 2
        sc = abs(args[0] / (2 * args[2])) + abs(args[1] * args[2] / 2)
        w.add(("rayleigh_ratio", "-", f"q{i}", "-", 0), args, o, sc,
              w.m.rayleigh_ratio(*args), args[0] / (2 * args[2]) + args[1] * args[2] / 2)
    w.error_row(("rayleigh_ratio", "-", "bad_omega", "-"), [0.3, 0.004, 0.0],
                "InvalidInput:omega")
    for i, raw in enumerate([(1.0, 0.5, 1), (1.0, 0.99, 10), (3.2e-3, 1.1e-3, 5), (1.0, 1.0, 3),
                             (1.0, 1e-30, 1)]):
        args = [w.r(raw[0]), w.r(raw[1]), float(raw[2])]
        o = fo.decay(fo.mpf(args[0]), fo.mpf(args[1]), raw[2])
        sc = abs(float(o)) or 1.0
        if o > 0:
            w.note_s(o, fo.decay_s(fo.mpf(args[0]), fo.mpf(args[1]), raw[2]), sc, 1e-40)
        d = math.log(args[0] / args[1]) / raw[2]
        w.add(("zeta_from_decay", "-", f"d{i}", "-", 0), args, o, sc,
              w.m.decay(args[0], args[1], raw[2]), d / math.hypot(TAU, d))
    for args, name in [([1.0, 2.0, 1.0], "u_last"), ([0.0, 0.0, 1.0], "u_first"),
                       ([1.0, 0.5, 0.0], "cycles")]:
        w.error_row(("zeta_from_decay", "-", f"bad_{name}", "-"), args, f"InvalidInput:{name}")
    for i, raw in enumerate([(0.98, 1.02), (9.5, 10.5), (1.0, 1.0001), (0.5, 1.6)]):
        args = [w.r(a) for a in raw]
        o = fo.half_power(fo.mpf(args[0]), fo.mpf(args[1]))
        w.note_s(o, fo.half_power_s(fo.mpf(args[0]), fo.mpf(args[1])), float(o), 1e-35)
        a, b = args
        w.add(("zeta_from_half_power", "-", f"h{i}", "-", 0), args, o, float(o),
              w.m.half_power(a, b), math.sin(math.atan2(b * b - a * a, b * b + a * a) / 2))
    for args, name in [([0.0, 1.0], "f1"), ([1.0, 1.0], "f2"), ([1.0, math.inf], "f2")]:
        w.error_row(("zeta_from_half_power", "-", f"bad_{name}", "-"), args,
                    f"InvalidInput:{name}")


# ---- modes and modal combination -----------------------------------------------------------


def shear(ks: list[float]) -> list[float]:
    """Return the stiffness matrix (row by row) of a shear building with story stiffnesses."""
    n = len(ks)
    k = [0.0] * (n * n)
    for i, kv in enumerate(ks):
        k[i * n + i] += kv
        if i > 0:
            k[(i - 1) * n + (i - 1)] += kv
            k[(i - 1) * n + i] -= kv
            k[i * n + (i - 1)] -= kv
    return k


def diag(v: list[float]) -> list[float]:
    """Return a diagonal matrix row by row."""
    n = len(v)
    return [v[i] if i == j else 0.0 for i in range(n) for j in range(n)]


MATRICES = {
    "two": (2, [3000.0, -1000.0, -1000.0, 1000.0], diag([2.0, 1.0])),
    "shear3": (3, shear([600e3, 400e3, 200e3]), diag([2e3, 1.5e3, 1e3])),
    "chain5": (5, shear([1.0] * 5), diag([1.0] * 5)),
    "consistent": (3, [2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0],
                   [4 / 6, 1 / 6, 0.0, 1 / 6, 4 / 6, 1 / 6, 0.0, 1 / 6, 4 / 6]),
    "close": (3, [1.0, 1e-7, 0.0, 1e-7, 1.000001, 0.0, 0.0, 0.0, 2.0], diag([1.0, 1.0, 1.0])),
}


def gen_modes(w: Writer) -> None:
    """Rows of modes (values only for the case close: its vectors are ill-conditioned)."""
    for name, (n, k, m) in MATRICES.items():
        kr, mr = [w.r(v) for v in k], [w.r(v) for v in m]
        args = [float(n), *kr, *mr]
        km, mm = [fo.mpf(v) for v in kr], [fo.mpf(v) for v in mr]
        ov, ophi = fo.modes(km, mm, n)
        sv, sphi = fo.modes_s(km, mm, n)
        mv, mphi = w.m.modes(kr, mr, n)
        xv, xphi = sla.eigh(np.array(kr).reshape(n, n), np.array(mr).reshape(n, n))
        xmodes = [list(xphi[:, j]) for j in range(n)]
        xmodes = [[-c for c in v] if next(c for c in v if 2 * abs(c) >= max(map(abs, v))) < 0
                  else v for v in xmodes]
        lmax = float(max(abs(v) for v in ov))
        for j in range(n):
            w.note_s(ov[j], sv[j], lmax, 1e-40)
            w.add(("modes", "-", name, "-", j), args, ov[j], lmax, mv[j], float(xv[j]))
        if name == "close":
            continue
        for j in range(n):
            gap = min(abs(float(ov[j] - ov[i])) for i in range(n) if i != j)
            big = float(max(abs(c) for c in ophi[j]))
            sc = big * lmax / gap
            for i in range(n):
                w.note_s(ophi[j][i], sphi[j][i], sc, 1e-35)
                w.add(("modes", "-", name, "-", n + j * n + i), args, ophi[j][i], sc,
                      mphi[j][i], float(xmodes[j][i]))
    w.error_row(("modes", "-", "not_pd", "-"), [2.0, 2.0, -1.0, -1.0, 1.0, 1.0, 2.0, 2.0, 1.0],
                "NotPositiveDefinite")
    w.error_row(("modes", "-", "bad_n", "-"), [0.0], "InvalidInput:n")
    w.error_row(("modes", "-", "short_work", "-"), [2.0, 2.0, -1.0, -1.0, 1.0, 1.0, 0.0, 0.0, 1.0],
                "InvalidInput:work")


def gen_modal(w: Writer) -> None:
    """Rows of participation."""
    for name in ["shear3", "consistent", "chain5"]:
        n, k, m = MATRICES[name]
        mr = [w.r(v) for v in m]
        _, ophi = fo.modes([fo.mpf(v) for v in k], [fo.mpf(v) for v in mr], n)
        for j in range(n):
            phi = [w.r(float(c)) for c in ophi[j]]
            iota = [1.0] * n
            args = [float(n), *mr, *phi, *iota]
            mpa = ([fo.mpf(v) for v in mr], n, [fo.mpf(v) for v in phi], [fo.mpf(v) for v in iota])
            o, s = fo.participation(*mpa), fo.participation_s(*mpa)
            mv = w.m.participation(mr, n, phi, iota)
            mmat = np.array(mr).reshape(n, n)
            ln = float(np.array(phi) @ mmat @ np.array(iota))
            mn = float(np.array(phi) @ mmat @ np.array(phi))
            xs = [ln / mn, ln * ln / mn]
            msum = float(sum(abs(v) for v in mr))
            sc = [abs(float(o[0])) + n * msum / float(mn), abs(float(o[1])) + n * msum]
            for c in range(2):
                w.note_s(o[c], s[c], sc[c], 1e-45)
                w.add(("participation", "-", f"{name}_{j}", "-", c), args, o[c], sc[c], mv[c],
                      xs[c])
    w.error_row(("participation", "-", "bad_n", "-"), [0.0], "InvalidInput:n")
    w.error_row(("participation", "-", "zero_phi", "-"), [1.0, 1.0, 0.0, 1.0], "InvalidInput:phi")


def gen_combination(w: Writer) -> None:
    """Rows of srss, cqc_correlation and cqc."""
    for i, raw in enumerate([[3.0, 4.0], [1e-3, 2.0, -7.0, 0.5], [1e20, 1e20], [0.0, 0.0],
                             [1e-25, 3e-25], [-2.5]]):
        args = [w.r(a) for a in raw]
        o = mp.sqrt(mp.fsum(fo.mpf(a) ** 2 for a in args))
        sc = float(sum(abs(a) for a in args)) or 1.0
        w.add(("srss", "-", f"s{i}", "-", 0), args, o, sc, w.m.srss(args),
              float(np.linalg.norm(np.array(args))))
    w.error_row(("srss", "-", "empty", "-"), [], "InvalidInput:r")
    w.error_row(("srss", "-", "nan", "-"), [1.0, math.nan], "InvalidInput:r")
    for b0 in [1.0, 0.5, 0.9, 1.1, 3.0, 1e-3]:
        for z0 in [0.02, 0.05, 0.2]:
            args = [w.r(b0), w.r(z0)]
            o = fo.cqc_rho(fo.mpf(args[0]), fo.mpf(args[1]))
            if w.dtype is np.float64:
                w.note_s(o, fo.cqc_rho_s(fo.mpf(args[0]), fo.mpf(args[1])), 1.0, 1e-12)
            b, z = args
            xr = 8 * z * z * (1 + b) * b**1.5 / ((1 - b * b) ** 2 + 4 * z * z * b * (1 + b) ** 2)
            w.add(("cqc_correlation", "-", f"b{b0}_z{z0}", "-", 0), args, o, abs(float(o)),
                  w.m.rho(*args), xr)
    for args, name in [([0.0, 0.05], "beta"), ([1.0, 0.0], "zeta")]:
        w.error_row(("cqc_correlation", "-", f"bad_{name}", "-"), args, f"InvalidInput:{name}")
    for i, (z0, r, wv) in enumerate([(0.05, [3.0, -1.5, 0.4], [6.28, 6.9, 20.0]),
                                     (0.02, [1.0, 1.0], [10.0, 10.0]),
                                     (0.05, [1e20, -2e19, 5e19], [1.0, 1.2, 3.0]),
                                     (0.2, [0.5], [4.0])]):
        rr, wr = [w.r(a) for a in r], [w.r(a) for a in wv]
        args = [w.r(z0), float(len(r)), *rr, *wr]
        o = fo.cqc([fo.mpf(a) for a in rr], [fo.mpf(a) for a in wr], fo.mpf(args[0]))
        sc = len(r) * float(max(abs(a) for a in rr))
        xn = len(r)
        acc = sum(w.m.rho(wr[b] / wr[a], args[0]) * rr[a] * rr[b] for a in range(xn)
                  for b in range(xn))
        w.add(("cqc", "-", f"c{i}", "-", 0), args, o, sc, w.m.cqc(rr, wr, args[0]),
              math.sqrt(max(float(acc), 0.0)))
    for args, name in [([0.0, 1.0, 1.0, 2.0], "zeta"), ([0.05, 1.0, 1.0, 0.0], "omega"),
                       ([0.05, 0.0], "r")]:
        w.error_row(("cqc", "-", f"bad_{name}", "-"), args, f"InvalidInput:{name}")


# ---- files ---------------------------------------------------------------------------------


def write_file(w: Writer, path: pathlib.Path, date: str) -> None:
    """Write one fixture file with its header."""
    name = "f64" if w.dtype is np.float64 else "f32"
    worst = ", ".join(f"{k} {v:.2f}" for k, v in sorted(w.worst.items()))
    head = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {sys.version.split()[0]}; "
         f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
         f"date {date}"),
        (f"# file: {name} values of every function of the plan; {len(w.rows)} rows; inputs "
         f"rounded to {name}; records of tests/fixtures/records.tsv rounded to {name}"),
        ("# columns: function method case args record index error o scale k x. args: the comma "
         "list of the inputs of the row (see the test closure of the function). record: '-' or "
         "the record of records.tsv (the first n values; n is in args). index: the component of "
         "the result (a time history: 3 * sample + component, component 0 u, 1 v, 2 a)."),
        (f"# error: '-' or the Error variant (InvalidInput:<name>, Unstable, NotPositiveDefinite)."
         f" o: route O, mpmath {mp.__version__} at {fo.DPS} digits, as the nearest float64."),
        ("# check: |y - o| <= k * eps * scale (eps of the type). k: the smallest power of two "
         ">= 4 * (error of the float mirror tools/oracle/mirror.py in units of eps * scale), at "
         "least 16."),
        ("# x (route X): scipy.linalg.expm, scipy.signal.lsim, scipy.integrate.solve_ivp, "
         "scipy.linalg.eigh, scipy.optimize.minimize_scalar or numpy float64; check "
         "|y - x| <= k * eps * scale + |x - o|; '-': none or dropped (|x - o| > 1e-6 of "
         "scale + |o|; newmark and central_difference: > 0.1 scale)"),
        (f"# largest difference of routes O and S (units of scale): {w.os_diff:.2e} over "
         f"{w.os_rows} values"),
        f"# largest error of the float mirror per function and method (eps * scale): {worst}",
        f"# x values dropped: {w.x_dropped}",
    ]
    lines = [*head, "\t".join(COLUMNS), *("\t".join(r) for r in w.rows)]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def write_records(path: pathlib.Path, date: str) -> int:
    """Write records.tsv: one line per record, the float64 values as a comma list."""
    head = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {sys.version.split()[0]}; "
         f"mpmath {mp.__version__}; date {date}"),
        ("# records (dt 0.01): quake = 3 e(t) (sin(2 pi 1.3 t) + 0.6 sin(2 pi 3.7 t + 0.4) + "
         "0.3 sin(2 pi 0.45 t + 1.1)), e(t) = (t / 1.5)^2 exp(2 (1 - t / 1.5)), 600 samples; "
         "sine = sin(2 pi t / 0.8), 300; zero, 401; unit, 201. mpmath values rounded to float64."),
    ]
    lines = [*head, "record\tvalues"]
    lines += [f"{k}\t" + ",".join(text(v) for v in vals) for k, vals in RECORDS.items()]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(RECORDS)


def main() -> None:
    """Run the generator."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    warnings.simplefilter("ignore", RuntimeWarning)
    FIX.mkdir(parents=True, exist_ok=True)
    files = []
    for dtype, fname in [(np.float64, "cases.tsv"), (np.float32, "cases_f32.tsv")]:
        w = Writer(dtype)
        for part in (gen_system, gen_free, gen_harmonic, gen_pulses, gen_newmark, gen_central,
                     gen_piecewise, gen_spectrum, gen_damping, gen_modes, gen_modal,
                     gen_combination):
            part(w)
        path = FIX / fname
        write_file(w, path, args.date)
        files.append((path, len(w.rows)))
        print(f"{fname}: {len(w.rows)} rows; O-S {w.os_diff:.2e}; x dropped {w.x_dropped}")
    rp = FIX / "records.tsv"
    files.append((rp, write_records(rp, args.date)))
    manifest = [("# sha256 of each fixture file and of the generator sources; rows = data rows "
                 "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
                 "tools/check_fixtures.py.")]
    for path, rows in files:
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest.append(f"{digest}  {rows}  {path.relative_to(ROOT)}")
    for rel in SOURCES:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        manifest.append(f"{digest}  0  {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
