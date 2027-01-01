"""Fresh SVERIF oracle points from approved mpmath, numpy and scipy routes.

Run from the repository root: python3 tools/sverif/fresh_points.py [--upstream-src PATH]
Legacy rows share f32-exact inputs. Core rows carry precision-specific inputs and bounds.
"""

import argparse
import datetime as dt
import importlib
import math
import struct
import sys
from collections.abc import Callable
from itertools import chain, starmap
from pathlib import Path
from types import ModuleType
from typing import SupportsFloat

import mpmath as mp

# Numeric value: mpf or float.
Num = float | mp.mpf

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
F = importlib.import_module("formulas")

LCG_MUL = 6364136223846793005
LCG_ADD = 1442695040888963407
LCG_MASK = (1 << 64) - 1


def f32(x: float) -> float:
    """Round `x` to the nearest f32 value."""
    return float(struct.unpack("f", struct.pack("f", x))[0])


def fmt(v: SupportsFloat) -> str:
    """Print a number with 17 significant digits."""
    return f"{float(v):.17g}"


def fixture_inputs() -> set[tuple[str, tuple[float, ...]]]:
    """Return the (function, rounded args) pairs of both fixture files, f64 and f32 rounding."""
    seen: set[tuple[str, tuple[float, ...]]] = set()
    for name in ("cases.tsv", "cases_f32.tsv"):
        with (ROOT / "tests" / "fixtures" / name).open() as fh:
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


def load_upstream(path: str | None) -> tuple[str, ModuleType | None, ModuleType | None]:
    """Return (name, scipy.linalg, numpy) or ("none", None, None)."""
    if not path:
        return "none", None, None
    sys.path.insert(0, path)
    try:
        sl = importlib.import_module("scipy.linalg")
        np = importlib.import_module("numpy")
    except ImportError:
        print("MISSING TOOL: scipy/numpy (not importable from the upstream path)", file=sys.stderr)
        raise SystemExit(1) from None
    return "scipy-expm", sl, np


