"""Generate bilinear Newmark fixtures: python -I tools/oracle/gen_elastoplastic.py --date DATE."""
from __future__ import annotations

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy.integrate import solve_ivp

ROOT = pathlib.Path(__file__).resolve().parents[2]


def oracle(args: list, loads: list) -> tuple[list, float, int]:
    """Solve the defining Newmark equations at 60 digits, selecting a spring branch."""
    w, z, fy, h, dt = map(mp.mpf, args)
    k, c = w*w, 2*z*w
    u = v = plastic = mp.mpf(0)
    a = mp.mpf(loads[0])
    out = [[u, v, a, u]]
    gap = mp.inf
    events, yielding = 0, False
    for load in loads[1:]:
        # Unknowns u1, v1, a1; the last equation is force equilibrium.
        matrix = mp.matrix([[1, 0, -dt*dt/4], [0, 1, -dt/2], [k, c, 1]])
        rhs = mp.matrix([u+dt*v+dt*dt*a/4, v+dt*a/2,
                         mp.mpf(load)+(1-h)*k*plastic])
        un, vn, an = mp.lu_solve(matrix, rhs)
        trial = k*(un-plastic)
        gap = min(gap, abs(abs(trial)-fy))
        if abs(trial) > fy:
            events += int(not yielding)
            limit = mp.sign(trial)*fy
            matrix[2, 0] = h*k
            rhs[2] = mp.mpf(load)-(1-h)*limit
            un, vn, an = mp.lu_solve(matrix, rhs)
            plastic = un-limit/k
            fs = h*k*un+(1-h)*limit
        else:
            fs = k*un-(1-h)*k*plastic
        u, v, a = un, vn, an
        out.append([u, v, a, fs])
        yielding = abs(trial) > fy
    return out, float(gap), events


def mirror(args: list, loads: list, dtype: type) -> np.ndarray:
    """Measure rounding in a numpy scalar implementation of the exact branch solve."""
    w, z, fy, h, dt = map(dtype, args)
    one, two, four = map(dtype, (1, 2, 4))
    k, c = w*w, two*z*w
    c1, c2, c4 = four/(dt*dt), four/dt, two/dt
    dynamic = c1+c*c4
    u = v = plastic = dtype(0)
    a = dtype(loads[0])
    out = [[u, v, a, u]]
    for load in map(dtype, loads[1:]):
        ph = load+(c1*u+c2*v+a)+c*(c4*u+v)
        offset = (one-h)*k*plastic
        un = (ph+offset)/(dynamic+k)
        trial = k*(un-plastic)
        if abs(trial) > fy:
            limit = fy if trial > 0 else -fy
            un = (ph-(one-h)*limit)/(dynamic+h*k)
            plastic = un-limit/k
            fs = h*k*un+(one-h)*limit
        else:
            fs = k*un-offset
        an = c1*(un-u)-c2*v-a
        vn = v+dt*dtype(0.5)*(a+an)
        u, v, a = un, vn, an
        out.append([u, v, a, fs])
    return np.array(out, dtype=dtype)


def continuous(args: list, loads: list) -> np.ndarray:
    """Independent continuous elastoplastic ODE; piecewise linear sampled forcing."""
    w, z, fy, h, dt = args
    times = np.arange(len(loads))*dt

    def rhs(t: float, state: np.ndarray) -> list:
        u, v, q = state
        qdot = 0.0 if (q >= fy and v > 0) or (q <= -fy and v < 0) else w*w*v
        return [v, np.interp(t, times, loads)-2*z*w*v-h*w*w*u-(1-h)*q, qdot]

    sol = solve_ivp(rhs, (0, times[-1]), [0.0]*3, t_eval=times,
                    rtol=1e-10, atol=1e-12, max_step=dt/2)
    assert sol.success
    u, v, q = sol.y
    fs = h*w*w*u+(1-h)*q
    return np.array([u, v, np.array(loads)-2*z*w*v-fs, fs]).T


