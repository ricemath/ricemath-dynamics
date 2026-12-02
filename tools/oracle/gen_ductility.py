"""Generate constant-ductility references from 60-digit defining equations."""
from __future__ import annotations

import argparse
import functools
import importlib
import math
import pathlib
import platform
import sys

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
BILINEAR = importlib.import_module("gen_elastoplastic")
mp = BILINEAR.mp


@functools.lru_cache(maxsize=4096)
def peak(args: tuple, loads: tuple, dtype: type | None = None) -> object:
    """Eliminate acceleration and velocity from the defining Newmark equations."""
    if dtype is not None:
        return max(abs(BILINEAR.mirror(args, loads, dtype)[:, 0]))
    w, z, fy, h, dt = map(mp.mpf, args)
    k, c = w*w, 2*z*w
    d = 4/(dt*dt)
    u = v = plastic = largest = mp.mpf(0)
    a = mp.mpf(loads[0])
    for load in loads[1:]:
        pu, pv = u+dt*v+dt*dt*a/4, v+dt*a/2
        rhs = mp.mpf(load)+d*pu+c*(2*pu/dt-pv)
        un = (rhs+(1-h)*k*plastic)/(d+2*c/dt+k)
        trial = k*(un-plastic)
        if abs(trial) > fy:
            limit = mp.sign(trial)*fy
            un = (rhs-(1-h)*limit)/(d+2*c/dt+h*k)
            plastic = un-limit/k
        a = d*(un-pu)
        u, v = un, pv+dt*a/2
        largest = max(largest, abs(u))
    return largest


def evaluate(args: list, loads: list, dtype: type | None) -> tuple:
    """Return demand, strength, spectrum and the first crossing interval."""
    cast = mp.mpf if dtype is None else dtype
    w, z, mu, h, dt = map(cast, args)
    one, two, four, grid = map(cast, (1, 2, 4, 200))

    f0 = w*w*peak((w, z, one, one, dt), tuple(loads), dtype)
    demand = peak((w, z, f0/two, h, dt), tuple(loads), dtype)/((f0/two)/(w*w))
    high, interval = f0, 0
    if mu != one:
        for j in range(1, 200):
            low = f0*(one-cast(j)/grid)
            if peak((w, z, low, h, dt), tuple(loads), dtype)/(low/(w*w)) >= mu:
                interval = j
                for _ in range(60):
                    if dtype is not None and high-low <= four*cast(np.finfo(dtype).eps)*f0:
                        break
                    mid = low+(high-low)/two
                    if peak((w, z, mid, h, dt), tuple(loads), dtype)/(mid/(w*w)) >= mu:
                        low = mid
                    else:
                        high = mid
                high = low+(high-low)/two
                break
            high = low
        else:
            return (), -1
    return (demand, high, high/(w*w), f0/high, f0), interval


def write(dtype: type, date: str) -> None:
    """Write synthetic records, measured bounds, coarse ODE checks and errors."""
    lines = [(f"# gen_ductility.py 1.0; date {date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; "
              f"scipy {BILINEAR.scipy.__version__}; 60 dps"),
             "# O: k power of two >= max(16,4*mirror error/(eps*scale)); scale=abs(o)+f0.",
             "# Drop differing intervals. X: solve_ivp demand at found strength; bound 0.1 mu.",
             "# args: omega (period for spectrum),zeta,mu,hardening,dt,loads...,fy (demand only).",
             "function\tmethod\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx"]
    records = [[math.sin(i*.19) for i in range(81)],
               [1.0 if i < 25 else 0.0 for i in range(81)],
               [math.exp(-i*.02)*(math.sin(i*.3)+.4*math.sin(i*.71)) for i in range(81)]]
    for r, force in enumerate(records):
        for t, period in enumerate((.1, .2, .4, .8, 1.2, 2.0, 3.0)):
            for mu in (1, 2, 4, 6):
                args = [float(dtype(v)) for v in
                        (dtype(2*math.pi)/dtype(period), (.02, .05)[t % 2], mu, (0, .05)[r % 2], .005)]
                loads = [float(dtype(v)) for v in force]
                exact, interval = evaluate(args, loads, None)
                measured, other = evaluate(args, loads, dtype)
                if interval < 0 or interval != other:
                    continue
                fy = float(dtype(float(exact[4])/2))
                params = [*args[:2], fy, *args[3:]]
                demand = peak(tuple(params), tuple(loads))/(mp.mpf(fy)/mp.mpf(args[0])**2)
                mirror = max(abs(BILINEAR.mirror(params, loads, dtype)[:, 0])) / (
                    dtype(fy)/(dtype(args[0])*dtype(args[0])))
                xpeak = max(abs(BILINEAR.continuous([*args[:2], float(exact[1]), *args[3:]], loads)[:, 0]))
                x = xpeak/(float(exact[1])/(args[0]*args[0]))
                for function, values, mirrors in (
                    ("ductility_demand", [demand], [mirror]),
                    ("yield_strength_for_ductility", [exact[1]], [measured[1]]),
                    ("constant_ductility_spectrum", exact[1:4], measured[1:4])):
                    inputs = [*args, *loads, fy]
                    if function == "constant_ductility_spectrum":
                        inputs[0] = float(dtype(period))
                    for index, (o, m) in enumerate(zip(values, mirrors, strict=True)):
                        scale = abs(float(o))+float(exact[4])
                        error = abs(float(m)-float(o))/(np.finfo(dtype).eps*scale)
                        k = 2**math.ceil(math.log2(max(16, 4*error)))
                        other_x = repr(float(x)) if function == "yield_strength_for_ductility" else "-"
                        lines.append("\t".join(map(str, (function, "-", f"r{r}_t{t}_mu{mu}",
                                      ",".join(map(repr, inputs)), "-", index, "-",
                                      float(o), scale, k, other_x))))
    for function in ("ductility_demand", "yield_strength_for_ductility",
                     "constant_ductility_spectrum"):
        for label, pos, value, error in (("bad_mu", 2, .5, "mu"),
                                        ("bad_h", 3, 1.1, "hardening"),
                                        ("bad_dt", 4, 0, "dt")):
            if function == "ductility_demand" and pos == 2:
                continue
            args = [3., .05, 2., 0., .01, 0., 1., .2]
            args[pos] = value
            lines.append("\t".join((function, "-", label, ",".join(map(repr, args)), "-", "0",
                                    f"InvalidInput:{error}", "nan", "nan", "nan", "-")))
    suffix = "_f32" if dtype is np.float32 else ""
    (ROOT/f"tests/data/ductility{suffix}.tsv").write_text("\n".join(lines)+"\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        for kind in (np.float64, np.float32):
            write(kind, parser.parse_args().date)
