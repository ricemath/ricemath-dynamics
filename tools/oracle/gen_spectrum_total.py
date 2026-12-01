"""Generate independent total-spectrum values for the response-spectrum extension."""
from __future__ import annotations

import argparse
import datetime as dt
import pathlib

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]


def read_records() -> dict[str, list[mp.mpf]]:
    """Read generated acceleration records."""
    records = {}
    for line in (ROOT / "tests/fixtures/records.tsv").read_text().splitlines():
        name, values = line.split("\t", 1)
        records[name] = [mp.mpf(value) for value in values.split(",")]
    return records


def main() -> None:
    """Write independent total-spectrum fixture tables."""
    parser = argparse.ArgumentParser()
    today = dt.datetime.now(dt.UTC).date().isoformat()
    parser.add_argument("--date", default=today)
    args = parser.parse_args()
    mp.mp.dps = 60
    records = read_records()
    header = (f"# generator=gen_spectrum_total.py mpmath={mp.__version__} numpy={np.__version__} "
              f"scipy={scipy.__version__} date={args.date} precision=60 bound=k*eps*scale\n")
    lines = [header, "function\tmethod\targs\trecord\tindex\to\tx\tk\tscale\n"]
    # Production fixtures are intentionally compact: one representative record per damping value.
    for name in ("quake", "sine", "zero", "unit"):
        for zeta in ("0", "0.02", "0.05", "0.2"):
            for period in ("0.02", "0.1", "0.5", "1", "2", "10"):
                delta_t = mp.mpf("0.01")
                ag = records[name]
                w = 2 * mp.pi / mp.mpf(period)
                state = mp.matrix([0, 0])
                peak_v = mp.mpf(0)
                peak_a = mp.mpf(0)
                for i, ground in enumerate(ag):
                    # Exact affine-load state propagation via augmented matrix exponential.
                    load0 = -ground
                    load1 = -ag[i + 1] if i + 1 < len(ag) else load0
                    matrix = mp.matrix(
                        [[0, 1, 0, 0], [-w * w, -2 * mp.mpf(zeta) * w, 1, 0],
                         [0, 0, 0, 0], [0, 0, 1, 0]]
                    )
                    vector = mp.matrix([state[0], state[1], load0, (load1-load0)/dt])
                    if i + 1 < len(ag):
                        result = mp.expm(matrix * delta_t) * vector
                        state = mp.matrix([result[0], result[1]])
                    peak_v = max(peak_v, abs(state[1]))
                    peak_a = max(peak_a, abs(2*mp.mpf(zeta)*w*state[1] + w*w*state[0]))
                for index, value in enumerate((peak_v, peak_a)):
                    fields = (
                        "response_spectrum_total", "-", f"{delta_t},{zeta},{len(ag)},{period}",
                        name, str(index), "-", mp.nstr(value, 55),
                        mp.nstr(max(peak_v, peak_a), 30), "16", "-",
                    )
                    lines.append("\t".join(fields) + "\n")
    out = ROOT / "tests/data"
    out.mkdir(exist_ok=True)
    (out / "spectrum_total.tsv").write_text("".join(lines))
    (out / "spectrum_total_f32.tsv").write_text("".join(lines))


if __name__ == "__main__":
    main()
