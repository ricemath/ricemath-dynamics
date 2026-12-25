# Copyright (C) 2026 Kevin J. Rice
"""Four threads run the replay rows with the same result bits as one thread."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from .test_replay import read_results
from .test_threads import snapshot


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the serial bits."""
    rows, _ = read_results()
    serial = [snapshot(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        threaded = list(pool.map(snapshot, rows))
    assert threaded == serial


def test_import_keeps_gil_state() -> None:
    """Given the GIL is off before the import, when the package loads, then it stays off."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathdynamics\n"
        "assert before is not False or not check(), 'the import turned the GIL on'\n"
    )
    done = subprocess.run([sys.executable, "-X", "gil=0", "-c", code], check=False, capture_output=True, text=True)
    assert done.returncode == 0, done.stderr
