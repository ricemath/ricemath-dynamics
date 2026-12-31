"""Check that no page for users says that a package is absent from a registry.

A page says the package is absent when a line has both a registry name (NuGet, Maven Central,
npm, CPAN, PyPI, crates.io) and one of the phrases "not on", "not yet on" or "not in" (also
with "isn't"). Such a text is untrue once the package is published, and a published page
keeps it. The install text states the install command with the version, then the build steps.

Read: README.md, docs/ (not its planning, sources and run folders) and the README.md of each
language folder. Code blocks are not read. Standard library only.

Usage:
  python3 -I tools/check_install_text.py            check the repository
  python3 -I tools/check_install_text.py --self-test
"""
import re
import sys
import tempfile
from pathlib import Path

REGISTRY = re.compile(r"NuGet|Maven Central|\bnpm\b|\bCPAN\b|PyPI|crates\.io", re.IGNORECASE)
ABSENT = re.compile(r"\b(?:not|isn't|is not)\s+(?:yet\s+)?(?:on|in)\b", re.IGNORECASE)
SKIP_DIRS = {"planning", "expansion", "sources", "sverif", "worker-notes", "run"}


def user_pages(root: Path) -> list[Path]:
    """Return the pages that users read."""
    found = [root / "README.md"]
    found += sorted(p for p in (root / "docs").rglob("*.md")
                    if not SKIP_DIRS & set(p.relative_to(root / "docs").parts))
    found += sorted(p for p in root.glob("*/README.md")
                    if p.parent.name not in {"target", "vendor"})
    return [p for p in found if p.is_file()]


def faults_in(rel: str, text: str) -> list[str]:
    """Return one fault per line that says a package is absent from a registry."""
    out, fenced = [], False
    for n, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if fenced:
            continue
        if REGISTRY.search(line) and ABSENT.search(line):
            out.append(f"{rel}:{n}: says a package is absent from a registry; "
                       "give the install command instead")
    return out


def run(root: Path) -> list[str]:
    """Check the user pages of the repository."""
    out: list[str] = []
    for page in user_pages(root):
        out += faults_in(page.relative_to(root).as_posix(), page.read_text(encoding="utf-8"))
    return out


def self_test() -> int:
    """Check that the check fails on the old sentence and passes on the install command."""
    bad = "The package is not on NuGet yet. Build it from the source:\n"
    good = "Install with `dotnet add package RiceMath.Dynamics --version 0.1.2`.\n"
    bad_found = faults_in("csharp/README.md", bad)
    if not bad_found or "csharp/README.md:1" not in bad_found[0]:
        print("check_install_text: self-test: the old sentence is not found")
        return 1
    if faults_in("csharp/README.md", good):
        print("check_install_text: self-test: the install command is wrongly found")
        return 1
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "csharp").mkdir()
        (root / "csharp" / "README.md").write_text(bad, encoding="utf-8")
        found = run(root)
        if len(found) != 1 or "csharp/README.md" not in found[0]:
            print("check_install_text: self-test: run does not name the page")
            return 1
    print("check_install_text: self-test ok")
    return 0


if __name__ == "__main__":
    # Driver inline (not a def main): the same driver body as check_pages.py must not be copied.
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    _errors = run(Path(__file__).resolve().parent.parent)
    for _e in _errors:
        print(f"check_install_text: {_e}")
    _summary = "ok" if not _errors else f"{len(_errors)} fault(s)"
    print(f"check_install_text: {_summary}")
    sys.exit(1 if _errors else 0)
