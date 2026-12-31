"""Writes docs/uncertainty-scope.md: the scope table and the seam numbers (mpmath, 50 digits).

Run from the repository root:  python3 -I tools/oracle/gen_uncertainty_scope.py
The public functions are read from src/ by a plain text scan. The step and the slopes at each
seam are calculated with the stated formula of each side of the seam, in mpmath at 50 digits.
"""

import re
from collections.abc import Callable
from functools import partial
from pathlib import Path
from typing import Any

import mpmath
from mpmath import mp, mpf

Num = Any  # an mpmath number

mp.dps = 50
ROOT = Path(__file__).resolve().parents[2]
SIGMA = mpf("1e-3")  # typical std_dev of an input and of a response value (dimensionless)
LIMIT = mpf("0.01") * SIGMA  # a step at most 1 % of the expected std_dev is a corner

# (module, name) -> ("in", limits) or ("out", reason). Every public function of src/ is here.
EXACT = "exact or integer function"
ARR = "takes arrays or a callback; the result is an array or a time history"
BATCH = "batch function (arrays in and out)"
HELPER = "helper that reports a count, a size or a name, not a measured value"
TABLE = {
    "Sdof::new": ("in", "omega finite, normal, > 0; zeta finite, >= 0"),
    "Sdof::from_period": ("in", "period finite, > 0 (omega = 2 pi / period); zeta finite, >= 0"),
    "Sdof::from_mass_stiffness": (
        "in",
        "m, k finite, > 0; c finite, >= 0; zeta = c / (2 sqrt(k m))",
    ),
    "Sdof::period": ("in", "any Sdof; result 2 pi / omega"),
    "Sdof::damped_omega": ("in", "any Sdof; result in [0, omega]"),
    "rayleigh_coefficients": (
        "in",
        "omega_i, omega_j finite, > 0 and different; zeta_i, zeta_j finite, >= 0",
    ),
    "rayleigh_ratio": ("in", "a0, a1 finite; omega finite, > 0"),
    "zeta_from_decay": (
        "in",
        "u_first, u_last finite, > 0, u_last <= u_first; cycles >= 1 (integer, exact input)",
    ),
    "zeta_from_half_power": ("in", "f1, f2 finite, > 0, f1 < f2"),
    "cqc_correlation": ("in", "beta, zeta finite, > 0"),
    "harmonic_response": ("in", "zeta, r finite, >= 0; not (zeta = 0 and r = 1)"),
    "resonance_peak": ("in", "zeta finite, > 0"),
    "free_response": ("in", "sys; u0, v0 finite; t finite, >= 0"),
    "step_response": ("in", "sys; t finite, >= 0"),
    "rectangular_pulse_response": ("in", "sys; td finite, > 0; t finite, >= 0"),
    "ramp_step_response": ("in", "sys; tr finite, > 0; t finite, >= 0"),
    "half_sine_pulse_response": ("in", "sys; td finite, > 0; t finite, >= 0"),
    "triangular_pulse_response": ("in", "sys; td finite, > 0; t finite, >= 0"),
    "modes_work_len": ("out", EXACT),
    "newmark_mdof_work_len": ("out", EXACT),
    "batch_kernel": ("out", HELPER),
    "rayleigh_ratio_batch": ("out", BATCH),
    "cqc_correlation_batch": ("out", BATCH),
}
for n in (
    "central_difference",
    "newmark",
    "newmark_bilinear",
    "newmark_mdof",
    "piecewise_exact",
    "piecewise_peak",
    "energy_history",
    "input_energy_spectrum",
    "response_spectrum",
    "response_spectrum_total",
    "ductility_demand",
    "yield_strength_for_ductility",
    "constant_ductility_spectrum",
    "rayleigh_damping_matrix",
    "modal_damping_matrix",
    "modal_damping_ratios",
    "participation",
    "srss",
    "cqc",
    "modal_time_history",
    "modal_force_frf",
    "modal_ground_frf",
    "modes",
):
    TABLE[n] = ("out", ARR)


def public_functions() -> list[tuple[str, str]]:
    """Return (path, name) of each public function found in src/."""
    names = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit the documentation and validation of their plain function.
        if "generated" in path.relative_to(ROOT / "src").parts[:-1]:
            continue
        for line in path.read_text(encoding="utf-8").splitlines():
            m = re.match(r"\s*pub (?:const )?fn (\w+)", line)
            if m and not line.lstrip().startswith("//"):
                owner = "Sdof::" if path.name == "system.rs" else ""
                names.append((path.relative_to(ROOT).as_posix(), owner + m.group(1)))
    return names


# ---- the formulas of each side of each seam (mpmath) -------------------------------------


