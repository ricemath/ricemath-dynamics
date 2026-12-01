"""Float mirror of the stated methods in numpy float64 or float32.

The generator runs each method of the stub docs (and of the seed code) in the float type and
measures its error against route O. The tolerance factor k of a fixture row is the smallest
power of two at least 4 times that error (in units of eps * scale), and at least 16. The mirror
uses the C library of the host for exp, sin, cos and sqrt; the crate uses libm; the factor 4
covers the difference. The mirror is not route X and not route O.
"""

from __future__ import annotations

import numpy as np

C_SERIES = [2, 12, 30, 56, 90, 132, 182]
S_SERIES = [6, 20, 42, 72, 110, 156, 210]


class Mirror:
    """The methods in one float type."""

    def __init__(self, dtype: type) -> None:
        """Bind the float type (np.float64 or np.float32)."""
        self.f = dtype

    def c(self, v: float) -> np.floating:
        """Return v rounded to the type."""
        return self.f(v)

    # ---- system and free vibration ---------------------------------------------------------

    def sdof(self, m: float, k: float, c: float) -> list:
        """Return omega, zeta, period, damped omega."""
        f = self.f
        m, k, c = f(m), f(k), f(c)
        w = np.sqrt(k / m)
        z = c / (f(2) * (np.sqrt(k) * np.sqrt(m)))
        tau = f(2 * np.pi)
        wd = w * np.sqrt((f(1) - z) * (f(1) + z)) if z < 1 else f(0)
        return [w, z, tau / w, wd]

    def omega_from_period(self, period: float) -> np.floating:
        """Return the omega of Sdof::from_period."""
        return self.f(2 * np.pi) / self.f(period)

    def transition(self, w: np.floating, z: np.floating, t: np.floating) -> tuple:
        """Return E*C and E*S by the method of src/free.rs."""
        f = self.f
        s = z * w
        b2 = w * w * ((f(1) - z) * (f(1) + z))
        x2 = abs(b2) * t * t
        if x2 < f(0.0625):
            e = np.exp(-(s * t))
            y = -(b2 * t * t)
            cs = f(1)
            for d in reversed(C_SERIES):
                cs = f(1) + y / f(d) * cs
            ss = f(1)
            for d in reversed(S_SERIES):
                ss = f(1) + y / f(d) * ss
            return e * cs, e * (t * ss)
        if b2 > 0:
            b = np.sqrt(b2)
            e = np.exp(-(s * t))
            return e * np.cos(b * t), e * (np.sin(b * t) / b)
        b = w * np.sqrt((z - f(1)) * (z + f(1)))
        slow = w * w / (s + b)
        es = np.exp(-(slow * t))
        ef = np.exp(-((s + b) * t))
        return (es + ef) / f(2), (es - ef) / (f(2) * b)

    def free(self, w: float, z: float, u0: float, v0: float, t: float) -> list:
        """Return u, v, a of free_response."""
        f = self.f
        w, z, u0, v0, t = f(w), f(z), f(u0), f(v0), f(t)
        s = z * w
        ec, es = self.transition(w, z, t)
        u = ec * u0 + es * (v0 + s * u0)
        v = ec * v0 - es * (s * v0 + w * w * u0)
        return [u, v, -(f(2) * s * v) - w * w * u]

    # ---- harmonic and pulses ---------------------------------------------------------------

    def harmonic(self, z: float, r: float) -> list:
        """Return Rd, phase, Rv, Ra, TR by the method of the stub."""
        f = self.f
        z, r = f(z), f(r)
        d = (f(1) - r) * (f(1) + r)
        q = f(2) * z * r
        rd = f(1) / np.hypot(d, q)
        return [rd, np.arctan2(q, d), r * rd, r * (r * rd), rd * np.hypot(f(1), q)]

    def peak(self, z: float) -> list:
        """Return the peak ratio and Rd by the method of the stub."""
        f = self.f
        z = f(z)
        x = f(1) - f(2) * (z * z)
        if not x > 0:
            return [f(0), f(1)]
        r = np.sqrt(x)
        return [r, f(1) / (f(2) * z * np.sqrt((f(1) - z) * (f(1) + z)))]

    def step_r(self, w: float, z: float, t: float) -> list:
        """Return u, v of step_response."""
        fr = self.free(w, z, -1.0, 0.0, t)
        return [self.f(1) + fr[0], fr[1]]

    def rect_r(self, w: float, z: float, td: float, t: float) -> list:
        """Return u, v of rectangular_pulse_response."""
        f = self.f
        if f(t) <= f(td):
            return self.step_r(w, z, t)
        u, v = self.step_r(w, z, td)
        fr = self.free(w, z, u, v, f(t) - f(td))
        return fr[:2]

    def ramp_r(self, w: float, z: float, tr: float, t: float) -> list:
        """Return u, v of ramp_step_response."""
        f = self.f
        w, z, tr, t = f(w), f(z), f(tr), f(t)
        if t <= tr:
            fr = self.free(w, z, f(2) * z / (w * tr), -(f(1) / tr), t)
            return [(t - f(2) * z / w) / tr + fr[0], f(1) / tr + fr[1]]
        u, v = self.ramp_r(w, z, tr, tr)
        fr = self.free(w, z, u - f(1), v, t - tr)
        return [f(1) + fr[0], fr[1]]

    # ---- time stepping ---------------------------------------------------------------------

    def newmark(self, w: float, z: float, g: float, be: float, dt: float, p: list,
                init: tuple) -> list:
        """Return the samples of newmark."""
        f = self.f
        w, z, g, be, dt = f(w), f(z), f(g), f(be), f(dt)
        p = [f(x) for x in p]
        s, w2 = z * w, w * w
        u, v = f(init[0]), f(init[1])
        a = p[0] - f(2) * s * v - w2 * u
        out = [[u, v, a]]
        c1, c2, c3 = f(1) / (be * dt * dt), f(1) / (be * dt), f(1) / (f(2) * be) - f(1)
        c4, c5, c6 = g / (be * dt), g / be - f(1), dt * (g / (f(2) * be) - f(1))
        kh = w2 + f(2) * s * c4 + c1
        for pn in p[1:]:
            ph = pn + (c1 * u + c2 * v + c3 * a) + f(2) * s * (c4 * u + c5 * v + c6 * a)
            un = ph / kh
            an = c1 * (un - u) - c2 * v - c3 * a
            vn = v + dt * ((f(1) - g) * a + g * an)
            u, v, a = un, vn, an
            out.append([u, v, a])
        return out

    def central(self, w: float, z: float, dt: float, p: list, init: tuple) -> list:
        """Return the samples of central_difference."""
        f = self.f
        w, z, dt = f(w), f(z), f(dt)
        p = [f(x) for x in p]
        s, w2 = z * w, w * w
        u, v = f(init[0]), f(init[1])
        a = p[0] - f(2) * s * v - w2 * u
        um = u - dt * v + dt * dt / f(2) * a
        kh = f(1) / (dt * dt) + s / dt
        ca = f(1) / (dt * dt) - s / dt
        cb = w2 - f(2) / (dt * dt)
        out = [[u, v, a]]
        for i, pi in enumerate(p):
            un = (pi - ca * um - cb * u) / kh
            if i > 0:
                out.append([u, (un - um) / (f(2) * dt), (un - f(2) * u + um) / (dt * dt)])
            um, u = u, un
        return out

    def piecewise(self, w: float, z: float, dt: float, p: list, init: tuple) -> list:
        """Return the samples of piecewise_exact."""
        f = self.f
        w, z, dt = f(w), f(z), f(dt)
        p = [f(x) for x in p]
        s, w2 = z * w, w * w
        ec, es = self.transition(w, z, dt)
        u, v = f(init[0]), f(init[1])
        out = [[u, v, p[0] - f(2) * s * v - w2 * u]]
        for i in range(len(p) - 1):
            dp = p[i + 1] - p[i]
            up0 = p[i] / w2 - f(2) * s * dp / (dt * w2 * w2)
            vp = dp / (dt * w2)
            x0, y0 = u - up0, v - vp
            u = up0 + dp / w2 + (ec * x0 + es * (y0 + s * x0))
            v = vp + (ec * y0 - es * (s * y0 + w2 * x0))
            out.append([u, v, p[i + 1] - f(2) * s * v - w2 * u])
        return out

    def spectrum(self, ag: list, dt: float, z: float, period: float) -> list:
        """Return SD, PSV, PSA of response_spectrum for one period."""
        w = self.omega_from_period(period)
        sd = max(abs(r[0]) for r in self.piecewise(w, z, dt, ag, (0.0, 0.0)))
        return [sd, w * sd, w * (w * sd)]

    # ---- damping ---------------------------------------------------------------------------

    def rayleigh(self, wi: float, wj: float, zi: float, zj: float) -> list:
        """Return a0, a1 of rayleigh_coefficients."""
        f = self.f
        wi, wj, zi, zj = f(wi), f(wj), f(zi), f(zj)
        d = (wj - wi) * (wj + wi)
        return [f(2) * wi * wj * (zi * wj - zj * wi) / d, f(2) * (zj * wj - zi * wi) / d]

    def rayleigh_ratio(self, a0: float, a1: float, w: float) -> np.floating:
        """Return zeta of rayleigh_ratio."""
        f = self.f
        return f(a0) / (f(2) * f(w)) + f(a1) * f(w) / f(2)

    def decay(self, u1: float, u2: float, cycles: int) -> np.floating:
        """Return zeta of zeta_from_decay."""
        f = self.f
        d = np.log(f(u1) / f(u2)) / f(cycles)
        return d / np.hypot(f(2 * np.pi), d)

    def half_power(self, f1: float, f2: float) -> np.floating:
        """Return zeta of zeta_from_half_power."""
        f = self.f
        a, b = f(f1), f(f2)
        return np.sin(np.arctan2((b - a) * (b + a), a * a + b * b) / f(2))

    # ---- modes and modal combination -------------------------------------------------------

    def modes(self, k: list, m: list, n: int) -> tuple[list, list]:
        """Return omega^2 and the modes by Cholesky and cyclic Jacobi (the stub method)."""
        f = self.f
        km = [[f(k[i * n + j]) for j in range(n)] for i in range(n)]
        mm = [[f(m[i * n + j]) for j in range(n)] for i in range(n)]
        lo = cholesky(mm, f)
        a = similar(lo, km, n, f)
        vals, vecs = jacobi(a, n, f)
        phi = []
        for j in range(n):
            y = [vecs[i][j] for i in range(n)]
            x = [f(0)] * n
            for i in reversed(range(n)):
                acc = y[i]
                for r in range(i + 1, n):
                    acc = acc - lo[r][i] * x[r]
                x[i] = acc / lo[i][i]
            phi.append(x)
        order = sorted(range(n), key=lambda j: (vals[j], j))
        out = []
        for j in order:
            v = phi[j]
            top = max(abs(x) for x in v)
            first = next(x for x in v if f(2) * abs(x) >= top)
            out.append([-x for x in v] if first < 0 else v)
        return [vals[j] for j in order], out

    def participation(self, m: list, n: int, phi: list, iota: list) -> list:
        """Return gamma and the effective mass of participation."""
        f = self.f
        ln, mn = f(0), f(0)
        for i in range(n):
            mi, mf = f(0), f(0)
            for j in range(n):
                mi = mi + f(m[i * n + j]) * f(iota[j])
                mf = mf + f(m[i * n + j]) * f(phi[j])
            ln = ln + f(phi[i]) * mi
            mn = mn + f(phi[i]) * mf
        g = ln / mn
        return [g, g * ln]

    def srss(self, r: list) -> np.floating:
        """Return the scaled SRSS."""
        f = self.f
        r = [f(x) for x in r]
        big = max(abs(x) for x in r)
        if big == 0:
            return f(0)
        acc = f(0)
        for x in r:
            q = x / big
            acc = acc + q * q
        return np.sqrt(acc) * big

    def rho(self, b: float, z: float) -> np.floating:
        """Return cqc_correlation."""
        f = self.f
        b, z = f(b), f(z)
        d = (f(1) - b) * (f(1) + b)
        num = f(8) * z * z * (f(1) + b) * (b * np.sqrt(b))
        return num / (d * d + f(4) * z * z * b * ((f(1) + b) * (f(1) + b)))

    def cqc(self, r: list, w: list, z: float) -> np.floating:
        """Return the scaled CQC combination."""
        f = self.f
        r, w = [f(x) for x in r], [f(x) for x in w]
        big = max(abs(x) for x in r)
        if big == 0:
            return f(0)
        q = [x / big for x in r]
        acc = f(0)
        for i in range(len(r)):
            for j in range(len(r)):
                acc = acc + self.rho(w[j] / w[i], z) * q[i] * q[j]
        return np.sqrt(max(acc, f(0))) * big


