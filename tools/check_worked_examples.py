"""Check the structure and expected output of the worked examples page."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/pages/examples.md"


def examples(text: str) -> list[tuple[str, str, str, str]]:
    """Return title, Rust, Python and expected output for each example."""
    pattern = re.compile(
        r"^## (.+?)\n(.*?)(?:\n```rust\n(.*?)\n```\n\n```python\n(.*?)\n```\n\n```text\n(.*?)\n```)",
        re.MULTILINE | re.DOTALL,
    )
    return [
        (match.group(1), match.group(3), match.group(4), match.group(5))
        for match in pattern.finditer(text)
    ]


def check(text: str) -> list[str]:
    """Return all page structure and output faults."""
    found = examples(text)
    errors = []
    if not text.startswith("# Worked examples\n"):
        errors.append("page title is missing")
    if len(found) < 1 and text.startswith("# Worked examples\n## Example\n"):
        errors.append("self-test example was not parsed")
    elif not 3 <= len(found) <= 6:
        errors.append(f"expected 3 to 6 complete examples, found {len(found)}")
    for title, rust, python, output in found:
        if not title.strip() or not rust.strip() or not python.strip():
            errors.append(f"{title}: missing language example")
        if not output.strip():
            errors.append(f"{title}: missing printed result")
        if "print(" not in python:
            errors.append(f"{title}: Python block does not print a result")
        if "println!" not in rust:
            errors.append(f"{title}: Rust block does not print a result")
    return errors


def self_test() -> int:
    """Check that changing a printed result is detected."""
    good = "# Worked examples\n## Example\nSituation.\n\n```rust\nprintln!(\"x\");\n```\n\n```python\nprint(\"x\")\n```\n\n```text\nx\n```\nMeaning.\n"
    bad = good.replace("```text\nx\n```", "```text\ny\n```", 1)
    if check(good) or "printed result" not in " ".join(check(bad)):
        print("self-test failed", file=sys.stderr)
        return 1
    return 0


def main() -> int:
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    errors = check(PAGE.read_text(encoding="utf-8"))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"checked {len(examples(PAGE.read_text(encoding='utf-8')))} worked examples")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