def harm(z: Num, r: Num) -> tuple[Num, Num]:
    """Dynamic amplification and phase of a harmonic response."""
    d = 1 - r * r
    q = 2 * z * r
    return 1 / mpmath.hypot(d, q), mpmath.atan2(q, d)


def free(w: Num, z: Num, u0: Num, v0: Num, t: Num) -> tuple[Num, Num]:
    """Free-vibration displacement and velocity at time t."""
    s = z * w
    b = w * mpmath.sqrt(1 - z * z)
    e = mpmath.exp(-s * t)
    c, sn = mpmath.cos(b * t), mpmath.sin(b * t)
    u = e * (u0 * c + (v0 + s * u0) / b * sn)
    v = e * (v0 * c - (s * v0 + b * b * u0 + s * s * u0) / b * sn)
    return u, v


def step(w: Num, z: Num, t: Num) -> tuple[Num, Num]:
    """Return the unit step response."""
    u, v = free(w, z, -1, 0, t)
    return 1 + u, v


def ramp_left(w: Num, z: Num, tr: Num, t: Num) -> tuple[Num, Num]:
    """Ramp-step response for t <= tr."""
    u, v = free(w, z, 2 * z / (w * tr), -1 / tr, t)
    return (t - 2 * z / w) / tr + u, 1 / tr + v


def ramp_right(w: Num, z: Num, tr: Num, t: Num) -> tuple[Num, Num]:
    """Ramp-step response for t > tr."""
    u1, v1 = ramp_left(w, z, tr, tr)
    u, v = free(w, z, u1 - 1, v1, t - tr)
    return 1 + u, v


def hs_left(w: Num, z: Num, td: Num, t: Num) -> tuple[Num, Num]:
    """Half-sine pulse response for t <= td."""
    om, wl = w, mpmath.pi / td
    rd, ph = harm(z, wl / om)
    uf, vf = free(w, z, rd * mpmath.sin(ph), -rd * wl * mpmath.cos(ph), t)
    arg = wl * t - ph
    return rd * mpmath.sin(arg) + uf, rd * wl * mpmath.cos(arg) + vf


def tri_mid(w: Num, z: Num, td: Num, t: Num) -> tuple[Num, Num]:
    """Triangular pulse response between td / 2 and td."""
    h = td / 2
    b = -1 / h
    k = 2 * z * b / w
    u1, v1 = ramp_left(w, z, h, h)
    uf, vf = free(w, z, u1 - (1 - k), v1 - b, t - h)
    return 1 + b * (t - h) - k + uf, b + vf


def after_pulse(inside: Callable[..., tuple[Num, Num]]) -> Callable[..., tuple[Num, Num]]:
    """Return the response for t > td: free vibration from the state at t = td."""

    def outside(w: Num, z: Num, td: Num, t: Num) -> tuple[Num, Num]:
        u1, v1 = inside(w, z, td, td)
        return free(w, z, u1, v1, t - td)

    return outside


hs_right = after_pulse(hs_left)
tri_right = after_pulse(tri_mid)

Fn = Callable[[Num], tuple[Num, Num]]
Pulse = Callable[[Num, Num, Num, Num], tuple[Num, Num]]
W = mpf(6)
Z = mpf("0.05")
EPS = mpf("1e-20")
Row = tuple[str, str, str, str, Num, Num, Num]


def slope(f: Fn, x0: Num, idx: int, side: int) -> Num:
    """One-sided finite-difference slope of component idx of f at x0."""
    h = EPS * side
    return (f(x0 + h)[idx] - f(x0)[idx]) / h


def time_seam(
    name: str, label: str, pair: tuple[Pulse, Pulse], seam_of: Callable[[Num], Num]
) -> list[Row]:
    """Rows for a seam in t at t = seam (shape parameter 1)."""
    left, right = pair
    p = mpf(1)
    rows = []
    t0 = seam_of(p)
    for idx, out in ((0, "u"), (1, "v")):
        step_t = abs(left(W, Z, p, t0)[idx] - right(W, Z, p, t0)[idx])
        sl = slope(partial(left, W, Z, p), t0, idx, -1)
        sr = slope(partial(right, W, Z, p), t0, idx, 1)
        rows.append((name, label, out, "t", step_t, sl, sr))
    return rows


def shape_seam(name: str, label: str, pair: tuple[Pulse, Pulse]) -> list[Row]:
    """Seam in td (or tr) at td = t: the first of the pair is the branch for t <= td."""
    left, right = pair
    t0 = mpf(1)
    rows = []
    for idx, out in ((0, "u"), (1, "v")):
        step_p = abs(left(W, Z, t0, t0)[idx] - right(W, Z, t0, t0)[idx])
        sl = slope(lambda p, a=left: a(W, Z, p, t0), t0, idx, 1)  # td above t
        sr = slope(lambda p, a=right: a(W, Z, p, t0), t0, idx, -1)  # td below t
        rows.append((name, label, out, "td" if "ramp" not in name else "tr", step_p, sr, sl))
    return rows