def write(dtype: type, date: str) -> None:
    """Write about forty histories, their measured bounds, and invalid input rows."""
    records = dict(line.split("\t") for line in
                   (ROOT/"tests/fixtures/records.tsv").read_text().splitlines()
                   if line and not line.startswith(("#", "record")))
    loads = {"step": [1.0]*121, "pulse": [1.0]*23+[0.0]*98,
             "wave": [3*math.sin(i*0.095) for i in range(701)]}
    loads.update({name: list(map(float, text.split(","))) for name, text in records.items()})
    lines = [(f"# gen_elastoplastic.py 1.0; date {date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; "
              f"scipy {scipy.__version__}; 60 dps"),
             "# O: defining equations; k = power of two >= max(16, 4*mirror error/(eps*scale)).",
             "# scale: max |component| over history * (1 + omega*dt); zero scale -> 1.",
             "# X: solve_ivp rtol 1e-10; kept when |x-o| <= 0.1 scale. args: w,z,fy,h,dt,loads...",
             "function\tmethod\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx"]
    yield_counts = set()
    for number, (name, force) in enumerate(loads.items()):
        for h in (0.0, 0.05, 0.5):
            for fy in (0.12, 20.0):
                args = [float(dtype(v)) for v in (3.0, 0.05, fy, h, 0.01)]
                force_t = [float(dtype(v)) for v in force]
                exact, gap, events = oracle(args, force_t)
                yield_counts.add(events)
                assert gap > 1e-9
                values = np.array(exact, dtype=float)
                measured = mirror(args, force_t, dtype)
                x = continuous(args, force_t)
                scales = np.max(abs(values), axis=0)*(1+args[0]*args[4])
                scales[scales == 0] = 1
                errors = np.max(abs(measured-values), axis=0)/(np.finfo(dtype).eps*scales)
                bounds = [2**math.ceil(math.log2(max(16, 4*e))) for e in errors]
                for i in (1, len(force_t)//2, len(force_t)-1):
                    for j in range(4):
                        other = (repr(x[i, j].item())
                                 if abs(x[i, j]-values[i, j]) <= .1*scales[j] else "-")
                        fields = ["newmark_bilinear", "-", f"{number}_{name}_{h}_{fy}",
                                  ",".join(map(repr, args+force_t)), "-", str(4*i+j), "-",
                                  repr(values[i, j].item()), repr(scales[j].item()),
                                  str(bounds[j]), other]
                        lines.append("\t".join(fields))
    assert (min(yield_counts), max(yield_counts)) == (0, 20)
    bad = [(0, 0.0, "yield_force"), (0, math.nan, "yield_force"),
           (1, -0.1, "hardening"), (1, 1.1, "hardening"), (1, math.inf, "hardening"),
           (2, 0.0, "dt"), (2, math.nan, "dt"), (3, math.inf, "p")]
    for i, value, error in bad:
        args = [1.0, 0.05, 0.01, 0.0]
        args[i] = value
        lines.append("\t".join(["newmark_bilinear", "-", f"bad_{i}_{value}",
                               ",".join(map(repr, [3.0, 0.05, *args])), "-", "0",
                               f"InvalidInput:{error}", "nan", "nan", "nan", "-"]))
    for label, force in (("empty", []), ("short_out", [0.0, 1.0])):
        lines.append("\t".join(["newmark_bilinear", "-", label,
                               ",".join(map(repr, [3.0, .05, 1.0, .05, .01, *force])), "-", "0",
                               "InvalidInput:p" if not force else "InvalidInput:out",
                               "nan", "nan", "nan", "-"]))
    name = "elastoplastic.tsv" if dtype == np.float64 else "elastoplastic_f32.tsv"
    target = ROOT/"tests/data"/name
    target.parent.mkdir(exist_ok=True)
    target.write_text("\n".join(lines)+"\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    mp.mp.dps = 60
    for kind in (np.float64, np.float32):
        write(kind, parser.parse_args().date)