class Collector:
    """Draw inputs, drop the ones that are in the fixtures, and keep the oracle values."""

    def __init__(
        self, seen: set, seed: int, mods: tuple[ModuleType | None, ModuleType | None]
    ) -> None:
        """Keep the fixture set, the fixed seed and the optional (scipy.linalg, numpy) pair."""
        self.seen = seen
        self.state = seed
        self.sl, self.np = mods
        self.rows: list[tuple] = []

    def u(self, lo: float, hi: float) -> float:
        """Draw one value in [lo, hi) from a fixed-seed generator: same rows on every run."""
        self.state = (self.state * LCG_MUL + LCG_ADD) & LCG_MASK
        return lo + (hi - lo) * ((self.state >> 11) / float(1 << 53))

    def add(self, fn: str, args: tuple, vals: Callable, upv: str = "-") -> None:
        """Keep one row unless its rounded input is a fixture input."""
        args = tuple(f32(a) for a in args)
        if (fn, args) in self.seen:
            return
        self.rows.append((fn, args, vals(*[mp.mpf(a) for a in args]), upv))

    def upstream_free(self, a32: tuple) -> str:
        """Return the upstream matrix-exponential value of a free response, or `-`."""
        if self.sl is None:
            return "-"
        w, zz, u0, v0, t = a32
        np = self.np
        if np is None or self.sl is None:
            return "-"
        m = np.array([[0, 1], [-w * w, -2 * zz * w]]) * t
        x = self.sl.expm(m) @ np.array([u0, v0])
        return ",".join(fmt(v) for v in (x[0], x[1], -2 * zz * w * x[1] - w * w * x[0]))

    def free(self) -> None:
        """Free response: ten points per damping ratio, both sides of zeta = 1, up to 1e4."""
        for z in (0.0, 0.05, 1.0 - 2.0**-24, 1.0, 1.0 + 1e-6, 2.0, 50.0, 1e4):
            for _ in range(10):
                args = (self.u(0.3, 40), z, self.u(-2, 2), self.u(-3, 3), self.u(0.01, 6))
                upv = self.upstream_free(tuple(f32(a) for a in args))
                self.add("free_response", args, F.free, upv)

    def wt(self, w: float) -> float:
        """Draw a time with omega t in [0.5, 12): the response is not near its start value."""
        return self.u(0.5, 12) / f32(w)

    def simple(self) -> None:
        """Harmonic, resonance, step, rectangular-pulse and ramp responses: ten points each."""
        for z, r in ((0.02, 0.9137), (0.3, 1.0), (0.7, 0.4321), (0.01, 1.0001),
                     (0.0, 0.5), (1.0, 7.25)):
            self.add("harmonic_response", (z, r), F.harmonic)
        for _ in range(4):
            self.add("harmonic_response", (self.u(0, 2), self.u(0.05, 5)), F.harmonic)
        for z in (0.0123, 0.2718, 0.7070, 0.7072, 1.5):
            self.add("resonance_peak", (z,), F.peak)
        for _ in range(5):
            self.add("resonance_peak", (self.u(0.002, 0.65),), F.peak)
        for z in (0.0, 0.07, 1.0, 3.0, 0.01, 0.3, 0.6, 0.95, 1.2, 10.0):
            w = self.u(0.5, 30)
            self.add("step_response", (w, z, self.wt(w)), F.step_r)
        for z in (0.0, 0.02, 0.1, 0.5, 0.9, 1.0, 1.5, 0.05, 0.3, 4.0):
            w = self.u(0.5, 30)
            self.add("rectangular_pulse_response", (w, z, self.u(0.5, 6) / w, self.wt(w)),
                     F.rect_r)
        for z in (0.0, 0.02, 0.1, 0.5, 0.9, 1.0, 1.5, 0.05, 0.3, 4.0):
            w = self.u(0.5, 30)
            self.add("ramp_step_response", (w, z, self.u(0.5, 6) / w, self.wt(w)), F.ramp_r)

    def identification(self) -> None:
        """Damping identification functions: ten points each."""
        for _ in range(10):
            args = (self.u(0, 2), self.u(0, 0.02), self.u(0.5, 60))
            self.add("rayleigh_ratio", args, lambda a0, a1, w: [a0 / (2 * w) + a1 * w / 2])
        for c in (1, 2, 3, 4, 5, 8, 10, 13, 20, 30):
            u1 = self.u(0.5, 4)
            self.add("zeta_from_decay", (u1, u1 * self.u(0.05, 0.95), float(c)),
                     lambda a, b, n: [F.decay(a, b, int(n))])
        for _ in range(10):
            f1 = self.u(0.5, 30)
            self.add("zeta_from_half_power", (f1, f1 * self.u(1.0005, 1.9)),
                     lambda a, b: [F.half_power(a, b)])
        for _ in range(10):
            w1 = self.u(0.5, 10)
            args = (w1, self.u(0.005, 0.1), w1 * self.u(1.2, 8), self.u(0.005, 0.1))
            self.add("rayleigh_coefficients", args,
                     lambda wi, zi, wj, zj: F.rayleigh(wi, wj, zi, zj))

    def scans(self) -> list[str]:
        """D4.3, D4.4 and D4.9: numerical scans that use no closed-form peak or half-power formula.

        Columns: scan name, inputs (f32 exact), scan values (17 digits), `-`, `scan`.
        """
        rows = []
        for _ in range(10):
            z = mp.mpf(f32(self.u(0.01, 0.6)))
            r, amp = golden(lambda r, z=z: amplitude(z, r), mp.mpf(0), mp.mpf(1))
            if abs(r - F.peak(z)[0]) > mp.mpf(10) ** -25:
                message = "harmonic peak scan disagrees with the closed form"
                raise ValueError(message)
            rows.append(scan_line("scan_peak", [z], [r, amp]))
        for _ in range(10):
            w, z = (mp.mpf(f32(self.u(0.5, 30))), mp.mpf(f32(self.u(0.01, 0.9))))
            end = 4 * mp.pi / w
            grid = [end * i / 2000 for i in range(2001)]
            best = max(range(1, 2000), key=lambda i, w=w, z=z: F.step_r(w, z, grid[i])[0])
            t, u = golden(lambda t, w=w, z=z: F.step_r(w, z, t)[0], grid[best - 1],
                          grid[best + 1])
            rows.append(scan_line("scan_step", [w, z], [t, u]))
        for _ in range(10):
            z = mp.mpf(f32(self.u(0.005, 0.3)))
            rp, amp = golden(lambda r, z=z: amplitude(z, r), mp.mpf(0), mp.mpf(1))
            half = amp / mp.sqrt(2)
            r1 = bisect(lambda r, z=z, h=half: amplitude(z, r) - h, mp.mpf(0), rp)
            r2 = bisect(lambda r, z=z, h=half: h - amplitude(z, r), rp, mp.mpf(10))
            # The expected crate value at the r1, r2 of each type, from the rounded scan values.
            by_type = [F.half_power(mp.mpf(rnd(r1)), mp.mpf(rnd(r2))) for rnd in (float, f32)]
            rows.append(scan_line("scan_half_power", [z], [r1, r2, *by_type]))
        return rows