def rect_left(w: Num, z: Num, td: Num, t: Num) -> tuple[Num, Num]:
    """Rectangular pulse response for t <= td."""
    return step(w, z, t + 0 * td)


def rect_right(w: Num, z: Num, td: Num, t: Num) -> tuple[Num, Num]:
    """Rectangular pulse response for t > td."""
    u1, v1 = step(w, z, td)
    return free(w, z, u1, v1, t - td)


def tri_left(w: Num, z: Num, td: Num, t: Num) -> tuple[Num, Num]:
    """Triangular pulse response for t <= td / 2."""
    return ramp_left(w, z, td / 2, t)


def damped_omega(zz: Num) -> Num:
    """Damped frequency for zeta below 1."""
    return W * mpmath.sqrt(1 - zz * zz)


def peak_ratio(zz: Num) -> Num:
    """Frequency ratio of the resonance peak."""
    return mpmath.sqrt(1 - 2 * zz * zz)


def peak_amp(zz: Num) -> Num:
    """Amplification at the resonance peak."""
    return 1 / (2 * zz * mpmath.sqrt(1 - zz * zz))


def left_slope(g: Callable[[Num], Num], x: Num) -> Num:
    """Slope of g from the side below x."""
    return (g(x - EPS) - g(x - 2 * EPS)) / EPS


def series_c_s(b2: Num, zz: Num, t: Num) -> tuple[Num, Num]:
    """Return the 7-term series form of the free-vibration C and S factors."""
    c_div = [2, 12, 30, 56, 90, 132, 182]
    s_div = [6, 20, 42, 72, 110, 156, 210]
    yy = -b2 * t * t
    c_, s_ = mpf(1), mpf(1)
    for dc, ds in zip(reversed(c_div), reversed(s_div), strict=True):
        c_ = 1 + yy / dc * c_
        s_ = 1 + yy / ds * s_
    ee = mpmath.exp(-zz * W * t)
    return ee * c_, ee * t * s_


def closed_c_s(b2: Num, zz: Num, t: Num) -> tuple[Num, Num]:
    """Return the closed form of the free-vibration C and S factors."""
    b = mpmath.sqrt(b2)
    ee = mpmath.exp(-zz * W * t)
    return ee * mpmath.cos(b * t), ee * mpmath.sin(b * t) / b


def free_response_rows() -> list[Row]:
    """Series against closed form at b2 t^2 = 1/16 (same function, series truncation)."""
    rows = []
    b2 = W * W * (1 - Z * Z)
    t0 = mpmath.sqrt(mpf(1) / 16 / b2)
    for idx, out in ((0, "C factor"), (1, "S factor")):
        st = abs(series_c_s(b2, Z, t0)[idx] - closed_c_s(b2, Z, t0)[idx])
        sl = slope(partial(series_c_s, b2, Z), t0, idx, -1)
        sr = slope(partial(closed_c_s, b2, Z), t0, idx, 1)
        rows.append(("free_response", "b2 t^2 = 1/16 (zeta < 1)", out, "t", st, sl, sr))
    return rows


def same_p(p: Num) -> Num:
    """Return the shape parameter."""
    return p


def half_p(p: Num) -> Num:
    """Return half the shape parameter."""
    return p / 2


def seams() -> list[Row]:
    """All seam rows."""
    rows: list[Row] = []
    rows += time_seam("rectangular_pulse_response", "t = td", (rect_left, rect_right), same_p)
    rows += shape_seam("rectangular_pulse_response", "td = t", (rect_right, rect_left))
    rows += time_seam("ramp_step_response", "t = tr", (ramp_left, ramp_right), same_p)
    rows += shape_seam("ramp_step_response", "tr = t", (ramp_right, ramp_left))
    rows += time_seam("half_sine_pulse_response", "t = td", (hs_left, hs_right), same_p)
    rows += time_seam("triangular_pulse_response", "t = td / 2", (tri_left, tri_mid), half_p)
    rows += time_seam("triangular_pulse_response", "t = td", (tri_mid, tri_right), same_p)
    # damped_omega at zeta = 1: omega sqrt(1 - zeta^2) below, 0 at and above (wrt zeta).
    one = mpf(1)
    rows.append(
        (
            "Sdof::damped_omega",
            "zeta = 1",
            "omega_d",
            "zeta",
            abs(damped_omega(one)),
            left_slope(damped_omega, one),
            mpf(0),
        )
    )
    # resonance_peak at zeta = 1 / sqrt(2).
    zc = 1 / mpmath.sqrt(2)
    for name, g, right_v in (("ratio", peak_ratio, mpf(0)), ("amplification", peak_amp, mpf(1))):
        sl = left_slope(g, zc)
        rows.append(
            ("resonance_peak", "zeta = 1/sqrt(2)", name, "zeta", abs(g(zc) - right_v), sl, mpf(0))
        )
    return rows + free_response_rows()


