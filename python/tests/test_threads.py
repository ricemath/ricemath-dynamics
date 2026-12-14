# Copyright (C) 2026 Kevin J. Rice
"""Compare concurrent fixture calls with serial result bits and error details."""

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pyrmathdynamics as dynamics

from .test_replay import CALLS, Row, call_arguments, read_results, require

TIME_LIMIT = 20


def snapshot(row: Row) -> bytes | tuple:
    """Call with fresh buffers and retain all result bits or copied error fields."""
    try:
        function, values, outputs = call_arguments(row)
        result = function(**values)
    except dynamics.DynamicsError as error:
        return type(error), tuple(sorted(vars(error).items()))
    if outputs:
        result = [value for name in outputs for value in values[name]]
    elif not isinstance(result, (tuple, list)):
        result = [result]
    return struct.pack(f">{len(result)}d", *result)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when all rows run four times, then match serial in 20 s."""
    started = monotonic()
    fixture_rows, _ = read_results()
    # Fixture components repeat full calls; retain every distinct argument bit pattern.
    rows = list(
        {
            (
                row.precision,
                row.number,
                struct.pack(f">{len(row.args)}d", *row.args),
            ): row
            for row in fixture_rows
        }.values(),
    )
    require(
        {(row.precision, row.number) for row in rows}
        == {
            (precision, number)
            for precision in ("f64", "f32")
            for number in range(len(CALLS))
        },
        "Every function and precision must be exercised",
    )
    serial = [snapshot(row) for row in rows]
    # The C library has no state; each call makes its own detail struct.
    # ctypes releases the lock during native calls; caller buffers stay separate.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for index, actual in enumerate(pool.map(snapshot, rows * 4)):
            row = rows[index % len(rows)]
            require(
                actual == serial[index % len(rows)],
                f"Concurrent mismatch: {row.precision} {row.number} {row.label}",
            )
    elapsed = monotonic() - started
    require(
        elapsed < TIME_LIMIT, f"Concurrent replay took {elapsed:.3f} s (limit 20 s)"
    )
