"""Reject direct maturin source-package builds in release workflows."""

from pathlib import Path
import re
import sys


WORKFLOWS = Path(".github/workflows")
DIRECT_SDIST = re.compile(
    r"(?<![\w./-])(?:python(?:\d+(?:\.\d+)?)?\s+-m\s+)?maturin\s+sdist(?:\s|$)"
)


def main() -> int:
    problems = []
    for path in sorted(WORKFLOWS.glob("*.yml")):
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if DIRECT_SDIST.search(line):
                problems.append(f"{path}:{number}: direct maturin sdist command")
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print("source-package workflows use build_sdist.sh")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