def cholesky(mm: list, f: type) -> list:
    """Return the lower Cholesky factor (column by column, the stub order)."""
    n = len(mm)
    lo = [[f(0)] * n for _ in range(n)]
    for j in range(n):
        d = mm[j][j]
        for r in range(j):
            d = d - lo[j][r] * lo[j][r]
        if not d > 0:
            msg = f"not positive definite at column {j}"
            raise ValueError(msg)
        lo[j][j] = np.sqrt(d)
        for i in range(j + 1, n):
            acc = mm[i][j]
            for r in range(j):
                acc = acc - lo[i][r] * lo[j][r]
            lo[i][j] = acc / lo[j][j]
    return lo


def similar(lo: list, km: list, n: int, f: type) -> list:
    """Return A = L^-1 K L^-T (forward solves by columns, then by rows; symmetric)."""
    x = [[f(0)] * n for _ in range(n)]
    for c in range(n):
        for i in range(n):
            acc = km[i][c]
            for r in range(i):
                acc = acc - lo[i][r] * x[r][c]
            x[i][c] = acc / lo[i][i]
    a = [[f(0)] * n for _ in range(n)]
    for rw in range(n):
        for i in range(n):
            acc = x[rw][i]
            for r in range(i):
                acc = acc - lo[i][r] * a[rw][r]
            a[rw][i] = acc / lo[i][i]
    for i in range(n):
        for j in range(i + 1, n):
            h = (a[i][j] + a[j][i]) / f(2)
            a[i][j] = h
            a[j][i] = h
    return a


