# Copyright (C) 2026 Kevin J. Rice
"""The exception classes of the native layers: names, bases, fields and status numbers.

The ctypes layer (``_native.py``) and the pyo3 module (``_native_pyo3``) both raise these
classes; the tests of ``python/tests/test_bdd_pyo3_errors.py`` hold both to this table.
"""

BASE = ("DynamicsError", ("Exception",))

# Status number (the low byte of a C status) -> (class name, base class names).
KINDS = {
    1: ("InvalidInputError", ("DynamicsError", "ValueError")),
    2: ("UnstableError", ("DynamicsError", "ArithmeticError")),
    3: ("NotPositiveDefiniteError", ("DynamicsError", "ArithmeticError")),
    4: ("NotConvergedError", ("DynamicsError", "ArithmeticError")),
    5: ("NullPointerError", ("DynamicsError", "ValueError")),
    6: ("PanicError", ("DynamicsError", "ArithmeticError")),
    7: ("UnknownError", ("DynamicsError", "ArithmeticError")),
}

# The fields that every exception instance has, in the order they are set.
FIELDS = ("status", "kind", "kind_name", "name", "reason", "position")

# The optional numeric fields, by the bit of the C detail `set` mask that marks each one.
OPTIONAL_FIELDS = ("expected", "found", "index", "expected_value", "found_value")
