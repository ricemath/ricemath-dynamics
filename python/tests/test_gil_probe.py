# Copyright (C) 2026 Kevin J. Rice
"""The compiled module says gil_used = false: the import does not turn the GIL on."""

import subprocess
import sys
import sysconfig
from pathlib import Path

from .gil_probe import compare


def test_import_leaves_the_gil_as_it_was() -> None:
    """Given a fresh process, when the package loads, then the two GIL values agree."""
    done = subprocess.run(
        [sys.executable, str(Path(__file__).with_name("gil_probe.py"))],
        check=False,
        capture_output=True,
        text=True,
        timeout=60,
        cwd=Path(__file__).resolve().parent.parent,
    )
    assert done.returncode == 0, done.stderr
    before, after = (None if x == "None" else x == "True" for x in done.stdout.split())
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(before=before, after=after, free_threaded=free) == []
    if free:
        assert before is False
        assert after is False


def test_compare_finds_a_wrong_pair() -> None:
    """Given a pair that differs or a free-threaded Python with the lock, then it reports."""
    assert compare(before=False, after=True, free_threaded=False)
    assert compare(before=True, after=True, free_threaded=True)
    assert compare(before=True, after=True, free_threaded=False) == []
    assert compare(before=False, after=False, free_threaded=True) == []
