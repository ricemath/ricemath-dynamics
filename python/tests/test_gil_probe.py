# Copyright (C) 2026 Kevin J. Rice
"""The compiled module says gil_used = false: the import does not turn the GIL on."""

import subprocess
import sys
import sysconfig
from pathlib import Path

from .gil_probe import compare
from .test_replay import require


def test_import_leaves_the_gil_as_it_was() -> None:
    """Given a fresh process, when the package loads, then the two GIL values agree."""
    done = subprocess.run(
        [sys.executable, "-m", "tests.gil_probe"],
        check=False,
        capture_output=True,
        text=True,
        timeout=60,
        cwd=Path(__file__).resolve().parent.parent,
    )
    require(done.returncode == 0, done.stderr)
    before, after = (None if x == "None" else x == "True" for x in done.stdout.split())
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    require(compare(before=before, after=after, free_threaded=free) == [], "the GIL changed")
    require(not free or (before is False and after is False), "the GIL is on")


def test_compare_finds_a_wrong_pair() -> None:
    """Given a pair that differs or a free-threaded Python with the lock, then it reports."""
    require(compare(before=False, after=True, free_threaded=False), "a change is not found")
    require(compare(before=True, after=True, free_threaded=True), "a lock is not found")
    require(compare(before=True, after=True, free_threaded=False) == [], "a good pair fails")
    require(compare(before=False, after=False, free_threaded=True) == [], "a good pair fails")
