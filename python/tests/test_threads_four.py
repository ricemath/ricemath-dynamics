# Copyright (C) 2026 Kevin J. Rice
"""Four threads run the replay rows with the same result bits as one thread."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from .test_replay import read_results, require
from .test_threads import snapshot


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the serial bits."""
    rows, _ = read_results()
    serial = [snapshot(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        threaded = list(pool.map(snapshot, rows))
    require(threaded == serial, "A threaded result differs from the serial result bits")


def test_import_keeps_gil_state() -> None:
    """Given the GIL is off before the import, when the package loads, then it stays off.

    On a build with a GIL the probe has nothing to check and passes.
    """
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; c = getattr(sys, '_is_gil_enabled', None); b = c() if c else None;"
                " import pyrmathdynamics; assert b is not False or not c()"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        timeout=60,
    )
    require(result.returncode == 0, result.stderr)
