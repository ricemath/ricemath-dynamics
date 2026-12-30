# Copyright (C) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import sys


def gil_state() -> bool | None:
    """Return True when the GIL is on, or None when this Python cannot say."""
    check = getattr(sys, "_is_gil_enabled", None)
    return check() if check else None


def compare(*, before: bool | None, after: bool | None, free_threaded: bool) -> list[str]:
    """Return the faults of a pair: a lock stays the same, a free-threaded build is off."""
    out = []
    if before != after:
        out.append(f"the import changed the GIL from {before} to {after}")
    if free_threaded and (before is not False or after is not False):
        out.append(f"a free-threaded Python has the GIL on: {before}, {after}")
    return out


def main() -> None:
    """Print the two states, one per line."""
    before = gil_state()
    importlib.import_module("pyrmathdynamics")

    sys.stdout.write(f"{before}\n{gil_state()}\n")


if __name__ == "__main__":
    main()
