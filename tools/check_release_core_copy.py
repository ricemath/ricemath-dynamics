"""Reject wildcard directory components in release workflow copy and append targets."""

from __future__ import annotations

import shlex
import sys
from pathlib import Path


def has_wildcard_parent(target: str) -> bool:
    """Return whether a target's parent path contains a shell wildcard."""
    parent = target.rstrip("/").rsplit("/", 1)[0] if "/" in target.rstrip("/") else ""
    return any(char in parent for char in "*?[")


def problems(text: str) -> list[str]:
    """List workflow lines with wildcard directory components in copy or append targets."""
    errors = []
    for number, line in enumerate(text.splitlines(), 1):
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        try:
            words = shlex.split(stripped, comments=True)
        except ValueError:
            continue
        if words and words[0] == "cp" and len(words) >= 3:
            target = words[-1]
            if has_wildcard_parent(target):
                errors.append(
                    f"line {number}: cp target has a wildcard directory component"
                )
        # Shell append redirections are not ordinary shlex tokens, so inspect their target directly.
        if ">>" in stripped:
            suffix = (
                stripped.split(">>", 1)[1].strip().split()[0]
                if stripped.split(">>", 1)[1].strip()
                else ""
            )
            if suffix and has_wildcard_parent(suffix.strip("\"'")):
                errors.append(
                    f"line {number}: >> target has a wildcard directory component"
                )
    return errors


def self_test() -> None:
    """Check old and corrected target examples, including final filename wildcards."""
    old = 'cp -R src "$pkg_dir"/"$LIB_CRATE"-*/num-core-vendor\n'
    fixed = 'cp -R src "$crate_dir"/num-core-vendor\n'
    assert problems(old), "old wildcard cp target was accepted"
    assert not problems(fixed), "resolved crate directory was rejected"
    assert not problems('printf x >> "$dir"/file-*.txt\n'), (
        "wildcard in final filename was rejected"
    )
    assert problems('printf x >> "$dir"-*/output.txt\n'), (
        "wildcard parent in >> target was accepted"
    )


def main() -> int:
    """Check a release workflow or run the checker's regression cases."""
    if len(sys.argv) == 2 and sys.argv[1] == "--self-test":
        self_test()
        print("check_release_core_copy.py: self-test passed")
        return 0
    if len(sys.argv) != 2:
        print(
            "usage: check_release_core_copy.py WORKFLOW | --self-test", file=sys.stderr
        )
        return 2
    path = Path(sys.argv[1])
    errors = problems(path.read_text(encoding="utf-8"))
    if errors:
        print("\n".join(f"{path}:{error}" for error in errors), file=sys.stderr)
        return 1
    print(f"check_release_core_copy.py: {path} has no wildcard directory targets")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
