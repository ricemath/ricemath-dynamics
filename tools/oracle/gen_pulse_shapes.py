"""Write tests/data/pulse_shapes.tsv and pulse_shapes_f32.tsv for the half-sine and triangular rows.

Run: nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I tools/oracle/gen_pulse_shapes.py
--date YYYY-MM-DD. Route O: the stated closed forms in mpmath at 60 digits. Route S: the mpmath
Duhamel integral. Route X: scipy solve_ivp (rtol 1e-11). The modules formulas.py and mirror.py
are read only.
"""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np
import scipy
from scipy import integrate

ORACLE = pathlib.Path(__file__).resolve().parent
ROOT = ORACLE.parent.parent
sys.path.insert(0, str(ORACLE))
fo = importlib.import_module("formulas")
mirror = importlib.import_module("mirror")

OMEGA = 3.0
COMBOS = ((0, 0.1), (0, 0.5), (0, 1.5), (0.05, 0.1), (0.05, 0.5), (0.05, 1.5), (1, 0.5), (2, 1.5))


def half_sine_o(w: mp.mpf, z: mp.mpf, td: mp.mpf, t: mp.mpf) -> list:
    """Return u, v of the half-sine pulse (route O, the closed forms of the task)."""
    if t > td:
        u, v = half_sine_o(w, z, td, td)
        f = fo.free(w, z, u, v, t - td)
        return [f[0], f[1]]
    ww = mp.pi / td
    r = ww / w
    if z > 0:
        rd, ph = fo.harmonic(z, r)[:2]
        f = fo.free(w, z, rd * mp.sin(ph), -rd * ww * mp.cos(ph), t)
        arg = ww * t - ph
        return [rd * mp.sin(arg) + f[0], rd * ww * mp.cos(arg) + f[1]]
    a, b = w * (r + 1) / 2, w * (r - 1) / 2
    u = (2 * mp.cos(a * t) * mp.sin(b * t) / (1 - r) + mp.sin(w * t)) / (1 + r)
    v = 2 * r * w * mp.sin(a * t) * mp.sin(b * t) / ((r - 1) * (1 + r))
    return [u, v]


def triangle_o(w: mp.mpf, z: mp.mpf, td: mp.mpf, t: mp.mpf) -> list:
    """Return u, v of the symmetric triangular pulse (route O)."""
    h = td / 2
    if t <= h:
        return fo.ramp_r(w, z, h, t)
    if t > td:
        u, v = triangle_o(w, z, td, td)
        f = fo.free(w, z, u, v, t - td)
        return [f[0], f[1]]
    b, s = -1 / h, t - h
    k = 2 * z * b / w
    u1, v1 = fo.ramp_r(w, z, h, h)
    f = fo.free(w, z, u1 - (1 - k), v1 - b, s)
    return [1 + b * s - k + f[0], b + f[1]]


def load_of(kind: str, td: mp.mpf) -> object:
    """Return the load shape of a pulse as a function of time."""
    if kind == "half_sine_pulse_response":
        return lambda x: mp.sin(mp.pi * x / td) if x <= td else mp.mpf(0)
    return lambda x: (2 * x / td if x <= td / 2 else 2 - 2 * x / td) if x <= td else mp.mpf(0)


def route_x(kind: str, w: float, z: float, td: float, t: float) -> list:
    """Return u, v by scipy solve_ivp, one segment per load piece."""
    def shape(x: float) -> float:
        if x > td:
            return 0.0
        if kind == "half_sine_pulse_response":
            return math.sin(math.pi * x / td)
        return 2 * x / td if x <= td / 2 else 2 - 2 * x / td

    def rhs(x: float, y: np.ndarray) -> list:
        return [y[1], w * w * shape(x) - 2 * z * w * y[1] - w * w * y[0]]

    y, a = [0.0, 0.0], 0.0
    for b in sorted({c for c in (td / 2, td, t) if 0 < c <= t}):
        sol = integrate.solve_ivp(rhs, (a, b), y, rtol=1e-11, atol=1e-13)
        y, a = list(sol.y[:, -1]), b
    return y