def amplitude(z: Num, r: Num) -> Num:
    """Displacement amplification of a harmonic load: the scanned function."""
    return 1 / mp.sqrt((1 - r * r) ** 2 + (2 * z * r) ** 2)


def golden(f: Callable, a: Num, b: Num) -> tuple[Num, Num]:
    """Return (x, f(x)) at the maximum of a unimodal `f` on [a, b] by golden-section search."""
    g = (mp.sqrt(5) - 1) / 2
    for _ in range(300):
        c, d = b - g * (b - a), a + g * (b - a)
        if f(c) >= f(d):
            b = d
        else:
            a = c
    x = (a + b) / 2
    return x, f(x)


def bisect(f: Callable, a: Num, b: Num) -> Num:
    """Return the root of `f` in [a, b], with f(a) < 0 < f(b)."""
    for _ in range(300):
        m = (a + b) / 2
        if f(m) < 0:
            a = m
        else:
            b = m
    return (a + b) / 2


def scan_line(fn: str, args: list, values: list) -> str:
    """Serialize one scan row."""
    return "\t".join([fn, ",".join(map(fmt, args)), ",".join(map(fmt, values)), "-", "scan"])


def core_rows() -> list[str]:
    """Independent affine-state expm and scipy FOH lsim, with explicit spec scales.

    The bound follows the fixture rule: power-of-two k >= 4 mirror error,
    at least 16. No crate output is used to generate a bound.
    """
    np = importlib.import_module("numpy")
    signal = importlib.import_module("scipy.signal")
    rows = []
    for precision in ("f32", "f64"):
        rounded = f32 if precision == "f32" else float
        for zeta in (1 - 2**-24, 1.0, 1 + 2**-23):
            for delta in (1e-8, 0.125, 1e8):
                args = [rounded(v) for v in (1, zeta, delta, 0.25, -0.5,
                                             0.125, -0.75, 0.5, 0.25, -0.125)]
                w, z, step, u0, v0, *load = map(mp.mpf, args)
                history = F.piecewise_s(w, z, step, load, (u0, v0))
                direct = F.piecewise(w, z, step, load, (u0, v0))
                scales = [max(abs(r[c]) for r in history) * (1 + w*i*step)
                          for i in range(len(load)) for c in range(3)]
                values = [v for r in history for v in r]
                for a, b, scale in zip(values, [v for r in direct for v in r], scales,
                                       strict=True):
                    if abs(a-b) > mp.mpf("1e-35") * scale:
                        message = "high precision formula/expm disagreement"
                        raise ValueError(message)
                times = np.arange(len(load)) * float(step)
                _, _, states = signal.lsim(([[0, 1], [-float(w*w), -float(2*z*w)]],
                                           [[0], [1]], np.eye(2), np.zeros((2, 1))),
                                          U=list(map(float, load)), T=times,
                                          X0=[float(u0), float(v0)])
                external = [[u, v, float(p)-float(2*z*w)*v-float(w*w)*u]
                            for (u, v), p in zip(states, load, strict=True)]
                rows.append(core_line("piecewise_exact", precision, args, values,
                                      ([v for r in external for v in r], scales)))
        for record in range(5):
            load = [rounded(((i*i + 3*i + record*7) % 19 - 9) / 8)
                    for i in range(17 + record)]
            for zeta in (0, 0.05, 1.0):
                for period in (0.02, 10):
                    args = [rounded(v) for v in (0.01, zeta, period)] + load
                    step, z, per = map(mp.mpf, args[:3])
                    w = 2*mp.pi/per
                    history = F.piecewise_s(w, z, step, [-mp.mpf(p) for p in load],
                                            (mp.mpf(0), mp.mpf(0)))
                    _, _, states = signal.lsim(
                        ([[0, 1], [-float(w*w), -float(2*z*w)]], [[0], [-1]],
                         np.eye(2), np.zeros((2, 1))), U=load,
                        T=np.arange(len(load))*float(step))
                    sd = max(abs(r[0]) for r in history)
                    xo = max(abs(r[0]) for r in states)
                    for fn, values, external in (
                        ("response_spectrum", [sd, w*sd, w*w*sd],
                         [xo, float(w)*xo, float(w*w)*xo]),
                        ("response_spectrum_total",
                         [max(abs(r[1]) for r in history),
                          max(abs(2*z*w*r[1]+w*w*r[0]) for r in history)],
                         [max(abs(r[1]) for r in states),
                          max(abs(float(2*z*w)*r[1]+float(w*w)*r[0]) for r in states)])):
                        scales = spectrum_scales(fn, values, load, w, step)
                        rows.append(core_line(fn, precision, args, values, (external, scales)))
    return rows


