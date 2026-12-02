"""Write tests/data/energy.tsv and energy_f32.tsv (row DYN-ENERGY-HISTORY-AND-INPUT-ENERGY-SPECTRUM).

Run: nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I tools/oracle/gen_energy.py
--date YYYY-MM-DD. The modules formulas.py and gen_modal_history.py and the file
tests/fixtures/records.tsv are read only. Route O is the exact step of formulas.py and the
trapezoid sums in mpmath at 60 digits; route X is scipy solve_ivp and cumulative_trapezoid.
"""

from __future__ import annotations

import argparse
import importlib
import itertools
import math
import pathlib
import sys

import mpmath as mp
import numpy as np
import scipy
from scipy import integrate

ORACLE = pathlib.Path(__file__).resolve().parent
ROOT = ORACLE.parent.parent
sys.path.insert(0, str(ORACLE))
fo = importlib.import_module("formulas")
modal = importlib.import_module("gen_modal_history")

DPS = 60
DT = 0.01
PERIODS = (0.05, 0.5, 5.0)
ZETAS = (0.0, 0.02, 0.05)
RECORDS = ("quake", "sine", "unit")
X_LIMIT = 1e-4


def oracle_history(w: mp.mpf, z: mp.mpf, dt: mp.mpf, ag: list) -> list[list]:
    """Return rows [E_K, E_D, E_S, E_I] (route O: the exact step and trapezoid sums)."""
    d = fo.piecewise(w, z, dt, [-a for a in ag], (mp.mpf(0), mp.mpf(0)))
    zero = mp.mpf(0)
    rows = [[d[0][1] ** 2 / 2, zero, w * w * d[0][0] ** 2 / 2, zero]]
    ed = ei = zero
    for i in range(1, len(ag)):
        pv, v = d[i - 1][1], d[i][1]
        ed += dt * (2 * z * w * pv * pv + 2 * z * w * v * v) / 2
        ei -= dt * (ag[i - 1] * pv + ag[i] * v) / 2
        rows.append([v * v / 2, ed, w * w * d[i][0] ** 2 / 2, ei])
    return rows


def mirror_history(f: type, w: np.floating, z: np.floating, dt: np.floating,
                   ag: list) -> list[list]:
    """Return the same rows in float type f, with the operation order of src/piecewise.rs."""
    d = modal.RoundedMirror(f).piecewise(w, z, dt, [-f(a) for a in ag], (0.0, 0.0))
    s2 = f(2) * (z * w)
    w2 = w * w
    rows = [[d[0][1] * d[0][1] / f(2), f(0), w2 * d[0][0] * d[0][0] / f(2), f(0)]]
    ed = ei = f(0)
    for i in range(1, len(ag)):
        pv, v = d[i - 1][1], d[i][1]
        ed = ed + dt * (s2 * pv * pv + s2 * v * v) / f(2)
        ei = ei - dt * (f(ag[i - 1]) * pv + f(ag[i]) * v) / f(2)
        rows.append([v * v / f(2), ed, w2 * d[i][0] * d[i][0] / f(2), ei])
    return rows


def cross_history(w: float, z: float, dt: float, ag: list) -> list[list[float]]:
    """Return route X rows: scipy solve_ivp, then cumulative_trapezoid."""
    t = np.arange(len(ag)) * dt
    a = np.array(ag)

    def rhs(tt: float, y: np.ndarray) -> list[float]:
        return [y[1], -float(np.interp(tt, t, a)) - 2 * z * w * y[1] - w * w * y[0]]

    sol = integrate.solve_ivp(rhs, (0, t[-1]), [0.0, 0.0], t_eval=t, method="DOP853",
                              rtol=1e-11, atol=1e-13, max_step=dt)
    u, v = sol.y
    ed = integrate.cumulative_trapezoid(2 * z * w * v * v, dx=dt, initial=0)
    ei = integrate.cumulative_trapezoid(-a * v, dx=dt, initial=0)
    return [[v[i] ** 2 / 2, ed[i], w * w * u[i] ** 2 / 2, ei[i]] for i in range(len(ag))]


