"""Generate MDOF Newmark references; run with --date YYYY-MM-DD in the oracle environment."""
from __future__ import annotations

import argparse
import math
import pathlib
import sys

import mpmath as mp
import numpy as np
import scipy
from scipy.integrate import solve_ivp

ROOT = pathlib.Path(__file__).resolve().parents[2]


def history(m, c, k, dt, p, u, v, dtype=None):
    """Independent 60-digit recurrence, or explicitly rounded scalar float mirror."""
    n = len(u)
    f = mp.mpf if dtype is None else dtype
    m, c, k = [[[f(x) for x in row] for row in a] for a in (m, c, k)]
    u, v = [f(x) for x in u], [f(x) for x in v]
    dt = f(dt)
    b, d, e = f(4) / (dt * dt), f(4) / dt, f(2) / dt

    def dot(row, x):
        return sum((a * b for a, b in zip(row, x, strict=True)), f(0))

    def factor(a):
        l = [[f(0)] * n for _ in range(n)]
        for j in range(n):
            for i in range(j, n):
                z = a[i][j] - dot(l[i][:j], l[j][:j])
                l[i][j] = f(np.sqrt(z)) if i == j else z / l[j][j]
        return l

    def solve(a, rhs):
        if dtype is None:
            return list(mp.cholesky_solve(mp.matrix(a), mp.matrix(rhs)))
        l, x = factor(a), list(rhs)
        for i in range(n):
            x[i] = (x[i] - dot(l[i][:i], x[:i])) / l[i][i]
        for i in reversed(range(n)):
            x[i] = (x[i] - sum((l[j][i] * x[j] for j in range(i + 1, n)), f(0))) / l[i][i]
        return x

    a = solve(m, [f(p[0][i]) - dot(c[i], v) - dot(k[i], u) for i in range(n)])
    kh = [[k[i][j] + e * c[i][j] + b * m[i][j] for j in range(n)] for i in range(n)]
    out = [u + v + a]
    for load in p[1:]:
        rhs = []
        for i in range(n):
            z = f(load[i])
            for j in range(n):
                z = z + m[i][j] * (b * u[j] + d * v[j] + a[j]) + c[i][j] * (e * u[j] + v[j])
            rhs.append(z)
        un = solve(kh, rhs)
        vn = [e * (x - y) - z for x, y, z in zip(un, u, v, strict=True)]
        a = [b * (x - y) - d * z - w for x, y, z, w in zip(un, u, v, a, strict=True)]
        u, v = un, vn
        out.append(u + v + a)
    return np.array(out, dtype=object if dtype is None else dtype)


def generate(dtype, date):
    """Write all component/time rows, rounded inputs, coarse continuous solutions and errors."""
    rows = []
    for n in (1, 2, 3, 5):
        for kind in range(3):
            m = np.diag(np.arange(n) + 2.0) + 0.1 * np.ones((n, n))
            k = np.diag(np.full(n, 12.0)) - 2 * np.eye(n, k=1) - 2 * np.eye(n, k=-1)
            c = 0.03 * m + 0.01 * k if kind < 2 else np.diag(np.arange(n) * 0.1 + 0.2)
            m, c, k = (a.astype(dtype).astype(float) for a in (m, c, k))
            dt = float(dtype(0.01))
            t = np.arange(200) * dt
            p = np.ones((200, n)) if kind == 0 else np.sin(t[:, None] * 3) * np.ones((1, n))
            if kind == 2:
                p = -p * m.sum(axis=1)
            p = p.astype(dtype).astype(float)
            u, v = np.full(n, float(dtype(0.1))), np.full(n, float(dtype(-0.05)))
            oracle = history(m, c, k, dt, p, u, v)
            mirror = history(m, c, k, dt, p, u, v, dtype)

            def ode(time, state):
                load = np.array([np.interp(time, t, p[:, j]) for j in range(n)])
                return np.concatenate((state[n:], np.linalg.solve(m, load - c @ state[n:] - k @ state[:n])))

            x = solve_ivp(ode, (0, t[-1]), np.concatenate((u, v)), t_eval=t,
                          rtol=1e-10, atol=1e-12, max_step=dt).y.T
            xa = np.array([np.linalg.solve(m, load - c @ y[n:] - k @ y[:n])
                           for load, y in zip(p, x, strict=True)])
            x = np.concatenate((x, xa), axis=1)
            scale = [max(abs(float(z)) for z in oracle[:, q*n:(q+1)*n].flat) for q in range(3)]
            args = [n, dt, *m.flat, *c.flat, *k.flat, *u, *v, *p.flat]
            argtext = ','.join(repr(float(a)) for a in args)
            for i in (0, 1, 50, 199):
                for j in range(3 * n):
                    o, s = float(oracle[i, j]), scale[j // n]
                    err = abs(float(mirror[i, j]) - o) / (np.finfo(dtype).eps * s)
                    bound = max(16, 2 ** math.ceil(math.log2(max(1, 4 * err))))
                    cross = float(x[i, j])
                    if abs(cross - o) > 0.001 * s:
                        raise ValueError('coarse route X exceeds bound')
                    rows.append(['newmark_mdof', '-', f'n{n}_load{kind}', argtext, '-',
                                 str(i*3*n+j), '-', repr(o), repr(s), str(bound), repr(cross)])
    for case, error in [('short_m', 'm'), ('short_c', 'c'), ('short_k', 'k'), ('nan_m', 'm'),
                        ('asym_c', 'c'), ('asym_k', 'k'), ('bad_n', 'n'), ('overflow_n', 'n'),
                        ('zero_dt', 'dt'), ('nan_dt', 'dt'), ('empty_p', 'p'), ('nan_p', 'p'),
                        ('partial_p', 'p'), ('short_u0', 'u0'), ('nan_v0', 'v0'),
                        ('short_work', 'work'), ('short_out', 'out'), ('order_m_dt', 'm'),
                        ('mass_pivot', 'NotPositiveDefinite:1'), ('effective_pivot', 'NotPositiveDefinite:1')]:
        error = error if ':' in error else f'InvalidInput:{error}'
        rows.append(['newmark_mdof', '-', case, '-', '-', '0', error, 'nan', 'nan', 'nan', '-'])
    head = [f'# generator: gen_newmark_mdof.py v1; python {sys.version.split()[0]}; date {date}; precision 60',
            f'# mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}',
            '# args: n, dt, M, C, K (row-major), u0, v0, p (200 rows). index: flattened [u,v,a].',
            '# O: mpmath cholesky_solve. scale: maximum component-group magnitude over the history.',
            '# bound: |y-o| <= k eps scale; k power of 2 >= 4x float-mirror error, >= 16.',
            '# X: scipy solve_ivp, linear loads; |x-o| <= 0.001 scale; |y-x| <= k eps scale + |x-o|.',
            'function\tmethod\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx']
    suffix = '_f32' if dtype is np.float32 else ''
    (ROOT / 'tests' / 'data' / f'newmark_mdof{suffix}.tsv').write_text(
        '\n'.join(head + ['\t'.join(row) for row in rows]) + '\n', encoding='utf-8')


def main():
    """Generate both files using only independent oracle libraries."""
    parser = argparse.ArgumentParser()
    parser.add_argument('--date', required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    for dtype in (np.float64, np.float32):
        generate(dtype, date)


if __name__ == '__main__':
    main()
