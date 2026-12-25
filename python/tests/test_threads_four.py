# Copyright (C) 2026 Kevin J. Rice
"""Four threads run the replay rows with the same result bits as one thread."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from .test_replay import read_results, require
from .test_threads import snapshot

GIL_PROBE = (
    "import sys\n"
    "check = getattr(sys, '_is_gil_enabled', None)\n"
    "before = check() if check else None\n"
    "import pyrmathdynamics\n"
    "assert before is not False or not check(), 'the import turned the GIL on'\n"
)


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the serial bits."""
    rows, _ = read_results()
    serial = [snapshot(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        threaded = list(pool.map(snapshot, rows))
    require(threaded == serial, "A threaded result differs from the serial result bits")


def test_import_keeps_gil_state() -> None:
    """Given the GIL is off before the import, when the package loads, then it stays off."""
    result = subprocess.run(
        [sys.executable, "-X", "gil=0", "-c", GIL_PROBE],
        check=False,
        capture_output=True,
        text=True,
        timeout=60,
    )
    require(result.returncode == 0, result.stderr)
