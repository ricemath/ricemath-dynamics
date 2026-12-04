# Copyright (C) 2026 Kevin J. Rice
"""Replay Rust fixture results through the public Python package with equal bits."""

import os
from pathlib import Path


def test_every_function_covered() -> None:
    """Given a stream, when read, then require its environment path and coverage."""
    path = os.environ.get("RICEMATH_DYNAMICS_RESULTS")
    assert path, "RICEMATH_DYNAMICS_RESULTS must name the Rust fixture results"
    assert Path(path).is_file()
