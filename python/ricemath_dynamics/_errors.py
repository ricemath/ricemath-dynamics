# Copyright (C) 2026 Kevin J. Rice
"""Per-call native error translation."""

from enum import IntEnum

from ._native import LIB, Detail

ErrorKind = IntEnum(
    "ErrorKind",
    "OK INVALID_INPUT UNSTABLE NOT_POSITIVE_DEFINITE "
    "NOT_CONVERGED NULL_POINTER PANIC UNKNOWN_ERROR",
    start=0,
)


class DynamicsError(Exception):
    """A native failure with copied, call-local diagnostic fields."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy only numeric fields whose presence bits are set."""
        self.status, self.kind = status, status & 255
        self.kind_name = LIB.rm_dynamics_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, field in enumerate(
            ("expected", "found", "index", "expected_value", "found_value"),
        ):
            if detail.set & (1 << bit):
                setattr(self, field, getattr(detail, field))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


ERRORS = {}
for kind, name in enumerate(
    (
        "InvalidInputError",
        "UnstableError",
        "NotPositiveDefiniteError",
        "NotConvergedError",
        "NullPointerError",
        "PanicError",
        "UnknownError",
    ),
    1,
):
    ERRORS[kind] = type(
        name,
        (DynamicsError, ValueError if kind in (1, 5) else ArithmeticError),
        {"__module__": "ricemath_dynamics", "__doc__": f"Native {name} failure."},
    )
globals().update({error.__name__: error for error in ERRORS.values()})


def check(code: int, detail: Detail) -> None:
    """Raise the native kind's exception with this call's detail."""
    if code:
        raise ERRORS.get(code & 255, ERRORS[7])(code, detail)
