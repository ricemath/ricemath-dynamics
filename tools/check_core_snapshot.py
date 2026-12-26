"""Check a vendored folder against its SNAPSHOT file.

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder. A missing,
extra, changed or linked file is an error that names the file. Usage:
check_core_snapshot.py [folder] | --self-test
"""

from __future__ import annotations

import hashlib
import shutil
import sys
from pathlib import Path

DEFAULT = "vendor/generated/num-core"


def read_expected(folder: Path) -> dict[str, str]:
    """Read the expected hash of each file from SNAPSHOT."""
    expected = {}
    for line in (folder / "SNAPSHOT").read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            expected[parts[2]] = parts[1]
    return expected


def check_file(path: Path, rel: str, expected: dict[str, str]) -> str | None:
    """Return an error text for one file, or None."""
    if rel not in expected:
        return f"extra file: {rel}"
    if hashlib.sha256(path.read_bytes()).hexdigest() != expected[rel]:
        return f"changed file: {rel}"
    return None


def check(folder: str | Path) -> list[str]:
    """Return the error texts for a folder."""
    folder = Path(folder)
    expected = read_expected(folder)
    errors = []
    found = set()
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_symlink():
            errors.append(f"linked file: {rel}")
        elif path.is_file() and rel != "SNAPSHOT":
            found.add(rel)
            err = check_file(path, rel, expected)
            if err:
                errors.append(err)
    errors.extend(f"missing file: {rel}" for rel in sorted(set(expected) - found))
    return errors


def mutate(case: str, d: Path) -> None:
    """Break the copy in `d` in the way that `case` names."""
    lib = d / "src/lib.rs"
    if case == "changed":
        with lib.open("ab") as fh:
            fh.write(b"x")
    elif case == "extra":
        (d / "extra.txt").write_text("x")
    elif case == "missing":
        lib.unlink()
    else:
        (d / "link.rs").symlink_to("src/lib.rs")


def self_test() -> int:
    """Check that each kind of damage is found, on copies below target/."""
    base = Path("target") / "snapshot-self-test"
    if base.is_dir():
        shutil.rmtree(base)
    names = {
        "changed": "src/lib.rs",
        "extra": "extra.txt",
        "missing": "src/lib.rs",
        "linked": "link.rs",
    }
    clean = base / "clean"
    shutil.copytree(DEFAULT, clean, symlinks=True)
    if check(clean):
        print("self-test: clean copy fails", file=sys.stderr)
        return 1
    for case, name in names.items():
        d = base / case
        shutil.copytree(DEFAULT, d, symlinks=True)
        mutate(case, d)
        errs = check(d)
        if not any(name in e for e in errs):
            print(f"self-test: case {case} not found: {errs}", file=sys.stderr)
            return 1
    shutil.rmtree(base)
    print("check_core_snapshot self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    errs = check(argv[1] if len(argv) > 1 else DEFAULT)
    for e in errs:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