def _f_period(w: Num, z: Num) -> list:
    return [2 * mp.pi / w + 0 * z]


def _f_damped(w: Num, z: Num) -> list:
    return [w * mp.sqrt(1 - z * z)]


def _f_ratio(a0: Num, a1: Num, w: Num) -> list:
    return [a0 / (2 * w) + a1 * w / 2]


def _f_half(f1: Num, f2: Num) -> list:
    return [F.half_power(f1, f2)]


def _f_cqc(b: Num, z: Num) -> list:
    return [F.cqc_rho(b, z)]


def _f_step(w: Num, z: Num, t: Num) -> list:
    return F.step_r(w, z, t)


def _f_free(w: Num, z: Num, u0: Num, v0: Num, t: Num) -> list:
    return F.free(w, z, u0, v0, t)


def _f_harm(z: Num, r: Num) -> list:
    return F.harmonic(z, r)


def _f_decay(a: Num, b: Num) -> list:
    return [F.decay(a, b, 3)]


_ONE = 1 - 2**-10
# (name, function, per-input ranges, special points, cycles)
UNC_FAMILIES: list = [
    ("period", _f_period, [(0.5, 40), (0.0, 0.9)],
     [(0.01, 0.0), (40.0, 0.999), (1, 0.5), (3, _ONE)], None),
    ("damped_omega", _f_damped, [(0.5, 40), (0.0, 0.9)],
     [(0.01, 0.0), (40.0, 0.999), (2, 0.25), (3, _ONE)], None),
    ("rayleigh_ratio", _f_ratio, [(0.01, 2), (0.001, 0.2), (0.5, 40)],
     [(0.01, 0.001, 0.5), (2, 0.2, 40), (1, 0.05, 1.0), (0.0, 0.01, 7.0)], None),
    ("zeta_from_decay", _f_decay, [(1.0, 5.0), (0.05, 0.9)],
     [(1.5, 1.4990), (5, 0.001), (2, 1.9999), (8, 1.0)], 3),
    ("cqc_correlation", _f_cqc, [(0.1, 3), (0.001, 0.5)],
     [(0.1, 0.001), (3, 0.5), (1.0, 0.05), (1.0 + 2**-12, 0.05)], None),
    ("zeta_from_half_power", _f_half, [(1.0, 5.0), (6.0, 9.0)],
     [(1.0, 1.25), (5, 5.0 + 2**-8), (2, 3), (1, 1.0 + 2**-12)], None),
    ("step_response", _f_step, [(0.5, 40), (0.0, 0.999), (0.0, 5)],
     [(0.5, 0.0, 0.0), (40, 0.999, 5), (2, _ONE, 1), (2, 1 + 2**-10, 1)], None),
    ("free_response", _f_free, [(0.5, 40), (0.0, 0.999), (-2, 2), (-2, 2), (0.0, 5)],
     [(0.5, 0.0, 1, 0, 0), (40, 0.999, 1, -1, 5), (2, _ONE, 1, 0.5, 1),
      (2, 1 + 2**-10, 1, 0.5, 1)], None),
    ("harmonic_response", _f_harm, [(0.0, 0.9), (0.0, 3)],
     [(0.0, 0.5), (0.999, 3.0), (0.05, 1 - 2**-10), (0.05, 1 + 2**-10)], None),
]


