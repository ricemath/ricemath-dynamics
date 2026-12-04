# Copyright (C) 2026 Kevin J. Rice
"""Structural dynamics through the repository's native C library."""

from ._errors import ERRORS, DynamicsError, ErrorKind
from ._functions import EXPORTS, MdofMatrices, ModalBasis, Sdof
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_dynamics_version().decode()
globals().update(EXPORTS)
globals().update({error.__name__: error for error in ERRORS.values()})
__all__ = sorted(
    [
        "DynamicsError",
        "ErrorKind",
        "LibraryNotFoundError",
        "MdofMatrices",
        "ModalBasis",
        "Sdof",
        "__version__",
        *EXPORTS,
        *(error.__name__ for error in ERRORS.values()),
    ],
)
