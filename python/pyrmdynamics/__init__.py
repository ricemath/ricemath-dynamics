# Copyright (C) 2026 Kevin J. Rice
"""Structural dynamics through the compiled pyo3 module, else the ctypes layer.

When ``pyrmdynamics._native_pyo3`` is present (the wheel), each public function that it has
is the pyo3 function; the other functions stay on the ctypes layer over the bundled C library.
Without the pyo3 module, every function is the ctypes function. The public names, the
signatures and the exception classes are the same in both cases. ``BACKEND`` names the case.
"""

from types import ModuleType

from ._functions import EXPORTS, MdofMatrices, ModalBasis, Sdof
from ._native import ERRORS, LIB, DynamicsError, ErrorKind, LibraryNotFoundError

_pyo3: ModuleType | None
try:
    from . import _native_pyo3 as _pyo3
except ImportError:
    _pyo3 = None

__version__ = LIB.rm_dynamics_version().decode()
_functions = dict(EXPORTS)
if _pyo3 is None:
    BACKEND = "ctypes"
else:
    BACKEND = "pyo3"
    # The pyo3 module raises the class of its ERRORS table: use the ctypes classes there.
    _pyo3.ERRORS.update(ERRORS)
    for _error in (DynamicsError, *ERRORS.values()):
        setattr(_pyo3, _error.__name__, _error)
    for _name in EXPORTS:
        if callable(getattr(_pyo3, _name, None)):
            _functions[_name] = getattr(_pyo3, _name)
globals().update(_functions)
globals().update({error.__name__: error for error in ERRORS.values()})
__all__ = [
    "BACKEND",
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