def _partial(fn: Callable, x: list, i: int, j: int, t: Num) -> Num:
    """Output j of fn with input i replaced by t."""
    y = x.copy()
    y[i] = t
    return fn(*y)[j]


def _unc_sigma(fn: Callable, x: list, std: tuple, n_out: int) -> list:
    """First-order sigma of each output from mpmath derivatives."""
    sig = [mp.mpf(0)] * n_out
    for i, xi in enumerate(x):
        for j in range(n_out):
            d = mp.diff(lambda t, i=i, j=j: _partial(fn, x, i, j, t), xi)
            sig[j] += (d * mp.mpf(std[i])) ** 2
    return [mp.sqrt(s) for s in sig]


def _unc_row(name: str, fn: Callable, p: tuple, cycles: int | None) -> str:
    """One `_propagate` row for the point p."""
    std = tuple(f32(max(abs(v), 0.1) * 0.02) for v in p)
    x = [mp.mpf(v) for v in p]
    outs = fn(*x)
    sig = _unc_sigma(fn, x, std, len(outs))
    vals = list(chain.from_iterable(zip(outs, sig, strict=True)))
    scales = [max(abs(v), mp.mpf(10) ** -30) for v in vals]
    args = [*p, *std, *([cycles] if cycles else [])]
    kind = "unc"
    k = 64
    if name == "free_response" and abs(p[1] - 1) < 2**-9:
        kind = "unc-seam"  # a seam near zeta = 1: sigma may be wider than first order
    if name == "zeta_from_decay":
        k = 64 * 2 ** math.ceil(math.log2(max(1, 1 / abs(float(mp.log(x[0] / x[1]))))))
    return "\t".join([name + "_propagate", ",".join(map(fmt, args)),
                      ",".join(map(fmt, vals)), "-",
                      ",".join(map(fmt, scales)),
                      ",".join([str(k)] * len(vals)), kind])


def unc_rows() -> list[str]:
    """Rows for the `_propagate` and `_u` forms: value and sigma of every output.

    Inputs are f32 exact, are not fixture inputs and are drawn in the range, near each end of
    the range and on both sides of a regime change. Values come from mpmath at 50 digits; each
    sigma is the root of the sum of (derivative * std)^2 with the derivative from mpmath, never
    from the crate. Columns: function, values then std (then cycles), value and sigma of each
    output, "-", scales, per-value k, "unc".
    """
    fx = fixture_inputs()
    state = 20261226

    def draw(lo: float, hi: float) -> float:
        nonlocal state
        state = (state * LCG_MUL + LCG_ADD) & LCG_MASK
        return f32(lo + (hi - lo) * ((state >> 11) / 2**53))

    rows = []
    for name, fn, ranges, specials, cycles in UNC_FAMILIES:
        points = [tuple(starmap(draw, ranges)) for _ in range(2)]
        points += [tuple(f32(v) for v in s) for s in specials]
        rows += [_unc_row(name, fn, p, cycles) for p in points
                 if (name, p) not in fx and (name.replace("_response", ""), p) not in fx]
    return rows


def remaining_unc_rows() -> list[str]:
    """One independent point for each of the nine previously absent families.

    Keep the 391 existing rows and the D7.9 cap of 400. Half-sine and triangle
    use Duhamel quadrature, independently of the production closed forms.
    Every sigma uses mp.diff at 60 digits, as in the existing uncertainty rows.
    """
    families = [
        ("new", lambda w, z: [w, z], (3.25, 0.125)),
        ("from_period", lambda p, z: [2 * mp.pi / p, z], (1.25, 0.125)),
        ("from_mass_stiffness", lambda m, k, c:
         [mp.sqrt(k / m), c / (2 * mp.sqrt(k * m))], (1.75, 8.5, 0.375)),
        ("rayleigh_coefficients", F.rayleigh, (3.25, 9.5, 0.0625, 0.09375)),
        ("resonance_peak", F.peak, (0.1875,)),
        ("rectangular_pulse_response", F.rect_r, (3.25, 0.125, 1.25, 0.375)),
        ("ramp_step_response", F.ramp_r, (3.25, 0.125, 1.25, 0.375)),
        ("half_sine_pulse_response", lambda w, z, td, t:
         F.duhamel(w, z, lambda x: mp.sin(mp.pi * x / td), t, []),
         (3.25, 0.125, 1.25, 0.375)),
        ("triangular_pulse_response", lambda w, z, td, t:
         F.duhamel(w, z, lambda x: 2 * x / td, t, []),
         (3.25, 0.125, 1.25, 0.375)),
    ]
    fx = fixture_inputs()
    rows = []
    for name, fn, point in families:
        if (name, point) in fx:
            message = f"supplementary point repeats a fixture: {name}"
            raise ValueError(message)
        rows.append(_unc_row(name, fn, point, None))
    return rows