def jacobi(a: list, n: int, f: type) -> tuple[list, list]:
    """Return the eigenvalues and the vectors (columns) by cyclic Jacobi (the stub method)."""
    v = [[f(1) if i == j else f(0) for j in range(n)] for i in range(n)]
    eps = np.finfo(f).eps
    norm2 = f(0)
    for i in range(n):
        for j in range(n):
            norm2 = norm2 + a[i][j] * a[i][j]
    for _ in range(30):
        off = f(0)
        for p in range(n):
            for q in range(p + 1, n):
                off = off + a[p][q] * a[p][q]
        if off <= eps * eps * norm2:
            return [a[i][i] for i in range(n)], v
        for p in range(n):
            for q in range(p + 1, n):
                rotate(a, v, p, q, f)
    msg = "Jacobi did not converge"
    raise ValueError(msg)


def rotate(a: list, v: list, p: int, q: int, f: type) -> None:
    """Make a[p][q] zero by one Jacobi rotation (in place), and rotate the vectors."""
    n = len(a)
    apq = a[p][q]
    if apq == 0:
        return
    th = (a[q][q] - a[p][p]) / (f(2) * apq)
    t = f(1) / (abs(th) + np.sqrt(th * th + f(1)))
    if th < 0:
        t = -t
    c = f(1) / np.sqrt(t * t + f(1))
    s = t * c
    for r in range(n):
        arp, arq = a[r][p], a[r][q]
        a[r][p] = c * arp - s * arq
        a[r][q] = s * arp + c * arq
    for r in range(n):
        apr, aqr = a[p][r], a[q][r]
        a[p][r] = c * apr - s * aqr
        a[q][r] = s * apr + c * aqr
    a[p][q] = f(0)
    a[q][p] = f(0)
    for r in range(n):
        vrp, vrq = v[r][p], v[r][q]
        v[r][p] = c * vrp - s * vrq
        v[r][q] = s * vrp + c * vrq
