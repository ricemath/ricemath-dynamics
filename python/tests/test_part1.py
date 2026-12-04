# Copyright (C) 2026 Kevin J. Rice
"""Check the ctypes package against independent native Rust results."""

import pytest

import ricemath_dynamics as dynamics


def test_version() -> None:
    """Given the package, when imported, then expose the native version."""
    if not dynamics.__version__:
        pytest.fail("Native version is empty")
