"""Check that the text a user reads has no work-planning words.

Reads the user-facing text (README, CHANGELOG, docs pages, the citation fields of
spec/, and the doc comments of src/). Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "DYN-" followed by at least three more words in capitals joined by "-";
  - "Row " or "task " before a word in capitals that starts with "DYN-".

Not read: cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/,
docs/sources/. Names such as RM-...-OK are real COBOL names there.
The key "row:" of a spec file is not read: no page shows it.

Usage:
  python3 -I tools/check_user_text.py            check the repository
  python3 -I tools/check_user_text.py --self-test
"""
import re
import sys
from collections.abc import Iterable, Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry: path relative to the root, and why.
WORK_NOTES = {
    "docs/sverif/expansion.md": "work note of the verification plan; no page links to it",
    "docs/sverif/dod.md": "work note of the verification plan; no page links to it",
}

SPEC_FIELDS = ("source", "via", "read", "locator", "note")

PLAN_ROW_RE = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME_RE = re.compile(r"\bDYN(?:-[A-Z0-9]+){3,}\b")
TASK_PREFIX_RE = re.compile(r"\b(?:Row|task) DYN-[A-Z0-9-]*")

RULES = (
    (PLAN_ROW_RE, "plan row"),
    (TASK_NAME_RE, "task name"),
    (TASK_PREFIX_RE, "task name after Row or task"),
)


def problems_in_line(text: str) -> list[tuple[str, str]]:
    """Return a list of (message, matched text) for one line of user-facing text."""
    return [
        (label, m.group(0))
        for rx, label in RULES
        for m in rx.finditer(text)
    ]


def markdown_lines(lines: list[str]) -> Iterator[tuple[int, str]]:
    """Yield (number, text) for lines outside fenced code blocks."""
    fenced = False
    for n, text in enumerate(lines, 1):
        if text.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield n, text


def spec_lines(lines: list[str]) -> Iterator[tuple[int, str]]:
    """Yield (number, text) for the citation fields of a spec file."""
    field_rx = re.compile(r"^\s*(?:-\s+)?(" + "|".join(SPEC_FIELDS) + r"):\s*(.*)$")
    for n, text in enumerate(lines, 1):
        m = field_rx.match(text)
        if m:
            yield n, m.group(2)


def source_comment_lines(lines: list[str]) -> Iterator[tuple[int, str]]:
    """Yield (number, text) for doc comments of Rust source."""
    for n, text in enumerate(lines, 1):
        s = text.strip()
        if s.startswith(("///", "//!")):
            yield n, s[3:]


def _md_files(root: Path) -> list[Path]:
    """Return the Markdown files the check reads, in a fixed order."""
    out = [root / name for name in ("README.md", "CHANGELOG.md") if (root / name).is_file()]
    out += [p for p in sorted(root.glob("*/README.md")) if p.parent.name not in ("cobol", "docs")]
    out += sorted(root.glob("docs/*.md"))
    for sub in ("docs/pages", "docs/guide", "docs/validation"):
        d = root / sub
        if d.is_dir():
            out += sorted(d.rglob("*.md"))
    return out


def user_files(root: Path) -> list[tuple[Path, str]]:
    """Return (path, kind) pairs for every file the check reads."""
    out = [(p, "md") for p in _md_files(root)]
    out += [(p, "spec") for p in sorted(root.glob("spec/*.yaml"))]
    # Generated forms inherit the text of their plain function.
    out += [(p, "rust") for p in sorted(root.glob("src/**/*.rs"))
            if "generated" not in p.relative_to(root / "src").parts[:-1]]
    return out


def check_files(root: Path) -> list[str]:
    """Return a list of problem strings, one per finding, with file and line."""
    problems = []
    for path, kind in user_files(root):
        rel = path.relative_to(root).as_posix()
        if rel in WORK_NOTES:
            continue
        lines = path.read_text(encoding="utf-8").splitlines()
        if kind == "md":
            pairs = markdown_lines(lines)
        elif kind == "spec":
            pairs = spec_lines(lines)
        else:
            pairs = source_comment_lines(lines)
        for n, text in pairs:
            for label, matched in problems_in_line(text):
                problems.append(f"{rel}:{n}: {label}: {matched!r}")
    return problems


def self_test() -> int:
    """Check that the rules fail on bad text and pass on a COBOL name."""
    cases = [
        ("see the plan row for this", True),
        ("the plan rows of the table", True),
        ("the task DYN-USER-PAGES-HAVE-NO-INTERNAL-TEXT is done", True),
        ("Row DYN-ABC-DEF-GHI is listed", True),
        ("see DYN-AB-CD", False),
        ("see task DYN-AB-CD", True),
        ("RM-OK-COBOL-NAME-OK is a COBOL name", False),
        ("the source was not read", False),
    ]
    failed = []
    for text, want_fail in cases:
        got_fail = bool(problems_in_line(text))
        if got_fail != want_fail:
            failed.append(text)
    if failed:
        for text in failed:
            print(f"check_user_text: self-test failed on {text!r}", file=sys.stderr)
        return 1
    print("check_user_text: self-test ok")
    return 0


def main(argv: Iterable[str]) -> int:
    """Run the self-test or the check and return the exit code."""
    if "--self-test" in argv:
        return self_test()
    problems = check_files(ROOT)
    for p in problems:
        print(p, file=sys.stderr)
    if problems:
        print(f"check_user_text: {len(problems)} problem(s)", file=sys.stderr)
        return 1
    print("check_user_text: user text ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
