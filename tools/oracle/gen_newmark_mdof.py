"""Generate MDOF Newmark references: oracle Python -I this-file --date YYYY-MM-DD."""
from __future__ import annotations

import importlib
import pathlib
import sys
from typing import Any

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
helpers = importlib.import_module("gen_fixtures")
mp, scipy, solve_ivp = helpers.mp, helpers.scipy, helpers.solve_ivp
def history(system: tuple, inputs: tuple, dtype: type | None = None) -> np.ndarray:
    """Apply the recurrence at 60 digits or with rounded scalar operations."""
    f = mp.mpf if dtype is None else dtype
    m, c, k = (np.array([[f(x) for x in row] for row in a]) for a in system)
    dt, p, u, v = inputs
    dt, u, v = f(dt), np.array(list(map(f, u))), np.array(list(map(f, v)))
    b, d, e = f(4)/(dt*dt), f(4)/dt, f(2)/dt
    def solve(a: np.ndarray, b: np.ndarray) -> np.ndarray:
        """Use independent high-precision Cholesky or a numpy float solve."""
        return (np.array(list(mp.cholesky_solve(mp.matrix(a.tolist()), mp.matrix(b.tolist()))))
                if dtype is None else np.linalg.solve(a, b))
    a = solve(m, np.array(list(map(f, p[0])))-c@v-k@u)
    kh, out = k+e*c+b*m, [np.r_[u, v, a]]
    for load in p[1:]:
        un = solve(kh, np.array(list(map(f, load)))+m@(b*u+d*v+a)+c@(e*u+v))
        vn, a = e*(un-u)-v, b*(un-u)-d*v-a
        u, v = un, vn
        out.append(np.r_[u, v, a])
    return np.array(out, dtype=object if dtype is None else dtype)
def ode(time: float, y: np.ndarray, system: tuple) -> np.ndarray:
    """Continuous equation with interpolated force (route X)."""
    m, c, k, p, t = system
    n = len(m)
    load = [np.interp(time, t, p[:, j]) for j in range(n)]
    return np.r_[y[n:], np.linalg.solve(m, load-c@y[n:]-k@y[:n])]
def errors(writer: Any) -> None:
    """Generate dimensional, finite, symmetry, pivot, and precedence errors."""
    for field, value, error in ((4, 3, "m"), (4, 2, "m"), (5, 3, "c"), (6, 3, "k"),
                               (10, np.nan, "m"), (15, 1, "c"), (19, 1, "k"), (0, 0, "n"),
                               (0, 2**64, "n"),
                               (1, 0, "dt"), (1, np.nan, "dt"), (9, 0, "p"), (27, np.nan, "p"),
                               (9, 5, "p"), (7, 1, "u0"), (24, np.nan, "v0"), (2, 11, "work"),
                               (3, 17, "out"), (13, 0, "NotPositiveDefinite:1"),
                               (21, -1e9, "NotPositiveDefinite:1")):
        a = [2, .01, 12, 18, 4, 4, 4, 2, 2, 6, 2, 0, 0, 3,
             .1, 0, 0, .2, 4, -1, -1, 4, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1]
        a[field] = value
        if (field, value) == (4, 2):
            a[1] = 0
        if field in (4, 5, 6, 7, 9):
            start = int(10+sum(a[4:field]))
            del a[start+int(value):start+([4, 4, 4, 2, 2, 6][field-4])]
        expected = error if ":" in error else f"InvalidInput:{error}"
        writer.error_row(("newmark_mdof", "-", f"bad_{field}_{value}", "-"), a, expected)
    names = ("n", "m", "c", "k", "dt", "p", "u0", "v0", "work", "out")
    for first, name in enumerate(names):
        # All later arguments are invalid too, proving the first error wins.
        args = [1, .01, 4, 3, 1, 1, 1, 1, 1, 1, 1, 0, 4, 0, 0, 1]
        values = (0, np.nan, np.nan, np.nan, 0, np.nan, np.nan, np.nan, 0, 0)
        for field, value in zip((0, 10, 11, 12, 1, 15, 13, 14, 2, 3)[first:],
                                values[first:], strict=True):
            args[field] = value
        writer.error_row(("newmark_mdof", "-", f"order_{name}", "-"), args, f"InvalidInput:{name}")
    for m, k in ((-1, 4), (1, -5)):
        args = [1, 1, 4, 3, 1, 1, 1, 1, 1, 1, m, 0, k, 0, 0, 1]
        writer.error_row(("newmark_mdof", "-", f"pivot_{m}", "-"), args, "NotPositiveDefinite:0")
def generate(dtype: type, date: str) -> None:
    """Write rounded arguments, all history components, bounds, and invalid inputs."""
    writer = helpers.Writer(dtype)
    rows = [f"# gen_newmark_mdof.py v3; Python {sys.version.split()[0]}; date {date}; 60 digits",
            f"# mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}",
            "# O: cholesky_solve; k power of 2 >= max(16, 4x group max mirror error/(eps scale)).",
            "# scale: max magnitude over history per u/v/a group. X: solve_ivp <= .001 scale.",
            "# args: n,dt,work_len,out_len,len(m,c,k,u0,v0,p), then m,c,k,u0,v0,p.",
            "\t".join(helpers.COLUMNS)]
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
                    assert abs(x[i, j]-exact) <= .001*scale
                    key = ("newmark_mdof", "-", f"n{n}_load{kind}", "-", i*3*n+j)
                    group = slice(j//n*n, (j//n+1)*n)
                    error = np.max(np.abs(mirror[:, group]-o[:, group].astype(float)))
                    writer.add(key, args, exact, scale, exact+error)
                    writer.rows[-1][-1] = helpers.text(x[i, j])
    args = [1, .1, 4, 5, 1, 1, 1, 1, 1, 1, 2, .5, 4, 1, 2, 6]
    for j, value in enumerate(history(([[2]], [[.5]], [[4]]), (.1, [[6]], [1], [2]))[0]):
        writer.add(("newmark_mdof", "-", "one_sample", "-", j), args, value, 2, value)
    errors(writer)
    rows.extend("\t".join(row) for row in writer.rows)
    suffix = "_f32" if dtype is np.float32 else ""
    (helpers.ROOT/"tests/data"/f"newmark_mdof{suffix}.tsv").write_text("\n".join(rows)+"\n")
if __name__ == "__main__":
    parser = helpers.argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        for kind in (np.float64, np.float32):
            generate(kind, parser.parse_args().date)
