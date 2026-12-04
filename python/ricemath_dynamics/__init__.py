# Copyright (C) 2026 Kevin J. Rice
"""Structural dynamics through the repository's native C library."""

from ._errors import ERRORS, DynamicsError, ErrorKind
from ._functions import EXPORTS, MdofMatrices, ModalBasis, Sdof
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_dynamics_version().decode()
globals().update(EXPORTS)
globals().update({error.__name__: error for error in ERRORS.values()})
__all__ = [
    "DynamicsError",
    "ErrorKind",
    "LibraryNotFoundError",
    "MdofMatrices",
    "ModalBasis",
    "Sdof",
    "__version__",
]
__all__ += [name for name in EXPORTS if not name.startswith("_")]
__all__ += [error.__name__ for error in ERRORS.values()]
