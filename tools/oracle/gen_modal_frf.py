"""Generate modal FRF rows from rounded inputs; no crate code is called."""
import argparse
import importlib
import math
import pathlib
import sys

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")


def system(n: int) -> tuple:
    """Return diagonal mass, shear stiffness and 60-digit mass-normalized modes."""
    mass = mp.diag(list(range(1, n + 1)))
    stiff = mp.zeros(n)
    for i in range(n):
        stiff[i, i] += 4 * (n - i)
        if i:
            stiff[i - 1, i - 1] += 4 * (n - i)
            stiff[i - 1, i] = stiff[i, i - 1] = -4 * (n - i)
    root = mp.diag([1 / mp.sqrt(i + 1) for i in range(n)])
    eig, vec = mp.eigsy(root * stiff * root)
    phi = (root * vec).T
    for j in range(n):
        sign = next(v for v in phi[j, :] if 2 * abs(v) >= max(map(abs, phi[j, :])))
        if sign < 0:
            for i in range(n):
                phi[j, i] = -phi[j, i]
    return mass, stiff, eig, phi, phi * mass * mp.ones(n, 1)
def rows(dtype: type) -> list[list[str]]:
    """Return O, numpy mirror bounds, full matrix solve X and invalid-input rows."""
    result = []
    for n in (1, 2, 3):
        mass, stiff, eig, modes, participation = system(n)
        e, p, g = ([dtype(float(v)) for v in a] for a in (eig, modes, participation))
        for zi, z in enumerate(map(dtype, (0, 0.02, 0.5))):
            for ground in ((n + zi) % 2 == 0,):
                w = dtype((0, float(mp.sqrt(eig[0])) * 0.999, float(mp.sqrt(eig[0])))[zi])
                if n > 1 and zi == 0:
                    w = dtype((float(mp.sqrt(eig[0])) + float(mp.sqrt(eig[1]))) / 2)
                load = [dtype((-1) ** i * (i + 1)) for i in range(n)]
                oracle, mirror = [mp.mpc(0) for _ in range(n)], np.zeros(n, complex)
                for j in range(n):
                    shape = p[j * n:(j + 1) * n]
                    amp = -mp.mpf(float(g[j])) if ground else sum(
                        mp.mpf(float(a)) * mp.mpf(float(b))
                        for a, b in zip(shape, load, strict=True))
                    amp_f = -g[j] if ground else sum(
                        (a * b for a, b in zip(shape, load, strict=True)), dtype(0))
                    natural = mp.sqrt(float(e[j]))
                    h = 1 / (mp.mpf(float(e[j])) - mp.mpf(float(w)) ** 2
                             + 2j * mp.mpf(float(z)) * natural * mp.mpf(float(w)))
                    wj = dtype(np.sqrt(e[j]))
                    d, q = (wj - w) * (wj + w), dtype(2) * z * wj * w
                    s = dtype(1) / dtype(np.hypot(d, q))
                    for i, value in enumerate(shape):
                        oracle[i] += mp.mpf(float(value)) * amp * h
                        re, im = dtype(mirror[i].real), dtype(mirror[i].imag)
                        mirror[i] = complex(re + value * amp_f * (d * s * s),
                                            im + value * amp_f * (-q * s * s))
                mat, k = np.array(mass.tolist(), float), np.array(stiff.tolist(), float)
                ph = np.array(p, float).reshape(n, n)
                c = mat @ ph.T @ np.diag(2 * float(z) * np.sqrt(np.array(e, float))) @ ph @ mat
                x = np.linalg.solve(k - float(w) ** 2 * mat + 1j * float(w) * c,
                                    -mat @ np.ones(n) if ground else load)
                scale = float(max(map(abs, oracle)))
                err = max(abs(complex(o) - v) for o, v in zip(oracle, mirror, strict=True))
                units = err / (np.finfo(dtype).eps * scale)
                bound = max(16, 2 ** math.ceil(math.log2(max(1, 4 * units))))
                assert all(abs(complex(o) - v) < 0.001 * scale
                           for o, v in zip(oracle, x, strict=True))
                args = [n, float(z), float(w), *map(float, e + p + g + load)]
                for component in (zi % 2,):
                    index = 2 * ((n + zi) % n) + component
                    o = (oracle[index // 2].real, oracle[index // 2].imag)[component]
                    cross = (x[index // 2].real, x[index // 2].imag)[component]
                    result.append(["modal_ground_frf" if ground else "modal_force_frf", "-",
                                   f"n{n}_z{zi}", ",".join(map(repr, args)), "-", str(index), "-",
                                   repr(float(o)), repr(scale), str(bound), repr(float(cross))])
    errors = [("zero_n", 0, 0, "n"), ("zero_e", 3, 0, "omega2"),
              ("nan_phi", 4, math.nan, "phi"), ("negative_z", 1, -1, "zeta"),
              ("negative_w", 2, -1, "w"), ("resonance", 1, 0, "w"),
              ("short_e", 1, 0.02, "omega2"), ("short_phi", 1, 0.02, "phi"),
              ("short_load", 1, 0.02, "force"), ("short_out", 1, 0.02, "out"),
              ("nan_load", 6, math.inf, "force"), ("nan_load", 5, math.nan, "gamma")]
    for i, (case, arg, value, error) in enumerate(errors):
        args = [1, 0.02, 2, 4, 1, 1, 1]
        args[arg] = value
        name = "modal_ground_frf" if i % 2 else "modal_force_frf"
        result.append([name, "-", case, ",".join(map(repr, args)), "-", "0",
                       f"InvalidInput:{error}", "nan", "nan", "nan", "-"])
    return result
def main() -> None:
    """Write both float files with reproducible provenance and bound rules."""
    cli = argparse.ArgumentParser()
    cli.add_argument("--date", required=True)
    date = cli.parse_args().date
    with mp.workdps(60):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            header = [(f"# generator: tools/oracle/gen_modal_frf.py v1; py {sys.version.split()[0]};"
                       f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
                       f"date {date}; precision 60 digits; type {dtype.__name__}"),
                      ("# args: n,zeta,w,omega2(n),phi(n*n),gamma(n),force(n), rounded to file type; "
                       "index: interleaved re,im"),
                      ("# O: mpmath modal sum; scale=max_i |out_i|; "
                       "k=max(16,next_power_of_two(4*mirror_error/(eps*scale))); "
                       "X: numpy full matrix solve, within 0.001 scale; bound k*eps*scale+|x-o|"),
                      "function\tmethod\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx"]
            data = rows(dtype)
            assert len(data) <= 60
            path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
            (path / f"modal_frf{suffix}.tsv").write_text(
                "\n".join([*header, *("\t".join(row) for row in data)]) + "\n", encoding="utf-8")
if __name__ == "__main__":
    main()