def cases(f: type, stats: dict) -> list[list[str]]:
    """Return the value rows of float type f (history and spectrum) and update stats."""
    eps = float(np.finfo(f).eps)
    rows: list[list[str]] = []
    recs = modal.records()
    seq = 0
    for record in RECORDS:
        for zeta, period in itertools.product(ZETAS, PERIODS):
            name = f"{record}_{zeta}_{period}"
            w_t = f(2 * np.pi) / f(float(f(period)))
            z, dt = float(f(zeta)), float(f(DT))
            ag = [float(f(v)) for v in recs[record]]
            n = len(ag)
            oracle = oracle_history(mp.mpf(float(w_t)), mp.mpf(z), mp.mpf(dt),
                                    [mp.mpf(a) for a in ag])
            mirror = mirror_history(f, w_t, f(z), f(dt), ag)
            scale = max(abs(x) for row in oracle for x in row)
            unit = float(scale) if scale > 0 else 1.0
            x = cross_history(float(w_t), z, dt, ag)
            peak = max(row[3] for row in oracle)
            mpeak = max(row[3] for row in mirror)
            xpeak = max(row[3] for row in x)
            usp = float(mp.sqrt(2 * scale)) if scale > 0 else 1.0
            picks = []
            for j, i in enumerate((n // 3, 2 * n // 3, n - 1)):
                c = (seq + j) % 4
                picks.append(("energy_history", [float(w_t), z, dt, n], 4 * i + c,
                              (oracle[i][c], mirror[i][c], x[i][c], unit)))
            sargs = [z, dt, n, float(f(period))]
            picks.append(("input_energy_spectrum", sargs, 0, (peak, mpeak, xpeak, unit)))
            picks.append(("input_energy_spectrum", sargs, 1,
                          (mp.sqrt(2 * peak), np.sqrt(f(2) * mpeak),
                           math.sqrt(2 * max(xpeak, 0.0)), usp)))
            for function, args, index, (o, m, xv, u) in picks:
                err = abs(float(m) - float(o)) / (eps * u)
                stats["worst"] = max(stats["worst"], err)
                k = max(16.0, 2.0 ** math.ceil(math.log2(4 * err))) if err > 0 else 16.0
                ok = abs(float(xv) - float(o)) <= X_LIMIT * u
                stats["dropped"] += not ok
                rows.append([function, name, ",".join(map(modal.text, args)), record, str(index),
                             "-", modal.text(float(o)), modal.text(u), modal.text(k),
                             modal.text(float(xv)) if ok else "-"])
            seq += 1
    return rows


def errors(f: type) -> list[list[str]]:
    """Return the error rows (record sine) of float type f."""
    z, dt, per = float(f(0.02)), float(f(DT)), float(f(0.5))
    w = float(f(2 * np.pi) / f(per))
    nan = math.nan
    h, s = "energy_history", "input_energy_spectrum"
    table = [
        (h, "zero_dt", "dt", [w, z, 0.0, 4]),
        (h, "negative_dt", "dt", [w, z, -dt, 4]),
        (h, "nan_dt", "dt", [w, z, nan, 4]),
        (h, "empty_ag", "ag", [w, z, dt, 0]),
        (h, "nan_ag", "ag", [w, z, dt, 4]),
        (h, "short_out", "out", [w, z, dt, 4]),
        (h, "order_dt_ag", "dt", [w, z, 0.0, 0]),
        (h, "order_ag_out", "ag", [w, z, dt, 0]),
        (s, "empty_ag", "ag", [z, dt, 0, per]),
        (s, "nan_ag", "ag", [z, dt, 4, per]),
        (s, "zero_dt", "dt", [z, 0.0, 4, per]),
        (s, "nan_dt", "dt", [z, nan, 4, per]),
        (s, "negative_zeta", "zeta", [-1.0, dt, 4, per]),
        (s, "nan_zeta", "zeta", [nan, dt, 4, per]),
        (s, "empty_periods", "periods", [z, dt, 4]),
        (s, "zero_period", "periods", [z, dt, 4, 0.0]),
        (s, "nan_period", "periods", [z, dt, 4, per, nan]),
        (s, "short_out", "out", [z, dt, 4, per, per]),
        (s, "order_ag_dt", "ag", [z, 0.0, 0, per]),
        (s, "order_dt_zeta", "dt", [-1.0, 0.0, 4, per]),
        (s, "order_zeta_periods", "zeta", [-1.0, dt, 4]),
        (s, "order_periods_out", "periods", [z, dt, 4, 0.0, per]),
    ]
    return [[fn, case, ",".join(map(modal.text, args)), "sine", "0", f"InvalidInput:{name}",
             "nan", "nan", "nan", "-"] for fn, case, name, args in table]


def main() -> None:
    """Write both files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    out = ROOT / "tests" / "data"
    out.mkdir(exist_ok=True)
    for f, name in ((np.float64, "energy.tsv"), (np.float32, "energy_f32.tsv")):
        stats = {"worst": 0.0, "dropped": 0}
        with mp.workdps(DPS):
            rows = [*cases(f, stats), *errors(f)]
        tname = f.__name__.replace("float", "f")
        head = [
            (f"# generator: tools/oracle/gen_energy.py; python {sys.version.split()[0]}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
             f"date {date}"),
            (f"# file: {tname} rows of energy_history and input_energy_spectrum; inputs "
             f"rounded to {tname}"),
            ("# args: energy_history omega,zeta,dt,n; input_energy_spectrum zeta,dt,n,periods. "
             "record: of tests/fixtures/records.tsv (the first n values). index: 4 i + c of "
             "[E_K, E_D, E_S, E_I] (history); 0 = max E_I, 1 = equivalent velocity (spectrum)."),
            (f"# o: route O, mpmath at {DPS} digits. scale: max over the history of every "
             "energy (spectrum index 1: sqrt(2 scale))."),
            ("# bound rule: |y - o| <= k * eps * scale; k: the smallest power of two >= 4 * "
             "(error of the numpy float mirror in eps * scale), at least 16."),
            ("# x: route X, scipy solve_ivp and cumulative_trapezoid (coarse: dropped when "
             f"|x - o| > {X_LIMIT} scale); check |y - x| <= k * eps * scale + |x - o|."),
            (f"# largest mirror error (eps * scale): {stats['worst']:.2f}; "
             f"x dropped: {stats['dropped']}"),
            "function\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx",
        ]
        text = "\n".join([*head, *("\t".join(r) for r in rows)]) + "\n"
        (out / name).write_text(text, encoding="utf-8")
        print(name, len(rows), stats)


if __name__ == "__main__":
    main()
