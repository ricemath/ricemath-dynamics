#!/usr/bin/env python3
"""Check a vendored folder against its SNAPSHOT file.

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder. A missing,
extra, changed or linked file is an error that names the file. Usage:
check_core_snapshot.py [folder] | --self-test
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    errors = []
    expected = {}
    with open(os.path.join(folder, "SNAPSHOT"), encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if len(parts) == 3 and parts[0] == "file":
                expected[parts[2]] = parts[1]
    found = set()
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            if os.path.islink(full):
                errors.append(f"linked file: {os.path.relpath(full, folder)}")
        for name in files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder)
            if rel == "SNAPSHOT" or os.path.islink(full):
                continue
            found.add(rel)
            if rel not in expected:
                errors.append(f"extra file: {rel}")
                continue
            with open(full, "rb") as fh:
                digest = hashlib.sha256(fh.read()).hexdigest()
            if digest != expected[rel]:
                errors.append(f"changed file: {rel}")
    for rel in sorted(set(expected) - found):
        errors.append(f"missing file: {rel}")
    return errors


def self_test():
    base = os.path.join("target", "snapshot-self-test")
    if os.path.isdir(base):
        shutil.rmtree(base)
    cases = {
        "changed": lambda d: open(os.path.join(d, "src/lib.rs"), "ab").write(b"x"),
        "extra": lambda d: open(os.path.join(d, "extra.txt"), "w").write("x"),
        "missing": lambda d: os.remove(os.path.join(d, "src/lib.rs")),
        "linked": lambda d: os.symlink("src/lib.rs", os.path.join(d, "link.rs")),
    }
    names = {"changed": "src/lib.rs", "extra": "extra.txt", "missing": "src/lib.rs", "linked": "link.rs"}
    clean = os.path.join(base, "clean")
    shutil.copytree(DEFAULT, clean, symlinks=True)
    if check(clean):
        print("self-test: clean copy fails", file=sys.stderr)
        return 1
    for case, mutate in cases.items():
        d = os.path.join(base, case)
        shutil.copytree(DEFAULT, d, symlinks=True)
        mutate(d)
        errs = check(d)
        if not any(names[case] in e for e in errs):
            print(f"self-test: case {case} not found: {errs}", file=sys.stderr)
            return 1
    shutil.rmtree(base)
    print("check_core_snapshot self-test ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    errs = check(argv[1] if len(argv) > 1 else DEFAULT)
    for e in errs:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
