"""Tests of tools/bibliography.py on a small sample tree (standard library only).

Run: python3 -I tests/bibliography/test_bibliography.py
Each test builds a sample, runs `--write`, makes one fault, and checks that `--check` fails with
the name of the fault.
"""

import contextlib
import importlib.util
import io
import sys
import tempfile
from pathlib import Path
from types import SimpleNamespace

TOOL = Path(__file__).resolve().parent.parent.parent / "tools" / "bibliography.py"

SRC = """/// Alpha.
pub fn alpha() {}

/// Beta.
pub fn beta() {}

pub fn alpha_u() {}
"""
WORKS = """[book1]
kind = "book"
authors = ["Smith, A."]
title = "A Book"
year = "1990"
checked = "no"

[paper2]
kind = "paper"
authors = ["Jones, B."]
title = "A Paper"
year = "2001"
checked = "no"
"""
FUNCS = """["alpha"]
kind = "published"
method = "docs/methods/m.md#alpha"
refs = [{ work = "book1", locator = "chapter 2", read = "direct", role = "formula" }]

["alpha_u"]
kind = "same-as"
of = "alpha"

["beta"]
kind = "published"
method = "docs/methods/m.md#beta"
refs = [{ work = "book1", locator = "missing", read = "none", role = "formula" }]
"""
METHODS = "# m\n\n## alpha\n\nWhat alpha does.\n\n## beta\n\nWhat beta does.\n"
FUNCTIONS_TOML = "docs/bibliography/functions.toml"


def run(root: Path, flag: str) -> SimpleNamespace:
    """Run the tool on a sample tree; return the exit code and the error text."""
    spec = importlib.util.spec_from_file_location("bibliography", TOOL)
    assert spec is not None
    assert spec.loader is not None
    tool = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tool)
    err = io.StringIO()
    out = io.StringIO()
    with contextlib.redirect_stderr(err), contextlib.redirect_stdout(out):
        code = tool.main(["--root", str(root), flag])
    return SimpleNamespace(returncode=code, stdout=out.getvalue(), stderr=err.getvalue())


def put(root: Path, rel: str, text: str) -> None:
    """Write one sample file."""
    p = root / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(text, encoding="utf-8")


def edit(root: Path, rel: str, old: str, new: str) -> None:
    """Replace text in one sample file; the old text must exist."""
    p = root / rel
    text = p.read_text(encoding="utf-8")
    assert old in text
    p.write_text(text.replace(old, new), encoding="utf-8")


def sample(tmp: str) -> Path:
    """Build the sample tree and write its generated files."""
    root = Path(tmp)
    put(root, "src/a.rs", SRC)
    put(root, "docs/bibliography/works.toml", WORKS)
    put(root, FUNCTIONS_TOML, FUNCS)
    put(root, "docs/methods/m.md", METHODS)
    put(root, "docs/missing-citations.txt", "beta\tnot read\n")
    put(root, "docs/bibliography/first-gaps.txt", "beta\nalpha\nalpha_u\n")
    assert run(root, "--write").returncode == 0
    return root


def fails(root: Path, *words: str) -> None:
    """Check that `--check` fails and prints each word."""
    r = run(root, "--check")
    assert r.returncode != 0, r.stdout + r.stderr
    for w in words:
        assert w in r.stderr, (w, r.stderr)


def test_sample_passes(root: Path) -> None:
    """Given a good sample, when the check runs, then it passes."""
    r = run(root, "--check")
    assert r.returncode == 0, r.stderr


def test_new_function_without_entry_fails(root: Path) -> None:
    """Given a new public function with no entry, the check fails and names it."""
    edit(root, "src/a.rs", "pub fn beta() {}", "pub fn beta() {}\npub fn gamma() {}")
    fails(root, "gamma", "no entry")


def test_incomplete_function_must_be_in_gap_list(root: Path) -> None:
    """Given a read none function that is not in the gap list, the check fails."""
    put(root, "docs/missing-citations.txt", "")
    fails(root, "beta", "not complete")


def test_gap_name_not_in_first_gaps_fails(root: Path) -> None:
    """Given a gap name that is not in first-gaps.txt, the check fails."""
    put(root, "docs/bibliography/first-gaps.txt", "alpha\nalpha_u\n")
    fails(root, "beta", "first-gaps.txt")


def test_complete_function_in_gap_list_fails(root: Path) -> None:
    """Given a complete function in the gap list, the check fails."""
    put(root, "docs/missing-citations.txt", "beta\tx\nalpha\tx\n")
    fails(root, "alpha", "complete but in")


def test_gap_name_missing_in_src_fails(root: Path) -> None:
    """Given a gap name that is not in src/, the check fails."""
    put(root, "docs/missing-citations.txt", "beta\tx\ndelta\tx\n")
    fails(root, "delta", "does not exist")


def test_entry_name_missing_in_src_fails(root: Path) -> None:
    """Given an entry for a name that is not in src/, the check fails."""
    edit(root, FUNCTIONS_TOML, '["beta"]', '["epsilon"]')
    fails(root, "epsilon")


def test_ref_names_unknown_work_fails(root: Path) -> None:
    """Given a ref to a work that is not in works.toml, the check fails."""
    edit(
        root,
        FUNCTIONS_TOML,
        'work = "book1", locator = "chapter 2"',
        'work = "nobody", locator = "x"',
    )
    fails(root, "nobody")


def test_via_without_work_fails(root: Path) -> None:
    """Given read via with no via key, the check fails."""
    edit(root, FUNCTIONS_TOML, 'read = "direct"', 'read = "via"')
    fails(root, "alpha", "via")


def test_method_heading_missing_fails(root: Path) -> None:
    """Given a method heading that is missing, the check fails."""
    edit(root, "docs/methods/m.md", "## beta", "## other")
    fails(root, "beta", "method heading missing")


def test_direct_ref_without_locator_fails(root: Path) -> None:
    """Given a direct ref with locator missing, the check fails."""
    edit(root, FUNCTIONS_TOML, 'locator = "chapter 2"', 'locator = "missing"')
    fails(root, "alpha", "locator")


def test_generated_file_differs_fails(root: Path) -> None:
    """Given a generated file that was edited by hand, the check fails."""
    edit(root, "src/a.rs", "/// - Method", "/// - Edited method")
    fails(root, "src/a.rs", "--write")


def test_check_writes_made_files_without_comparing(root: Path) -> None:
    """Given an edited made file, the check writes it again and passes."""
    (root / "docs/pages/bibliography.md").write_text("old\n", encoding="utf-8")
    assert run(root, "--check").returncode == 0
    assert "# Bibliography" in (root / "docs/pages/bibliography.md").read_text(encoding="utf-8")


def test_spec_read_stronger_than_register_fails(root: Path) -> None:
    """Given a spec read that says more than the register, the check fails."""
    put(root, "spec/a.yaml", 'c:\n  - source: "Jones"\n    work: paper2\n    read: direct\n')
    fails(root, "paper2")


def main() -> int:
    """Run every test on a fresh sample."""
    tests = [v for k, v in sorted(globals().items()) if k.startswith("test_") and callable(v)]
    for t in tests:
        with tempfile.TemporaryDirectory() as tmp:
            t(sample(tmp))
        print(f"ok {t.__name__}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