def extend_uncertainty(path: Path, *, check: bool) -> None:
    """Append only the missing families; preserve all historical oracle bytes.

    This route needs only mpmath and labels its actual version. The full
    --check-existing still independently regenerates core/scipy evidence.
    """
    with mp.workdps(60):
        rows = remaining_unc_rows()
    old = path.read_text()
    existing = [line for line in old.splitlines() if not line.startswith("#")]
    names = {row.split("\t")[0] for row in rows}
    found = [row for row in existing if row.split("\t")[0] in names]
    if found:
        if found != rows:
            message = "supplementary uncertainty rows differ from regeneration"
            raise ValueError(message)
    elif check:
        message = "supplementary uncertainty rows are missing"
        raise ValueError(message)
    else:
        if len(existing) + len(rows) > 400:
            message = "supplementary uncertainty rows exceed the D7.9 cap"
            raise ValueError(message)
        date = dt.datetime.now(dt.UTC).date().isoformat()
        header = (f"# supplementary uncertainty: tools/sverif/fresh_points.py; "
                  f"Python {sys.version.split()[0]}; mpmath {mp.__version__}; "
                  f"60 digits; {date}; Duhamel quadrature for shapes\n")
        path.write_text(old + header + "\n".join(rows) + "\n")
    print(f"supplementary uncertainty rows identical: {len(rows)}")


def spectrum_scales(fn: str, values: list, load: list, w: Num, step: Num) -> list:
    """Spectrum scale; total SV/SA use natural scales at exact sampled zeros."""
    growth = 1+w*len(load)*step
    if fn == "response_spectrum":
        return [abs(v)*growth for v in values]
    natural = [max(map(abs, load))/w, max(map(abs, load))]
    return [max(abs(v), n)*growth for v, n in zip(values, natural, strict=True)]


def core_line(fn: str, precision: str, args: list, values: list,
              evidence: tuple) -> str:
    """Serialize a numeric replay row and reject invalid independent route values."""
    external, scales = evidence
    np = importlib.import_module("numpy")
    dtype = np.float32 if precision == "f32" else np.float64
    mirror = importlib.import_module("mirror").Mirror(dtype)
    if fn == "piecewise_exact":
        w, z, step, u0, v0, *load = args
        measured = [v for r in mirror.piecewise(w, z, step, load, (u0, v0)) for v in r]
    else:
        step, z, period, *ground = args
        w = mirror.omega_from_period(period)
        if fn == "response_spectrum":
            measured = mirror.spectrum(ground, step, z, period)
        else:
            history = mirror.piecewise(w, z, step, [-p for p in ground], (0, 0))
            measured = [max(abs(r[1]) for r in history),
                        max(abs(dtype(2)*dtype(z)*w*r[1]+(w*w)*r[0]) for r in history)]
    factors = []
    for oracle, value, scale in zip(values, measured, scales, strict=True):
        units = abs(float(oracle)-float(value)) / (float(np.finfo(dtype).eps)*float(scale))
        factors.append(max(16, 2**math.ceil(math.log2(max(1, 4*units)))))
    for oracle, upstream, scale in zip(values, external, scales, strict=True):
        if not math.isfinite(upstream) or abs(float(oracle)-upstream) > 1e-6*float(scale):
            message = f"scipy route gap: {fn} {precision} {args[:3]} {oracle} {upstream} {scale}"
            raise ValueError(message)
    fields = [fn, ",".join(map(fmt, args)), ",".join(map(fmt, values)),
              ",".join(map(fmt, external)), ",".join(map(fmt, scales)),
              ",".join(map(fmt, factors)), precision]
    return "\t".join(fields)


