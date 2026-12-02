"""Generate MDOF Newmark references: oracle Python -I this-file --date YYYY-MM-DD."""
from __future__ import annotations

import argparse
import importlib
import pathlib
import sys

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
solve_ivp = importlib.import_module("scipy.integrate").solve_ivp
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
helpers = importlib.import_module("gen_fixtures")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def dot(a: list, b: list) -> object:
    """Sum products in ascending order."""
    return sum((x*y for x, y in zip(a, b, strict=True)), 0)


def solve(a: list, rhs: list, dtype: type | None) -> list:
    """Independent Cholesky oracle or scalar rounded Cholesky mirror."""
    if dtype is None:
        return list(mp.cholesky_solve(mp.matrix(a), mp.matrix(rhs)))
    n, x = len(a), rhs.copy()
    lower = [[dtype(0)]*n for _ in a]
    for j in range(n):
        for i in range(j, n):
            z = a[i][j]-dot(lower[i][:j], lower[j][:j])
            lower[i][j] = dtype(np.sqrt(z)) if i == j else z/lower[j][j]
    for backward in (False, True):
        for r in range(n):
            i = n-1-r if backward else r
            terms = ((lower[j][i]*x[j] for j in range(i+1, n)) if backward
                     else (lower[i][j]*x[j] for j in range(i)))
            x[i] = (x[i]-sum(terms, 0))/lower[i][i]
    return x



def history(system: tuple, inputs: tuple, dtype: type | None = None) -> np.ndarray:
    """Apply the recurrence at 60 digits or with rounded scalar operations."""
    f = mp.mpf if dtype is None else dtype
    m, c, k = [[[f(x) for x in row] for row in a] for a in system]
    dt, p, u, v = inputs
    dt, u, v = f(dt), list(map(f, u)), list(map(f, v))
    n = len(u)
    b, d, e = f(4)/(dt*dt), f(4)/dt, f(2)/dt
    a = solve(m, [f(p[0][i])-dot(c[i], v)-dot(k[i], u) for i in range(n)], dtype)
    kh = [[k[i][j]+e*c[i][j]+b*m[i][j] for j in range(n)] for i in range(n)]
    out = [u+v+a]
    for load in p[1:]:
        rhs = list(map(f, load))
        for i in range(n):
            for j in range(n):
                rhs[i] = rhs[i]+m[i][j]*(b*u[j]+d*v[j]+a[j])+c[i][j]*(e*u[j]+v[j])
        un = solve(kh, rhs, dtype)
        vn = [e*(x-y)-z for x, y, z in zip(un, u, v, strict=True)]
        a = [b*(x-y)-d*z-w for x, y, z, w in zip(un, u, v, a, strict=True)]
        u, v = un, vn
        out.append(u+v+a)
    return np.array(out, dtype=object if dtype is None else dtype)


def ode(time: float, y: np.ndarray, system: tuple) -> np.ndarray:
    """Continuous equation with interpolated force (route X)."""
    m, c, k, p, t = system
    n = len(m)
    load = [np.interp(time, t, p[:, j]) for j in range(n)]
    return np.r_[y[n:], np.linalg.solve(m, load-c@y[n:]-k@y[:n])]


def generate(dtype: type, date: str) -> None:
    """Write rounded arguments, all history components, bounds, and invalid inputs."""
    rows = [f"# gen_newmark_mdof.py v2; Python {sys.version.split()[0]}; date {date}; 60 digits",
            f"# mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}",
            "# O: cholesky_solve; k power of 2 >= max(16, 4x mirror error/(eps scale)).",
            "# scale: max magnitude over history per u/v/a group. X: solve_ivp <= .001 scale.",
            "# args: n,dt,work_len,out_len,len(m,c,k,u0,v0,p), then m,c,k,u0,v0,p.",
            "function\tmethod\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx"]
    for n in (1, 2, 3, 5):
        for kind in range(3):
            m = np.diag(np.arange(n)+2.0)+0.1*np.ones((n, n))
            k = np.diag(np.full(n, 12.0))-2*np.eye(n, k=1)-2*np.eye(n, k=-1)
            c = .03*m+.01*k if kind < 2 else np.diag(np.arange(n)*.1+.2)
            m, c, k = (a.astype(dtype).astype(float) for a in (m, c, k))
            dt, u = float(dtype(.01)), np.full(n, float(dtype(.1)))
            v = np.full(n, float(dtype(-.05)))
            t = np.arange(200)*dt
            p = np.ones((200, n)) if kind == 0 else np.sin(t[:, None]*3)*np.ones((1, n))
            p = (p if kind < 2 else -p*m.sum(axis=1)).astype(dtype).astype(float)
            o, mirror = history((m, c, k), (dt, p, u, v)), history((m, c, k), (dt, p, u, v), dtype)
            sol = solve_ivp(ode, (0, t[-1]), np.r_[u, v], t_eval=t,
                            rtol=1e-10, atol=1e-12, max_step=dt, args=((m, c, k, p, t),))
            assert sol.success
            x = np.array([np.r_[y, ode(time, y, (m, c, k, p, t))[n:]]
                          for time, y in zip(t, sol.y.T, strict=True)])
            args = [n, dt, 2*n*n+2*n, 600*n, n*n, n*n, n*n, n, n, 200*n,
                    *m.flat, *c.flat, *k.flat, *u, *v, *p.flat]
            for i in (0, 1, 50, 199):
                for j in range(3*n):
                    scale = max(abs(float(z)) for z in o[:, j//n*n:(j//n+1)*n].flat)
                    exact = float(o[i, j])
                    bound = max(16, helpers.pow2ceil(4*abs(float(mirror[i, j])-exact)
                                                   /(np.finfo(dtype).eps*scale) or 1))
                    assert abs(x[i, j]-exact) <= .001*scale
                    row = ["newmark_mdof", "-", f"n{n}_load{kind}",
                           ",".join(map(helpers.text, args)), "-", str(i*3*n+j), "-",
                           helpers.text(exact), helpers.text(scale), str(bound),
                           helpers.text(x[i, j])]
                    rows.append("\t".join(row))
    for field, value, error in ((4, 3, "m"), (5, 3, "c"), (6, 3, "k"), (10, np.nan, "m"),
                               (15, 1, "c"), (19, 1, "k"), (0, 0, "n"), (0, 2**64, "n"),
                               (1, 0, "dt"), (1, np.nan, "dt"), (9, 0, "p"), (27, np.nan, "p"),
                               (9, 5, "p"), (7, 1, "u0"), (24, np.nan, "v0"), (2, 11, "work"),
                               (3, 17, "out"), (13, 0, "NotPositiveDefinite:1"),
                               (21, -1e9, "NotPositiveDefinite:1")):
        a = [2, .01, 12, 18, 4, 4, 4, 2, 2, 6, 2, 0, 0, 3,
             .1, 0, 0, .2, 4, -1, -1, 4, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1]
        a[field] = value
        if field in (4, 5, 6, 7, 9):
            start = int(10+sum(a[4:field]))
            del a[start+int(value):start+([4, 4, 4, 2, 2, 6][field-4])]
        expected = error if ":" in error else f"InvalidInput:{error}"
        rows.append("\t".join(["newmark_mdof", "-", f"bad_{field}_{value}",
                               ",".join(map(helpers.text, a)), "-", "0", expected,
                               "nan", "nan", "nan", "-"]))
    suffix = "_f32" if dtype is np.float32 else ""
    (ROOT/"tests/data"/f"newmark_mdof{suffix}.tsv").write_text("\n".join(rows)+"\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        for kind in (np.float64, np.float32):
            generate(kind, parser.parse_args().date)
