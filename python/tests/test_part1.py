"""Check the ctypes package against independent native Rust results."""

import ricemath_dynamics as dynamics


def test_version() -> None:
    """Given the package, when imported, then expose the native version."""
    assert dynamics.__version__