def write(path: Path, rows: list, up: str) -> None:
    """Write the tsv file."""
    day = dt.datetime.now(tz=dt.UTC).date().isoformat()
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w") as fh:
        fh.write(f"# generator: tools/sverif/fresh_points.py {day} "
                 f"mpmath {mp.__version__} upstream {up}\n")
        fh.write("# function<TAB>inputs (f32 exact)<TAB>oracle values (17 digits)"
                 "<TAB>upstream values or -\n")
        fh.writelines(
            f"{fn}\t{','.join(fmt(a) for a in args)}\t{','.join(fmt(v) for v in vals)}\t{upv}\n"
            for fn, args, vals, upv in rows
        )


def check_existing(path: Path, rows: list) -> None:
    """Verify regenerated oracle digits and report the independent free-response gap."""
    old = [line.split("\t")[:3] for line in path.read_text().splitlines()
           if not line.startswith("#") and len(line.split("\t")) == 4]
    new = [[fn, ",".join(fmt(a) for a in args), ",".join(fmt(v) for v in values)]
           for fn, args, values, _ in rows]
    if old != new:
        message = "regenerated oracle inputs/values differ from the committed rows"
        raise ValueError(message)
    worst, checked = 0.0, 0
    for fn, args, values, upstream in rows:
        if upstream == "-":
            continue
        if fn != "free_response":
            message = "upstream scale is defined only for free_response"
            raise ValueError(message)
        w, z, u0, v0, t = args
        base = (abs(u0) + abs(v0) / w) * (1 + w * t)
        scales = (base, base * (w + 2 * z * w), base * (w*w + 2*z*w*w))
        for oracle, external, scale in zip(values, upstream.split(","), scales, strict=True):
            gap = abs(float(oracle) - float(external)) / scale
            if not gap <= 1e-6:
                message = "scipy free-response gap exceeds 1e-6 of scale"
                raise ValueError(message)
            worst = max(worst, gap)
        checked += 1
    print(f"oracle rows identical: {len(rows)}; scipy rows: {checked}; max gap/scale: {worst:.9g}")


def main() -> None:
    """Generate the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--check-existing", action="store_true")
    ap.add_argument("--extend-uncertainty", action="store_true")
    ap.add_argument("--out", default=str(ROOT / "tests" / "sverif" / "generated"
                                         / "fresh_points.tsv"))
    opt = ap.parse_args()
    if opt.extend_uncertainty:
        extend_uncertainty(Path(opt.out), check=opt.check_existing)
        return
    up, sl, np = load_upstream(opt.upstream_src)
    col = Collector(fixture_inputs(), 20261206, (sl, np))
    with mp.workdps(60):
        col.free()
        col.simple()
        col.identification()
        scans = col.scans()
        extra = core_rows() + unc_rows() + remaining_unc_rows()
    if opt.check_existing:
        committed = ROOT / "tests/sverif/generated/fresh_points.tsv"
        stored = [line for line in committed.read_text().splitlines()
                  if not line.startswith("#") and len(line.split("\t")) == 7]
        if stored != extra:
            message = "regenerated core oracle/X/scales/bounds differ from committed rows"
            raise ValueError(message)
        check_existing(ROOT / "tests/sverif/generated/fresh_points.tsv", col.rows)
    write(Path(opt.out), col.rows, up)
    with mp.workdps(60), Path(opt.out).open("a") as fh:
        fh.write("# core columns: function, inputs, expm oracle, scipy lsim, "
                 "scales, per-value k, type\n")
        fh.write("# core precision: mpmath 60 digits; numpy/scipy "
                 f"{importlib.import_module('numpy').__version__}/"
                 f"{importlib.import_module('scipy').__version__}; "
                 f"Python {sys.version.split()[0]}\n")
        fh.write("\n".join(extra) + "\n")
        fh.write("# scan columns: scan, inputs, scan values, -, scan; "
                 "scan_half_power values r1, r2, expected zeta at f64 and f32 r1, r2\n")
        fh.write("\n".join(scans) + "\n")
    print("rows:", len(col.rows))


main()
