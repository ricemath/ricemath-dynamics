"""Route O and route S of the fixtures: mpmath at DPS digits.

Route O evaluates the stated formula or method of each function in mpmath. Route S is a second,
independent calculation (a Duhamel integral, a 3 by 3 solve per step, the matrix exponential of
the augmented state matrix, a transfer function, a root search, a general eigen solver). The
generator stops when the two routes differ by more than the stated agreement. No route calls
the code of the crate.
"""

from __future__ import annotations

import mpmath as mp

DPS = 60
mp.mp.dps = DPS


def mpf(v: float) -> mp.mpf:
    """Return the exact value of a float as an mpmath number."""
    return mp.mpf(v)


# ---- system and free vibration -------------------------------------------------------------


def sdof(m: mp.mpf, k: mp.mpf, c: mp.mpf) -> list[mp.mpf]:
    """Return omega, zeta, period and the damped omega (0 when zeta >= 1) from m, k, c."""
    w = mp.sqrt(k / m)
    z = c / (2 * mp.sqrt(k * m))
    wd = w * mp.sqrt(1 - z * z) if z < 1 else mp.mpf(0)
    return [w, z, 2 * mp.pi / w, wd]


def transition(w: mp.mpf, z: mp.mpf, t: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return E*C and E*S of the free vibration at time t (route O: closed form)."""
    s = z * w
    e = mp.exp(-s * t)
    b2 = w * w * (1 - z * z)
    if b2 > 0:
        b = mp.sqrt(b2)
        return e * mp.cos(b * t), e * mp.sin(b * t) / b
    if b2 < 0:
        b = mp.sqrt(-b2)
        return e * mp.cosh(b * t), e * mp.sinh(b * t) / b
    return e, e * t


def free(w: mp.mpf, z: mp.mpf, u0: mp.mpf, v0: mp.mpf, t: mp.mpf) -> list[mp.mpf]:
    """Return u, v, a of the free vibration (route O)."""
    s = z * w
    ec, es = transition(w, z, t)
    u = u0 * ec + (v0 + s * u0) * es
    v = v0 * ec - (s * v0 + w * w * u0) * es
    return [u, v, -2 * s * v - w * w * u]


def free_s(w: mp.mpf, z: mp.mpf, u0: mp.mpf, v0: mp.mpf, t: mp.mpf) -> list[mp.mpf]:
    """Return u, v, a of the free vibration (route S: the 2 by 2 matrix exponential)."""
    a = mp.matrix([[0, 1], [-w * w, -2 * z * w]])
    x = mp.expm(a * t) * mp.matrix([u0, v0])
    return [x[0], x[1], -2 * z * w * x[1] - w * w * x[0]]


# ---- harmonic response ---------------------------------------------------------------------


def harmonic(z: mp.mpf, r: mp.mpf) -> list[mp.mpf]:
    """Return Rd, phase, Rv, Ra and the transmissibility (route O)."""
    d = 1 - r * r
    rd = 1 / mp.sqrt(d * d + (2 * z * r) ** 2)
    return [rd, mp.atan2(2 * z * r, d), r * rd, r * r * rd, rd * mp.sqrt(1 + (2 * z * r) ** 2)]


def harmonic_s(z: mp.mpf, r: mp.mpf) -> list[mp.mpf]:
    """Return the same values from the complex transfer function (route S)."""
    h = 1 / mp.mpc(1 - r * r, 2 * z * r)
    rd = abs(h)
    ph = mp.acos(mp.re(h) / rd)
    return [rd, ph, abs(1j * r * h), abs(r * r * h), abs(mp.mpc(1, 2 * z * r) * h)]


def peak(z: mp.mpf) -> list[mp.mpf]:
    """Return the frequency ratio and Rd of the resonance peak (route O)."""
    if 2 * z * z >= 1:
        return [mp.mpf(0), mp.mpf(1)]
    return [mp.sqrt(1 - 2 * z * z), 1 / (2 * z * mp.sqrt(1 - z * z))]


def peak_s(z: mp.mpf) -> list[mp.mpf]:
    """Return the peak by a root search of d|H|^2/dr (route S)."""
    if 2 * z * z >= 1:
        return [mp.mpf(0), mp.mpf(1)]

    def g(r: mp.mpf) -> mp.mpf:
        return -4 * r * (1 - r * r) + 8 * z * z * r

    r = mp.findroot(g, mp.sqrt(1 - 2 * z * z) * (1 + mp.mpf(10) ** -8))
    return [r, harmonic_s(z, r)[0]]


# ---- pulse responses -----------------------------------------------------------------------


def step_r(w: mp.mpf, z: mp.mpf, t: mp.mpf) -> list[mp.mpf]:
    """Return u and v of the unit step response (route O)."""
    f = free(w, z, mp.mpf(-1), mp.mpf(0), t)
    return [1 + f[0], f[1]]


def rect_r(w: mp.mpf, z: mp.mpf, td: mp.mpf, t: mp.mpf) -> list[mp.mpf]:
    """Return u and v of the rectangular pulse response (route O)."""
    if t <= td:
        return step_r(w, z, t)
    u, v = step_r(w, z, td)
    f = free(w, z, u, v, t - td)
    return [f[0], f[1]]


def ramp_r(w: mp.mpf, z: mp.mpf, tr: mp.mpf, t: mp.mpf) -> list[mp.mpf]:
    """Return u and v of the ramp-then-constant response (route O)."""
    if t <= tr:
        f = free(w, z, 2 * z / (w * tr), -1 / tr, t)
        return [(t - 2 * z / w) / tr + f[0], 1 / tr + f[1]]
    u, v = ramp_r(w, z, tr, tr)
    f = free(w, z, u - 1, v, t - tr)
    return [1 + f[0], f[1]]


def duhamel(w: mp.mpf, z: mp.mpf, load: object, t: mp.mpf, cuts: list) -> list[mp.mpf]:
    """Return u and v from the Duhamel integral of a load (per unit static deflection)."""
    s = z * w
    b2 = w * w * (1 - z * z)

    def h(x: mp.mpf) -> mp.mpf:
        if b2 > 0:
            b = mp.sqrt(b2)
            return mp.exp(-s * x) * mp.sin(b * x) / b
        if b2 < 0:
            b = mp.sqrt(-b2)
            return mp.exp(-s * x) * mp.sinh(b * x) / b
        return mp.exp(-s * x) * x

    def hd(x: mp.mpf) -> mp.mpf:
        if b2 > 0:
            b = mp.sqrt(b2)
            return mp.exp(-s * x) * (mp.cos(b * x) - s * mp.sin(b * x) / b)
        if b2 < 0:
            b = mp.sqrt(-b2)
            return mp.exp(-s * x) * (mp.cosh(b * x) - s * mp.sinh(b * x) / b)
        return mp.exp(-s * x) * (1 - s * x)

    pts = [mp.mpf(0), *sorted({c for c in cuts if 0 < c < t}), t]
    u = w * w * mp.quad(lambda x: load(x) * h(t - x), pts)
    v = w * w * mp.quad(lambda x: load(x) * hd(t - x), pts)
    return [u, v]


# ---- time stepping -------------------------------------------------------------------------


def newmark(sysp: tuple, dt: mp.mpf, p: list, init: tuple) -> list[list[mp.mpf]]:
    """Return [u, v, a] at every sample by the Newmark method (route O: the stub operations).

    sysp is (w, z, gamma, beta).
    """
    w, z, g, be = sysp
    s, w2 = z * w, w * w
    u, v = init
    a = p[0] - 2 * s * v - w2 * u
    out = [[u, v, a]]
    c1, c2, c3 = 1 / (be * dt * dt), 1 / (be * dt), 1 / (2 * be) - 1
    c4, c5, c6 = g / (be * dt), g / be - 1, dt * (g / (2 * be) - 1)
    kh = w2 + 2 * s * c4 + c1
    for pn in p[1:]:
        ph = pn + (c1 * u + c2 * v + c3 * a) + 2 * s * (c4 * u + c5 * v + c6 * a)
        un = ph / kh
        an = c1 * (un - u) - c2 * v - c3 * a
        vn = v + dt * ((1 - g) * a + g * an)
        u, v, a = un, vn, an
        out.append([u, v, a])
    return out


def newmark_s(sysp: tuple, dt: mp.mpf, p: list, init: tuple) -> list[list[mp.mpf]]:
    """Return the Newmark samples by a 3 by 3 solve of the defining equations (route S).

    sysp is (w, z, gamma, beta).
    """
    w, z, g, be = sysp
    s, w2 = z * w, w * w
    u, v = init
    a = p[0] - 2 * s * v - w2 * u
    out = [[u, v, a]]
    m = mp.matrix([[w2, 2 * s, 1], [1, 0, -be * dt * dt], [0, 1, -g * dt]])
    for pn in p[1:]:
        rhs = mp.matrix([pn, u + dt * v + dt * dt * (mp.mpf(1) / 2 - be) * a,
                         v + dt * (1 - g) * a])
        x = mp.lu_solve(m, rhs)
        u, v, a = x[0], x[1], x[2]
        out.append([u, v, a])
    return out


def central(w: mp.mpf, z: mp.mpf, dt: mp.mpf, p: list, init: tuple) -> list[list[mp.mpf]]:
    """Return the central difference samples (route O: the stub operations)."""
    s, w2 = z * w, w * w
    u, v = init
    a = p[0] - 2 * s * v - w2 * u
    um = u - dt * v + dt * dt / 2 * a
    kh, ca, cb = 1 / (dt * dt) + s / dt, 1 / (dt * dt) - s / dt, w2 - 2 / (dt * dt)
    out = [[u, v, a]]
    for i in range(len(p) - 1):
        un = (p[i] - ca * um - cb * u) / kh
        if i > 0:
            out.append([u, (un - um) / (2 * dt), (un - 2 * u + um) / (dt * dt)])
        um, u = u, un
    un = (p[-1] - ca * um - cb * u) / kh
    if len(p) > 1:
        out.append([u, (un - um) / (2 * dt), (un - 2 * u + um) / (dt * dt)])
    return out


def central_s(w: mp.mpf, z: mp.mpf, dt: mp.mpf, p: list, init: tuple) -> list[list[mp.mpf]]:
    """Return the central difference samples from the rearranged recurrence (route S)."""
    s, w2 = z * w, w * w
    u0, v0 = init
    a0 = p[0] - 2 * s * v0 - w2 * u0
    us = [u0 - dt * v0 + dt * dt * a0 / 2, u0]
    for pi in p:
        un = (pi * dt * dt - (1 - s * dt) * us[-2] - (w2 * dt * dt - 2) * us[-1]) / (1 + s * dt)
        us.append(un)
    out = [[u0, v0, a0]]
    for i in range(1, len(p)):
        um, u, un = us[i], us[i + 1], us[i + 2]
        out.append([u, (un - um) / (2 * dt), (un - 2 * u + um) / (dt * dt)])
    return out


def piecewise(w: mp.mpf, z: mp.mpf, dt: mp.mpf, p: list, init: tuple) -> list[list[mp.mpf]]:
    """Return the exact samples for a linearly interpolated load (route O: stub operations)."""
    s, w2 = z * w, w * w
    ec, es = transition(w, z, dt)
    u, v = init
    out = [[u, v, p[0] - 2 * s * v - w2 * u]]
    for i in range(len(p) - 1):
        dp = p[i + 1] - p[i]
        up0 = p[i] / w2 - 2 * s * dp / (dt * w2 * w2)
        vp = dp / (dt * w2)
        x0, y0 = u - up0, v - vp
        u = up0 + dp / w2 + ec * x0 + es * (y0 + s * x0)
        v = vp + ec * y0 - es * (s * y0 + w2 * x0)
        out.append([u, v, p[i + 1] - 2 * s * v - w2 * u])
    return out


def piecewise_s(w: mp.mpf, z: mp.mpf, dt: mp.mpf, p: list,
                init: tuple) -> list[list[mp.mpf]]:
    """Return the same samples from the exponential of the augmented matrix (route S)."""
    s, w2 = z * w, w * w
    m = mp.matrix([[0, 1, 0, 0], [-w2, -2 * s, 1, 0], [0, 0, 0, 1], [0, 0, 0, 0]])
    e = mp.expm(m * dt)
    u, v = init
    out = [[u, v, p[0] - 2 * s * v - w2 * u]]
    for i in range(len(p) - 1):
        sl = (p[i + 1] - p[i]) / dt
        un = e[0, 0] * u + e[0, 1] * v + e[0, 2] * p[i] + e[0, 3] * sl
        v = e[1, 0] * u + e[1, 1] * v + e[1, 2] * p[i] + e[1, 3] * sl
        u = un
        out.append([u, v, p[i + 1] - 2 * s * v - w2 * u])
    return out


def spectrum(ag: list, dt: mp.mpf, z: mp.mpf, period: mp.mpf, route: str) -> list[mp.mpf]:
    """Return SD, PSV and PSA of one period (route O or S of the piecewise exact method)."""
    w = 2 * mp.pi / period
    f = piecewise if route == "O" else piecewise_s
    sd = max(abs(r[0]) for r in f(w, z, dt, ag, (mp.mpf(0), mp.mpf(0))))
    return [sd, w * sd, w * w * sd]


# ---- damping -------------------------------------------------------------------------------


def rayleigh(wi: mp.mpf, wj: mp.mpf, zi: mp.mpf, zj: mp.mpf) -> list[mp.mpf]:
    """Return a0, a1 of Rayleigh damping (route O: closed form)."""
    d = wj * wj - wi * wi
    return [2 * wi * wj * (zi * wj - zj * wi) / d, 2 * (zj * wj - zi * wi) / d]


def rayleigh_s(wi: mp.mpf, wj: mp.mpf, zi: mp.mpf, zj: mp.mpf) -> list[mp.mpf]:
    """Return a0, a1 by a 2 by 2 solve of zeta(w) = a0 / (2 w) + a1 w / 2 (route S)."""
    x = mp.lu_solve(mp.matrix([[1 / (2 * wi), wi / 2], [1 / (2 * wj), wj / 2]]),
                    mp.matrix([zi, zj]))
    return [x[0], x[1]]


def decay(u1: mp.mpf, u2: mp.mpf, cycles: int) -> mp.mpf:
    """Return the damping ratio from the logarithmic decrement (route O)."""
    d = mp.log(u1 / u2) / cycles
    return d / mp.sqrt(4 * mp.pi**2 + d * d)


def decay_s(u1: mp.mpf, u2: mp.mpf, cycles: int) -> mp.mpf:
    """Return the ratio whose free decay over the cycles gives u2 / u1 (route S: a root)."""
    target = mp.log(u1 / u2) / cycles
    return mp.findroot(lambda z: 2 * mp.pi * z / mp.sqrt(1 - z * z) - target,
                       (mp.mpf(0), mp.mpf(1) - mp.mpf(10) ** -30), solver="anderson")


def half_power(f1: mp.mpf, f2: mp.mpf) -> mp.mpf:
    """Return the damping ratio from the half-power frequencies (route O)."""
    return mp.sin(mp.atan2(f2 * f2 - f1 * f1, f2 * f2 + f1 * f1) / 2)


def half_power_s(f1: mp.mpf, f2: mp.mpf) -> mp.mpf:
    """Return the ratio whose half-power points have the ratio f2 / f1 (route S: a root)."""
    q = f2 / f1

    def g(z: mp.mpf) -> mp.mpf:
        r1 = mp.sqrt(1 - 2 * z * z - 2 * z * mp.sqrt(1 - z * z))
        r2 = mp.sqrt(1 - 2 * z * z + 2 * z * mp.sqrt(1 - z * z))
        return r2 / r1 - q

    return mp.findroot(g, (mp.mpf(10) ** -12, mp.sin(mp.pi / 8) - mp.mpf(10) ** -20),
                       solver="anderson")


# ---- modes and modal combination -----------------------------------------------------------


def modes(k: list, m: list, n: int) -> tuple[list, list]:
    """Return omega^2 (rising) and the mass-normalized modes (route O: Cholesky and eigsy)."""
    km = mp.matrix([[k[i * n + j] for j in range(n)] for i in range(n)])
    mm = mp.matrix([[m[i * n + j] for j in range(n)] for i in range(n)])
    lo = mp.cholesky(mm)
    li = lo**-1
    a = li * km * li.T
    a = (a + a.T) / 2
    ev, q = mp.eigsy(a)
    phi = li.T * q
    return sort_modes([ev[i] for i in range(n)],
                      [[phi[i, j] for i in range(n)] for j in range(n)])


def modes_s(k: list, m: list, n: int) -> tuple[list, list]:
    """Return the same from the general eigen solver of M^-1 K, mass-normalized (route S)."""
    km = mp.matrix([[k[i * n + j] for j in range(n)] for i in range(n)])
    mm = mp.matrix([[m[i * n + j] for j in range(n)] for i in range(n)])
    ev, er = mp.eig(mm**-1 * km)
    vals, vecs = [], []
    for j in range(n):
        x = [mp.re(er[i, j]) for i in range(n)]
        xm = mp.matrix(x)
        nm = mp.sqrt((xm.T * mm * xm)[0])
        vals.append(mp.re(ev[j]))
        vecs.append([v / nm for v in x])
    return sort_modes(vals, vecs)


def sort_modes(vals: list, vecs: list) -> tuple[list, list]:
    """Sort by rising omega^2; the first component with |x| >= max |x| / 2 is made positive."""
    order = sorted(range(len(vals)), key=lambda j: vals[j])
    out = []
    for j in order:
        v = vecs[j]
        top = max(abs(x) for x in v)
        first = next(x for x in v if 2 * abs(x) >= top)
        out.append([-x for x in v] if first < 0 else list(v))
    return [vals[j] for j in order], out


def participation(m: list, n: int, phi: list, iota: list) -> list[mp.mpf]:
    """Return the participation factor and the effective modal mass (route O)."""
    mi = [mp.fsum(m[i * n + j] * iota[j] for j in range(n)) for i in range(n)]
    mp_ = [mp.fsum(m[i * n + j] * phi[j] for j in range(n)) for i in range(n)]
    ln = mp.fsum(phi[i] * mi[i] for i in range(n))
    mn = mp.fsum(phi[i] * mp_[i] for i in range(n))
    return [ln / mn, ln * ln / mn]


def participation_s(m: list, n: int, phi: list, iota: list) -> list[mp.mpf]:
    """Return the same with mpmath matrix products (route S)."""
    mm = mp.matrix([[m[i * n + j] for j in range(n)] for i in range(n)])
    f, io = mp.matrix(phi), mp.matrix(iota)
    ln = (f.T * mm * io)[0]
    mn = (f.T * mm * f)[0]
    return [ln / mn, ln * ln / mn]


def cqc_rho(b: mp.mpf, z: mp.mpf) -> mp.mpf:
    """Return the CQC correlation coefficient for the frequency ratio b (route O)."""
    return 8 * z * z * (1 + b) * b * mp.sqrt(b) / ((1 - b * b) ** 2 + 4 * z * z * b * (1 + b) ** 2)


def cqc_rho_s(b: mp.mpf, z: mp.mpf) -> mp.mpf:
    """Return the correlation of two white-noise displacement responses (route S: quad)."""
    with mp.workdps(30):

        def h(x: mp.mpf, wn: mp.mpf) -> mp.mpc:
            return 1 / mp.mpc(wn * wn - x * x, 2 * z * wn * x)

        one = mp.mpf(1)
        pts = [0, *sorted({one, b}), mp.inf]
        num = mp.quad(lambda x: mp.re(h(x, one) * mp.conj(h(x, b))), pts)
        a = mp.quad(lambda x: abs(h(x, one)) ** 2, [0, one, mp.inf])
        c = mp.quad(lambda x: abs(h(x, b)) ** 2, [0, b, mp.inf])
        return num / mp.sqrt(a * c)


def cqc(r: list, w: list, z: mp.mpf) -> mp.mpf:
    """Return the CQC combination (route O)."""
    n = len(r)
    s = mp.fsum(cqc_rho(w[j] / w[i], z) * r[i] * r[j] for i in range(n) for j in range(n))
    return mp.sqrt(max(s, 0))
