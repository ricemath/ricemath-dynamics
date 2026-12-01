"""Write tests/data/modal_history.tsv and modal_history_f32.tsv (row MODAL-TIME-HISTORY).

Run: python -I tools/oracle/gen_modal_history.py --date YYYY-MM-DD. The modules formulas.py and
mirror.py and the file tests/fixtures/records.tsv are read only. The inputs of a row (the shear
building modes of scipy.linalg.eigh) are rounded to the float type of the file first.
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
from scipy import linalg as sla
from scipy import signal

ORACLE = pathlib.Path(__file__).resolve().parent
ROOT = ORACLE.parent.parent
sys.path.insert(0, str(ORACLE))
sys.dont_write_bytecode = True
fo = importlib.import_module("formulas")
mirror_module = importlib.import_module("mirror")
Mirror = mirror_module.Mirror

DPS = 60
DT = 0.01
SAMPLES = 300
INDICES = (1, 50, 150)  # and the last sample
X_LIMIT = 1e-3
ZETAS = (0.0, 0.02, 0.05)
# Story stiffnesses and floor masses of shear buildings of 2 to 5 storeys.
BUILDINGS = {
    "shear2": ([600.0, 400.0], [2.0, 1.5]),
    "shear3": ([900.0, 700.0, 500.0], [2.0, 2.0, 1.5]),
    "shear4": ([1600.0, 1400.0, 1100.0, 800.0], [3.0, 2.5, 2.5, 2.0]),
    "shear5": ([2500.0, 2200.0, 1900.0, 1500.0, 1000.0], [3.0, 3.0, 2.5, 2.5, 2.0]),
}


def text(v: float) -> str:
    """Return the shortest round-trip text of a float64 value."""
    return "nan" if math.isnan(v) else ("inf" if math.isinf(v) else repr(float(v)))


def records() -> dict[str, list[float]]:
    """Return the records of tests/fixtures/records.tsv."""
    path = ROOT / "tests" / "fixtures" / "records.tsv"
    lines = [x for x in path.read_text(encoding="utf-8").splitlines() if not x.startswith("#")]
    split = [x.split("\t") for x in lines[1:]]
    return {name: [float(v) for v in values.split(",")] for name, values in split}


def building(name: str) -> dict:
    """Return the matrices and the modes (phi row j is mode j) of one shear building."""
    ks, ms = BUILDINGS[name]
    n = len(ks)
    k = np.zeros((n, n))
    for i, kv in enumerate(ks):
        k[i, i] += kv
        if i > 0:
            k[i - 1, i - 1] += kv
            k[i - 1, i] -= kv
            k[i, i - 1] -= kv
    m = np.diag(ms)
    omega2, vec = sla.eigh(k, m)
    phi = vec.T
    gamma = (phi @ m @ np.ones(n)) / np.einsum("ji,ik,jk->j", phi, m, phi)
    return {"n": n, "k": k, "m": m, "omega2": omega2, "phi": phi, "gamma": gamma}


def full_system(b: dict, zeta: float, ag: list[float]) -> np.ndarray:
    """Return route X: scipy.signal.lsim of the full system M u'' + C u' + K u = -M 1 ag."""
    n, m, phi = b["n"], b["m"], b["phi"]
    modal_mass = np.einsum("ji,ik,jk->j", phi, m, phi)
    diag = np.diag(2 * zeta * np.sqrt(b["omega2"]) / modal_mass)
    c = m @ phi.T @ diag @ phi @ m
    a = np.block([[np.zeros((n, n)), np.eye(n)],
                  [-np.linalg.solve(m, b["k"]), -np.linalg.solve(m, c)]])
    load = np.concatenate([np.zeros(n), -np.ones(n)]).reshape(2 * n, 1)
    system = signal.StateSpace(a, load, np.eye(2 * n), np.zeros((2 * n, 1)))
    t = np.arange(len(ag)) * DT
    _, y, _ = signal.lsim(system, np.array(ag), t, interp=True)
    return y[:, :n]


