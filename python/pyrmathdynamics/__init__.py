# Copyright (C) 2026 Kevin J. Rice
"""Structural dynamics through the compiled pyo3 module, else the ctypes layer.

When ``pyrmathdynamics._native_pyo3`` is present (the wheel), each public function that it has
is the pyo3 function; the other functions stay on the ctypes layer over the bundled C library.
Without the pyo3 module, every function is the ctypes function. The public names, the
signatures and the exception classes are the same in both cases. ``BACKEND`` names the case.
"""

import functools
import importlib
from collections.abc import Callable
from types import ModuleType

from ._functions import EXPORTS, MdofMatrices, ModalBasis, Sdof
from ._native import (
    DECLARATIONS,
    ERRORS,
    LIB,
    DynamicsError,
    ErrorKind,
    LibraryNotFoundError,
)
from ._uncertain import (
    SPEC,
    BadCorrelationError,
    BadStdDevError,
    NearLimitWarning,
    UnavailableError,
    UncertainResult,
)
from ._uncertain import wrap as _wrap

_pyo3: ModuleType | None
try:
    _pyo3 = importlib.import_module("._native_pyo3", __package__)
except ImportError:
    _pyo3 = None

# The C layer adds the 1-based C argument position of the named input to the status
# (capi/src/lib.rs `at`); the pyo3 module gives the kind only. These tables add it the same way.
_PARAMETERS = {
    line.split()[0]: [item.split(":")[1] for item in line.split()[1:]]
    for line in DECLARATIONS.splitlines()
    if line.strip()
}
_ALIASES = {"omega": "sys", "zeta": "sys", "u0": "init", "v0": "init"}
_POSITIONED_KINDS = (ErrorKind.INVALID_INPUT, ErrorKind.NULL_POINTER)


def _positioned(name: str, function: Callable[..., object]) -> Callable[..., object]:
    """Return the pyo3 `function` with the C argument position added to its errors."""
    parameters = _PARAMETERS.get(name.removesuffix("_f32"))
    if parameters is None:
        return function

    @functools.wraps(function)
    def call(*arguments: object, **keywords: object) -> object:
        try:
            return function(*arguments, **keywords)
        except DynamicsError as error:
            field = error.name if error.name in parameters else _ALIASES.get(error.name)
            if error.kind in _POSITIONED_KINDS and error.position is None and field in parameters:
                error.position = parameters.index(field)
                error.status = error.kind + 256 * (error.position + 1)
            raise

    return call


__version__ = LIB.rm_dynamics_version().decode()
_functions = EXPORTS.copy()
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
            _functions[_name] = _positioned(_name, getattr(_pyo3, _name))
for _name, _function in list(_functions.items()):
    if _name.removesuffix("_f32") in SPEC:
        _functions[_name] = _wrap(_name, _function, int(_name.endswith("_f32")), Sdof)
from ._number_forms_generated import _install

_install(_functions)
globals().update(_functions)
globals().update({error.__name__: error for error in ERRORS.values()})
__all__ = [
    "BACKEND",
    "BadCorrelationError",
    "BadStdDevError",
    "DynamicsError",
    "ErrorKind",
    "LibraryNotFoundError",
    "MdofMatrices",
    "ModalBasis",
    "NearLimitWarning",
    "Sdof",
    "UnavailableError",
    "UncertainResult",
    "__version__",
]
__all__ += [name for name in _functions if not name.startswith("_")]
__all__ += [error.__name__ for error in ERRORS.values()]
