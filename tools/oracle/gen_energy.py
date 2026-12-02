"""Write tests/data/energy.tsv and energy_f32.tsv (row DYN-ENERGY-HISTORY-AND-INPUT-ENERGY-SPECTRUM).

Run: nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I tools/oracle/gen_energy.py
--date YYYY-MM-DD. The modules formulas.py and gen_modal_history.py and the file
tests/fixtures/records.tsv are read only. Route O is the exact step of formulas.py and the
trapezoid sums in mpmath at 60 digits; route X is scipy solve_ivp and cumulative_trapezoid.
"""

from __future__ import annotations

import argparse
import importlib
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
sys.dont_write_bytecode = True
fo = importlib.import_module("formulas")
modal = importlib.import_module("gen_modal_history")

DPS = 60
DT = 0.01
PERIODS = (0.05, 0.5, 5.0)
ZETAS = (0.0, 0.02, 0.05)
RECORDS = ("quake", "sine", "unit")
X_LIMIT = 1e-4


def text(v: float) -> str:
    """Return the shortest round-trip text of a float64 value."""
    return "nan" if math.isnan(v) else ("inf" if math.isinf(v) else repr(float(v)))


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


class File:
    """The rows of one float type."""

    def __init__(self, dtype: type) -> None:
        """Bind the float type."""
        self.dtype = dtype
        self.eps = float(np.finfo(dtype).eps)
        self.rows: list[list[str]] = []
        self.worst = 0.0
        self.x_dropped = 0

    def r(self, v: float) -> float:
        """Return v rounded to the type."""
        return float(self.dtype(v))

    def line(self, function: str, case: str, args: list[float], record: str,
             tail: list[str]) -> None:
        """Add one row; tail = index, error, o, scale, k, x."""
        self.rows.append([function, case, ",".join(text(a) for a in args), record, *tail])

    def bound(self, err: float) -> float:
        """Return k for a mirror error in eps * scale."""
        self.worst = max(self.worst, err)
        return max(16.0, 2.0 ** math.ceil(math.log2(4 * err))) if err > 0 else 16.0

    def case(self, name: str, record: str, values: list[float], period: float, zeta: float,
             seq: int) -> None:
        """Add the history rows and the spectrum rows of one case."""
        f = self.dtype
        w_t = f(2 * np.pi) / f(self.r(period))
        z, dt = self.r(zeta), self.r(DT)
        ag = [self.r(v) for v in values]
        n = len(ag)
        oracle = oracle_history(mp.mpf(float(w_t)), mp.mpf(z), mp.mpf(dt),
                                [mp.mpf(a) for a in ag])
        mirror = mirror_history(f, w_t, f(z), f(dt), ag)
        scale = max(abs(x) for row in oracle for x in row)
        unit = float(scale) if scale > 0 else 1.0
        x = cross_history(float(w_t), z, dt, ag)
        for j, i in enumerate((n // 3, 2 * n // 3, n - 1)):
            c = (seq + j) % 4
            o = float(oracle[i][c])
            k = self.bound(abs(float(mirror[i][c]) - o) / (self.eps * unit))
            cross = "-"
            if abs(x[i][c] - o) <= X_LIMIT * unit:
                cross = text(x[i][c])
            else:
                self.x_dropped += 1
            self.line("energy_history", name, [float(w_t), z, dt, n], record,
                      [str(4 * i + c), "-", text(o), text(unit), text(k), cross])
        peak = max(row[3] for row in oracle)
        mpeak = max(row[3] for row in mirror)
        xpeak = max(row[3] for row in x)
        pairs = [(peak, mpeak, xpeak),
                 (mp.sqrt(2 * peak), np.sqrt(f(2) * mpeak), math.sqrt(2 * max(xpeak, 0.0)))]
        for c, (o, m, xv) in enumerate(pairs):
            u = unit if c == 0 else float(mp.sqrt(2 * scale)) if scale > 0 else 1.0
            k = self.bound(abs(float(m) - float(o)) / (self.eps * u))
            cross = text(float(xv)) if abs(float(xv) - float(o)) <= X_LIMIT * u else "-"
            self.x_dropped += cross == "-"
            self.line("input_energy_spectrum", name, [z, dt, n, self.r(period)], record,
                      [str(c), "-", text(float(o)), text(u), text(k), cross])

    def errors(self) -> None:
        """Add the error rows (record sine)."""
        z, dt = self.r(0.02), self.r(DT)
        per = self.r(0.5)
        w = float(self.dtype(2 * np.pi) / self.dtype(per))
        bad = math.nan
        hist = [
            ("zero_dt", "dt", [w, z, 0.0, 4]),
            ("negative_dt", "dt", [w, z, -dt, 4]),
            ("nan_dt", "dt", [w, z, bad, 4]),
            ("empty_ag", "ag", [w, z, dt, 0]),
            ("nan_ag", "ag", [w, z, dt, 4]),
            ("short_out", "out", [w, z, dt, 4]),
            ("order_dt_ag", "dt", [w, z, 0.0, 0]),
            ("order_ag_out", "ag", [w, z, dt, 0]),
        ]
        for case, name, args in hist:
            self.line("energy_history", case, args, "sine",
                      ["0", f"InvalidInput:{name}", "nan", "nan", "nan", "-"])
        spec = [
            ("empty_ag", "ag", [z, dt, 0, per]),
            ("nan_ag", "ag", [z, dt, 4, per]),
            ("zero_dt", "dt", [z, 0.0, 4, per]),
            ("nan_dt", "dt", [z, bad, 4, per]),
            ("negative_zeta", "zeta", [-1.0, dt, 4, per]),
            ("nan_zeta", "zeta", [bad, dt, 4, per]),
            ("empty_periods", "periods", [z, dt, 4]),
            ("zero_period", "periods", [z, dt, 4, 0.0]),
            ("nan_period", "periods", [z, dt, 4, per, bad]),
            ("short_out", "out", [z, dt, 4, per, per]),
            ("order_ag_dt", "ag", [z, 0.0, 0, per]),
            ("order_dt_zeta", "dt", [-1.0, 0.0, 4, per]),
            ("order_zeta_periods", "zeta", [-1.0, dt, 4]),
            ("order_periods_out", "periods", [z, dt, 4, 0.0, per]),
        ]
        for case, name, args in spec:
            self.line("input_energy_spectrum", case, args, "sine",
                      ["0", f"InvalidInput:{name}", "nan", "nan", "nan", "-"])

    def write(self, path: pathlib.Path, date: str) -> None:
        """Write the file with its header."""
        name = "f64" if self.dtype is np.float64 else "f32"
        head = [
            (f"# generator: tools/oracle/gen_energy.py; python {sys.version.split()[0]}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
             f"date {date}"),
            f"# file: {name} rows of energy_history and input_energy_spectrum; inputs rounded to "
            f"{name}",
            ("# args: energy_history omega,zeta,dt,n; input_energy_spectrum zeta,dt,n,periods. "
             "record: of tests/fixtures/records.tsv (the first n values). index: 4 i + c of "
             "[E_K, E_D, E_S, E_I] (history); 0 = max E_I, 1 = equivalent velocity (spectrum)."),
            (f"# o: route O, mpmath at {DPS} digits. scale: max over the history of every "
             "energy (spectrum index 1: sqrt(2 scale))."),
            ("# bound rule: |y - o| <= k * eps * scale; k: the smallest power of two >= 4 * "
             "(error of the numpy float mirror in eps * scale), at least 16."),
            ("# x: route X, scipy solve_ivp and cumulative_trapezoid (coarse: dropped when "
             f"|x - o| > {X_LIMIT} scale); check |y - x| <= k * eps * scale + |x - o|."),
            f"# largest mirror error (eps * scale): {self.worst:.2f}; x dropped: {self.x_dropped}",
            "function\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx",
        ]
        lines = [*head, *("\t".join(r) for r in self.rows)]
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Write both files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = DPS
    recs = modal.records()
    out = ROOT / "tests" / "data"
    out.mkdir(exist_ok=True)
    for dtype, name in ((np.float64, "energy.tsv"), (np.float32, "energy_f32.tsv")):
        f = File(dtype)
        seq = 0
        for rname in RECORDS:
            for zeta in ZETAS:
                for period in PERIODS:
                    f.case(f"{rname}_{zeta}_{period}", rname, recs[rname], period, zeta, seq)
                    seq += 1
        f.errors()
        f.write(out / name, date)
        print(name, len(f.rows), "worst", round(f.worst, 2), "x dropped", f.x_dropped)


if __name__ == "__main__":
    main()
