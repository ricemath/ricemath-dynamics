"""Gate check: workflow action pins.

Fails when a workflow pins pypa/gh-action-pypi-publish to a commit that does
not exist (aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b), and when a
`uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters.
Standard library only. No network: the check reads the workflow files only.

Usage: python3 -I tools/check_action_pins.py [--self-test] [WORKFLOW_DIR]
"""

import re
import sys
from pathlib import Path

BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([A-Za-z0-9_.\-]+/[^@\s]+)@(\S+)")
SHA = re.compile(r"^[0-9a-f]{40}$")
GOOD_PYPI = "7245906fb61fa33a13554f9d5fb856fe61758086"
GOOD_CHECKOUT = "34e114876b0b11c390a56381ad16ebd13914f8d5"
SHORT_SETUP_PYTHON = "7f4fc3e22c37d6ff65e88745f38bd3157c663f7"


def pin_problems(name: str, text: str) -> list[str]:
    """Return one message per bad pin line, with file name and line number."""
    problems = []
    for n, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            problems.append(
                f"{name}:{n}: pypa/gh-action-pypi-publish pinned to "
                f"nonexistent commit {BAD_PYPI_PIN}"
            )
            continue
        m = USES.match(line)
        if m:
            ref = re.split(r"\s|#", m.group(2))[0]
            if not SHA.match(ref):
                problems.append(
                    f"{name}:{n}: action {m.group(1)} ref {ref!r} "
                    "is not a 40-character lowercase sha"
                )
    return problems


def self_test() -> None:
    """Check the bad pin, a short sha, and a correct file."""
    good = (
        "    steps:\n"
        f"      - uses: pypa/gh-action-pypi-publish@{GOOD_PYPI} # v1.14.3\n"
        f"      - uses: actions/checkout@{GOOD_CHECKOUT}\n"
    )
    bad_pin = (
        f"      - uses: pypa/gh-action-pypi-publish@{BAD_PYPI_PIN} # v1.14.3\n"
    )
    short = f"      - uses: actions/setup-python@{SHORT_SETUP_PYTHON}\n"
    assert len(pin_problems("t.yml", bad_pin)) == 1
    assert pin_problems("t.yml", "x: 1\n" + bad_pin)[0].startswith("t.yml:2:")
    assert len(pin_problems("t.yml", short)) == 1
    assert pin_problems("t.yml", good) == []
    print("check_action_pins: self-test ok")


def main(argv: list[str]) -> int:
    """Run the self-test, then check every workflow file in the directory."""
    if "--self-test" in argv:
        self_test()
        return 0
    args = [a for a in argv if not a.startswith("--")]
    root = Path(args[0] if args else ".github/workflows")
    self_test()
    errors: list[str] = []
    for path in sorted(root.glob("*.y*ml")):
        errors += pin_problems(str(path), path.read_text(encoding="utf-8"))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