def mirror_of(m: mirror.Mirror, kind: str, w: float, z: float, td: float, t: float) -> list:
    """Return u, v from the float mirror of the Rust method."""
    f = m.f
    w, z, td, t = f(w), f(z), f(td), f(t)
    one, two = f(1), f(2)
    if kind == "half_sine_pulse_response":
        s = min(t, td)
        ww = f(np.pi) / td
        r = ww / w
        if z > 0:
            rd, ph = m.harmonic(z, r)[:2]
            fr = m.free(w, z, rd * np.sin(ph), -(rd * ww * np.cos(ph)), s)
            arg = ww * s - ph
            st = [rd * np.sin(arg) + fr[0], rd * ww * np.cos(arg) + fr[1]]
        elif r == one:
            st = [(np.sin(w * s) - w * s * np.cos(w * s)) * f(0.5),
                  w * w * s * np.sin(w * s) * f(0.5)]
        else:
            a, b = w * (r + one) * f(0.5), w * (r - one) * f(0.5)
            sb = np.sin(b * s)
            st = [(two * np.cos(a * s) * sb / (one - r) + np.sin(w * s)) / (one + r),
                  two * r * w * np.sin(a * s) * sb / ((r - one) * (one + r))]
    else:
        h = td * f(0.5)
        if t <= h:
            return m.ramp_r(w, z, h, t)
        b = -(one / h)
        k = two * z * b / w
        u1, v1 = m.ramp_r(w, z, h, h)
        s = min(t, td) - h
        fr = m.free(w, z, u1 - (one - k), v1 - b, s)
        st = [one + b * s - k + fr[0], b + fr[1]]
        s = min(t, td)
    if t <= td:
        return st
    fr = m.free(w, z, st[0], st[1], t - td)
    return fr[:2]


def write(dtype: type, date: str) -> None:
    """Write the rows of one float type."""
    m = mirror.Mirror(dtype)
    eps = float(np.finfo(dtype).eps)
    lines = [(f"# gen_pulse_shapes.py 1.0; date {date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; 60 dps"),
             "# O: closed forms; k power of two >= max(16,4*mirror error/(eps*scale)).",
             "# scale=(1+min(rd,omega*td))*max(1,omega) for u and v. S: Duhamel; X: solve_ivp.",
             "# args: omega,zeta,td,t. s and x are the largest u,v differences to o, or -.",
             "function\tmethod\tcase\targs\terror\tou\tov\tscale\tk\ts\tx"]
    period = 2 * math.pi / OMEGA
    for kind, oracle in (("half_sine_pulse_response", half_sine_o),
                         ("triangular_pulse_response", triangle_o)):
        for z, ratio in COMBOS:
            td = float(dtype(ratio * period))
            w = float(dtype(OMEGA))
            rd = 1 / abs(1 - (math.pi / td / w) ** 2) if ratio != 0.5 else 1e300
            if z > 0:
                rd = 1 / math.hypot(1 - (math.pi / td / w) ** 2, 2 * z * math.pi / td / w)
            scale = (1 + min(rd, w * td)) * max(1.0, w)
            for label, t in (("h", td / 2), ("td", td), ("3td", 3 * td)):
                t = float(dtype(t))
                a = (mp.mpf(w), mp.mpf(z), mp.mpf(td), mp.mpf(t))
                o = oracle(*a)
                err = max(abs(float(x) - float(y)) for x, y in
                          zip(mirror_of(m, kind, w, z, td, t), o, strict=True)) / (eps * scale)
                k = 2 ** math.ceil(math.log2(max(16.0, 4 * err)))
                s_ = fo.duhamel(a[0], a[1], load_of(kind, a[2]), a[3], [a[2] / 2, a[2]])
                diff_s = max(abs(x - y) for x, y in zip(s_, o, strict=True)) / scale
                diff_x = max(abs(x - float(y)) for x, y in
                             zip(route_x(kind, w, z, td, t), o, strict=True)) / scale
                assert diff_s < 1e-12, (kind, z, ratio, label, diff_s)
                lines.append("\t".join(map(str, (
                    kind, "O", f"z{z}_r{ratio}_{label}", ",".join(map(repr, (w, z, td, t))),
                    "-", float(o[0]), float(o[1]), scale, k, float(diff_s), diff_x))))
        for label, args, name in (("bad_td0", (3.0, 0.05, 0.0, 1.0), "td"),
                                  ("bad_tdnan", (3.0, 0.05, math.nan, 1.0), "td"),
                                  ("bad_t", (3.0, 0.05, 1.0, -1.0), "t"),
                                  ("bad_tinf", (3.0, 0.05, 1.0, math.inf), "t")):
            lines.append("\t".join((kind, "-", label, ",".join(map(repr, args)),
                                    f"InvalidInput:{name}", "nan", "nan", "nan", "nan", "-", "-")))
    suffix = "_f32" if dtype is np.float32 else ""
    (ROOT / f"tests/data/pulse_shapes{suffix}.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        for kind_ in (np.float64, np.float32):
            write(kind_, date)