def fmt(x: Num) -> str:
    """Six significant digits."""
    return str(mpmath.nstr(x, 6))


def verdict(step_value: Num) -> str:
    """Corner or jump by the 1 % rule."""
    return "corner" if step_value <= LIMIT else "jump"


def render() -> str:
    """Build the page text."""
    pub = public_functions()
    seen = set()
    lines = [
        "# Uncertainty scope of the public functions",
        "",
        "This page is written by `tools/oracle/gen_uncertainty_scope.py`. Do not edit it by hand.",
        (
            "It says which functions of the library can take numbers with an uncertainty, which "
            "cannot,"
        ),
        "and where the result of an in-scope function changes its formula (a seam).",
        "",
        "In scope: a function that takes real numbers (f64 or f32) and returns a number or a small",
        (
            "record of numbers. Not in scope: exact and integer functions, functions that take "
            "arrays or"
        ),
        "callbacks, batch and SIMD functions, and helpers.",
        "",
        "## Every public function",
        "",
        "| Function | Source | Scope | Input limits, or the reason it is not in scope |",
        "|---|---|---|---|",
    ]
    for path, name in pub:
        kind, text = TABLE.get(name, ("missing", "no entry"))
        seen.add(name)
        scope = {"in": "in scope", "out": "not in scope", "missing": "MISSING"}[kind]
        lines.append(f"| `{name}` | `{path}` | {scope} | {text} |")
    missing = [n for n in TABLE if n not in seen]
    if missing:
        msg = f"table names that are not public functions of src/: {missing}"
        raise SystemExit(msg)
    lines += [
        "",
        "## Seams of the in-scope functions",
        "",
        (
            "A seam is a place where the formula, a table row, a clamp or a regime changes. The "
            "functions"
        ),
        "not listed here have only input limits (an error outside them) and no seam: `Sdof::new`,",
        (
            "`Sdof::from_period`, `Sdof::from_mass_stiffness`, `Sdof::period`, "
            "`rayleigh_coefficients`,"
        ),
        "`rayleigh_ratio`, `zeta_from_decay`, `zeta_from_half_power`, `harmonic_response` and",
        (
            "`step_response`. `cqc_correlation` switches to a rescaled "
            "form of the same formula when "
            "an"
        ),
        "intermediate value overflows; that is far outside any physical input and the step is a",
        "rounding error.",
        "",
        (
            "Step and slopes are calculated with mpmath at 50 digits, "
            "with the formula of each side "
            "of the"
        ),
        (
            "seam, for omega = 6, zeta = 0.05 and a shape parameter of "
            "1. Rule: corner when the step "
            "is at"
        ),
        (
            f"most 1 % of the std_dev that the caller can expect. Here the typical std_dev is "
            f"{fmt(SIGMA)}"
        ),
        "for an input and for a response value (dimensionless, per unit static deflection), so a",
        (
            f"step of at most {fmt(LIMIT)} is a corner. Slopes are per "
            f"unit of the named variable, on "
            f"the"
        ),
        "side below the seam and the side above it. A slope marked as large grows without bound at",
        "the seam (square-root singularity).",
        "",
        "| Function | Seam | Value | Variable | Step | Slope below | Slope above | Result |",
        "|---|---|---|---|---:|---:|---:|---|",
    ]
    for name, seam, out, var, st, sl, sr in seams():
        lines.append(
            f"| `{name}` | {seam} | {out} | {var} | {fmt(st)} | {fmt(sl)} "
            f"| {fmt(sr)} | {verdict(st)} |"
        )
    lines += [
        "",
        (
            "Reading the table: the step is the gap of the value at the seam, so a corner is a "
            "continuous"
        ),
        (
            "value with a change of slope. The free-vibration rows are a change of formula for the "
            "same"
        ),
        "function; the step is the truncation of the 7-term series (`C_SERIES`, `S_SERIES` of",
        "`src/free.rs`) and is far below the limit. `harmonic_response` has a pole at zeta = 0 and",
        "r = 1; it is an input error, not a seam.",
        "",
    ]
    return "\n".join(lines)


if __name__ == "__main__":
    (ROOT / "docs" / "uncertainty-scope.md").write_text(render(), encoding="utf-8")