class RoundedMirror(Mirror):
    """The mirror with exp, cos and sin rounded from float64 (zeta < 1 only).

    The float32 routines of numpy can be 1 ulp off where libm is not, and the recurrence adds
    that difference up over the record, so the plain mirror can understate the error.
    """

    def transition(self, w: np.floating, z: np.floating, t: np.floating) -> tuple:
        """Return E*C and E*S by the method of src/free.rs."""
        f = self.f
        b2 = w * w * ((f(1) - z) * (f(1) + z))
        e = f(np.exp(np.float64(-(z * w * t))))
        if abs(b2) * t * t < f(0.0625):
            y = -(b2 * t * t)
            cs = ss = f(1)
            for d in reversed(mirror_module.C_SERIES):
                cs = f(1) + y / f(d) * cs
            for d in reversed(mirror_module.S_SERIES):
                ss = f(1) + y / f(d) * ss
            return e * cs, e * (t * ss)
        b = np.sqrt(b2)
        angle = np.float64(b * t)
        return e * f(np.cos(angle)), e * (f(np.sin(angle)) / b)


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

    def inputs(self, b: dict) -> tuple[list[float], list[float], list[float]]:
        """Return omega2, phi (flat) and gamma rounded to the type."""
        return ([self.r(v) for v in b["omega2"]], [self.r(v) for v in b["phi"].ravel()],
                [self.r(v) for v in b["gamma"]])

    def line(self, case: str, args: list[float], record: str, tail: list[str]) -> None:
        """Add one row; tail = index, error, o, scale, k, x."""
        self.rows.append(["modal_time_history", "-", case, ",".join(text(a) for a in args),
                          record, *tail])

    def case(self, name: str, record: str, values: list[float], setup: tuple) -> None:
        """Add the value rows of one case; setup = (building, zeta, dof)."""
        b, zeta, dof = setup
        n = b["n"]
        omega2, phi, gamma = self.inputs(b)
        z, dt = self.r(zeta), self.r(DT)
        ag = [self.r(v) for v in values[:SAMPLES]]
        oracle = [mp.mpf(0)] * len(ag)
        scale = mp.mpf(0)
        f = self.dtype
        mirror = [f(0)] * len(ag)
        for j in range(n):
            w = mp.sqrt(mp.mpf(omega2[j]))
            d = fo.piecewise(w, mp.mpf(z), mp.mpf(dt), [mp.mpf(v) for v in ag],
                             (mp.mpf(0), mp.mpf(0)))
            c = mp.mpf(phi[j * n + dof]) * mp.mpf(gamma[j])
            oracle = [s - c * row[0] for s, row in zip(oracle, d, strict=True)]
            scale += abs(c) * max(abs(row[0]) for row in d)
            dm = RoundedMirror(f).piecewise(np.sqrt(f(omega2[j])), z, dt, ag, (0.0, 0.0))
            cm = f(phi[j * n + dof]) * f(gamma[j])
            mirror = [s - cm * row[0] for s, row in zip(mirror, dm, strict=True)]
        x = full_system(b, zeta, values[:SAMPLES])[:, dof]
        unit = float(scale) if scale > 0 else 1.0
        args = [n, dof, z, dt, len(ag), *omega2, *phi, *gamma]
        for k_index in sorted({min(k, len(ag) - 1) for k in INDICES} | {len(ag) - 1}):
            o = float(oracle[k_index])
            err = abs(float(mirror[k_index]) - o) / (self.eps * unit)
            self.worst = max(self.worst, err)
            k = max(16.0, 2.0 ** math.ceil(math.log2(4 * err))) if err > 0 else 16.0
            cross = "-"
            if abs(float(x[k_index]) - o) <= X_LIMIT * unit:
                cross = text(float(x[k_index]))
            else:
                self.x_dropped += 1
            self.line(name, args, record,
                      [str(k_index), "-", text(o), text(unit), text(k), cross])

    def errors(self) -> None:
        """Add the error rows (record sine, shear2, 4 samples)."""
        omega2, phi, gamma = self.inputs(building("shear2"))
        base = {"n": 2, "dof": 0, "zeta": self.r(0.02), "dt": self.r(DT), "samples": 4,
                "omega2": omega2, "phi": phi, "gamma": gamma}
        bad = math.nan
        table = [
            ("bad_n", "n", {"n": 0}),
            ("short_omega2", "omega2", {}),
            ("short_phi", "phi", {}),
            ("short_gamma", "gamma", {}),
            ("empty_ag", "ag", {"samples": 0}),
            ("short_work", "work", {}),
            ("short_out", "out", {}),
            ("zero_omega2", "omega2", {"omega2": [0.0, omega2[1]]}),
            ("negative_omega2", "omega2", {"omega2": [omega2[0], -1.0]}),
            ("nan_omega2", "omega2", {"omega2": [bad, omega2[1]]}),
            ("dof_n", "dof", {"dof": 2}),
            ("nan_phi", "phi", {"phi": [bad, *phi[1:]]}),
            ("inf_gamma", "gamma", {"gamma": [gamma[0], math.inf]}),
            ("negative_zeta", "zeta", {"zeta": -1.0}),
            ("nan_ag", "ag", {}),
            ("zero_dt", "dt", {"dt": 0.0}),
            ("order_omega2_dof", "omega2", {"omega2": [0.0, 0.0], "dof": 2}),
        ]
        for case, name, change in table:
            a = base | change
            args = [a["n"], a["dof"], a["zeta"], a["dt"], a["samples"], *a["omega2"], *a["phi"],
                    *a["gamma"]]
            self.line(case, args, "sine",
                      ["0", f"InvalidInput:{name}", "nan", "nan", "nan", "-"])

    def write(self, path: pathlib.Path, date: str) -> None:
        """Write the file with its header."""
        name = "f64" if self.dtype is np.float64 else "f32"
        head = [
            (f"# generator: tools/oracle/gen_modal_history.py; python {sys.version.split()[0]}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
             f"date {date}"),
            f"# file: {name} rows of modal_time_history; inputs and records rounded to {name}",
            ("# args: n, dof, zeta, dt, samples, omega2 (m), phi (m m), gamma (m). record: of "
             "tests/fixtures/records.tsv (the first samples values). index: the sample k."),
            f"# o: route O, mpmath at {DPS} digits. scale: sum_j |phi gamma| max_k |D_j|.",
            ("# bound rule: |y - o| <= k * eps * scale; k: the smallest power of two >= 4 * "
             "(error of the numpy float mirror in eps * scale), at least 16. The mirror takes exp, "
             "cos and sin in float64 and rounds them to the type, as libm does to 1 ulp."),
            (f"# x: route X, scipy.signal.lsim of the full system (coarse: dropped when |x - o| > "
             f"{X_LIMIT} scale); check |y - x| <= k * eps * scale + |x - o|."),
            f"# largest mirror error (eps * scale): {self.worst:.2f}; x dropped: {self.x_dropped}",
            "function\tmethod\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx",
        ]
        lines = [*head, *("\t".join(r) for r in self.rows)]
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Write both files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = DPS
    recs = records()
    plan = [(b, r, z) for b in BUILDINGS for r in ("quake", "sine") for z in ZETAS]
    plan += [(b, "unit", 0.02) for b in BUILDINGS] + [(b, "zero", 0.0) for b in ("shear2",
                                                                                "shear5")]
    out = ROOT / "tests" / "data"
    out.mkdir(exist_ok=True)
    for dtype, name in ((np.float64, "modal_history.tsv"), (np.float32, "modal_history_f32.tsv")):
        f = File(dtype)
        for i, (bname, rname, zeta) in enumerate(plan):
            b = building(bname)
            dof = b["n"] - 1 if i % 2 == 0 else i // 2 % b["n"]
            f.case(f"{bname}_{rname}_{i}", rname, recs[rname], (b, zeta, dof))
        f.errors()
        f.write(out / name, date)
        values = sum(r[6] == "-" for r in f.rows)
        crossed = sum(r[10] != "-" for r in f.rows)
        print(name, "values", values, "errors", len(f.rows) - values, "x", crossed,
              "worst", round(f.worst, 2), "cases", len(plan))


if __name__ == "__main__":
    main()
