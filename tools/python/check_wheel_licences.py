#!/usr/bin/env python3
"""Check that every wheel in a folder carries the repository licence texts."""

from __future__ import annotations

import sys
import zipfile
from pathlib import Path

NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    """Make CRLF and bare CR line endings equal to LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check_folder(folder: Path) -> list[str]:
    """Return errors for missing or mismatched licence members in wheels."""
    expected = {name: normalized(Path(name).read_bytes()) for name in NAMES}
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        return [f"{folder}: no .whl files found"]

    problems: list[str] = []
    for wheel_path in wheels:
        try:
            with zipfile.ZipFile(wheel_path) as wheel:
                members = wheel.namelist()
                for name in NAMES:
                    suffix = f".dist-info/licenses/{name}"
                    found = [member for member in members if member.endswith(suffix)]
                    if len(found) != 1:
                        problems.append(
                            f"{wheel_path}: {name}: expected one member, found {len(found)}"
                        )
                    elif normalized(wheel.read(found[0])) != expected[name]:
                        problems.append(f"{wheel_path}: {name} differs from the repository file")
        except (OSError, zipfile.BadZipFile) as error:
            problems.append(f"{wheel_path}: {error}")
    return problems


def main() -> int:
    """Check the requested folder and report every issue."""
    if len(sys.argv) != 2:
        print(f"usage: {Path(sys.argv[0]).name} FOLDER", file=sys.stderr)
        return 2
    problems = check_folder(Path(sys.argv[1]))
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
