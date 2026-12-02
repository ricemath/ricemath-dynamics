"""Generate damping matrix O/X fixtures; run with --date YYYY-MM-DD."""
import argparse
import importlib
import math
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")


def values(f: type, n: int) -> tuple:
    """Round a full-mass generalized eigensystem with the D8 sign convention."""
    m = mp.matrix([[i+2 if i == j else mp.mpf(1)/10 for j in range(n)] for i in range(n)])
    k = mp.matrix([[i+5 if i == j else mp.mpf(-1)/3 for j in range(n)] for i in range(n)])
    lower = mp.cholesky(m)
    w, v = mp.eigsy(lower**-1*k*(lower.T)**-1)
    p = (lower.T)**-1*v
    for j in range(n):
        peak = max(abs(p[i, j]) for i in range(n))
        if next(p[i, j] for i in range(n) if 2*abs(p[i, j]) >= peak) < 0:
            for i in range(n):
                p[i, j] = -p[i, j]
    return (*(np.array(x.tolist(), dtype=f) for x in (m, k, p)), np.array(list(w), dtype=f))
def product(a: np.ndarray, b: np.ndarray) -> np.ndarray:
    """Mirror rising scalar multiply-adds, preserving the target type."""
    return np.array([[sum((x*y for x, y in zip(row, col, strict=True)), a.dtype.type(0))
                      for col in b.T] for row in a], dtype=a.dtype)
def rows(f: type) -> list:
    """Build O with mpmath, X with float64 matmul, and bounds from scalar mirrors."""
    result = []
    for n in range(1, 5):
        m, k, p, w = values(f, n)
        z, a, b = np.array([0.02*(j+1) for j in range(n)], dtype=f), f(-0.1), f(0.03)
        mm, kk, pp = (mp.matrix(x.astype(float).tolist()) for x in (m, k, p))
        d = [2*mp.mpf(float(zz))*mp.sqrt(float(ww)) for zz, ww in zip(z, w, strict=True)]
        o = [mp.mpf(float(a))*mm+mp.mpf(float(b))*kk, mm*pp*mp.diag(d)*pp.T*mm.T]
        c = np.array(o[1].tolist(), dtype=f)
        projected = pp.T*mp.matrix(c.astype(float).tolist())*pp
        o.append(mp.matrix([projected[j, j]/(2*mp.sqrt(float(w[j]))) for j in range(n)]))
        work = product(m, p)
        mirror_c = np.array([[sum((work[i,j]*(f(2)*z[j]*np.sqrt(w[j]))*work[col,j]
                                  for j in range(n)), f(0)) for col in range(n)] for i in range(n)])
        mirrors = [a*m+b*k, (mirror_c+mirror_c.T)/f(2),
                   np.diag(product(p.T, product(c, p)))/(f(2)*np.sqrt(w))]
        mf, kf, pf, cf = (x.astype(float) for x in (m, k, p, c))
        cross = [float(a)*mf+float(b)*kf,
                 mf@pf@np.diag(2*z.astype(float)*np.sqrt(w.astype(float)))@pf.T@mf.T,
                 np.diag(pf.T@cf@pf)/(2*np.sqrt(w.astype(float)))]
        packed = [np.array([a, b]), m, k, p.T, w, z, c]
        args = ";".join(",".join(map(str, map(float, x.flat))) for x in packed)
        for t, name in enumerate(("rayleigh_damping_matrix", "modal_damping_matrix",
                                  "modal_damping_ratios")):
            scale = float(max(z)+1) if t == 2 else max(float(abs(v)) for v in o[t]) or 1.0
            err = max(abs(float(v)-float(ref)) for v, ref in
                      zip(mirrors[t].flat, o[t], strict=True))/(np.finfo(f).eps*scale)
            bound = max(16, 2**math.ceil(math.log2(4*err))) if err else 16
            result.append([name, "-", str(n), args, "-", str(n-1), "-",
                           str(float(list(o[t])[n-1])), str(scale), str(bound),
                           str(cross[t].flat[n-1])])
            if n == 1 and t == 0:
                result.append([name, "-", "0", args, "-", "0",
                               "InvalidInput:n", "-", "-", "-", "-"])
    return result
def main() -> None:
    """Write both types with explicit version, precision and date metadata."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for f, suffix in ((np.float64, ""), (np.float32, "_f32")):
        header = (f"# gen_damping_matrix.py v1; {date}; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
                  "precision 60 digits; O: rounded inputs; X: float64 matmul; "
                  "scale=max abs C, ratios=max zeta+1; "
                  "k=power2>=max(16,4 mirror error/(eps scale))\n")
        text = header+"function\tmethod\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx\n"
        path = pathlib.Path(__file__).resolve().parents[2]/"tests"/"data"
        (path/f"damping_matrix{suffix}.tsv").write_text(
            text+"\n".join("\t".join(row) for row in rows(f))+"\n")
if __name__ == "__main__":
    with mp.workdps(60):
        main()
