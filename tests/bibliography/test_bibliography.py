"""Tests of tools/bibliography.py on a small sample tree (standard library only).

Run: python3 -I tests/bibliography/test_bibliography.py
Each test builds a sample, runs `--write`, makes one fault, and checks that `--check` fails with the
name of the fault.
"""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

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


def run(root, flag):
    return subprocess.run(
        [sys.executable, "-I", str(TOOL), "--root", str(root), flag],
        capture_output=True,
        text=True,
        check=False,
    )


class Sample(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.put("src/a.rs", SRC)
        self.put("docs/bibliography/works.toml", WORKS)
        self.put("docs/bibliography/functions.toml", FUNCS)
        self.put("docs/methods/m.md", METHODS)
        self.put("docs/missing-citations.txt", "beta\tnot read\n")
        self.put("docs/bibliography/first-gaps.txt", "beta\nalpha\nalpha_u\n")
        self.assertEqual(run(self.root, "--write").returncode, 0)

    def tearDown(self):
        self.tmp.cleanup()

    def put(self, rel, text):
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")

    def edit(self, rel, old, new):
        p = self.root / rel
        text = p.read_text(encoding="utf-8")
        self.assertIn(old, text)
        p.write_text(text.replace(old, new), encoding="utf-8")

    def fails(self, *words):
        r = run(self.root, "--check")
        self.assertNotEqual(r.returncode, 0, r.stdout + r.stderr)
        for w in words:
            self.assertIn(w, r.stderr)

    def test_sample_passes(self):
        r = run(self.root, "--check")
        self.assertEqual(r.returncode, 0, r.stderr)

    def test_new_function_without_entry_fails(self):
        self.edit("src/a.rs", "pub fn beta() {}", "pub fn beta() {}\npub fn gamma() {}")
        self.fails("gamma", "no entry")

    def test_incomplete_function_must_be_in_gap_list(self):
        self.put("docs/missing-citations.txt", "")
        self.fails("beta", "not complete")

    def test_gap_name_not_in_first_gaps_fails(self):
        self.put("docs/bibliography/first-gaps.txt", "alpha\nalpha_u\n")
        self.fails("beta", "first-gaps.txt")

    def test_complete_function_in_gap_list_fails(self):
        self.put("docs/missing-citations.txt", "beta\tx\nalpha\tx\n")
        self.fails("alpha", "complete but in")

    def test_gap_name_missing_in_src_fails(self):
        self.put("docs/missing-citations.txt", "beta\tx\ndelta\tx\n")
        self.fails("delta", "does not exist")

    def test_entry_name_missing_in_src_fails(self):
        self.edit("docs/bibliography/functions.toml", '["beta"]', '["epsilon"]')
        self.fails("epsilon")

    def test_ref_names_unknown_work_fails(self):
        self.edit(
            "docs/bibliography/functions.toml",
            'work = "book1", locator = "chapter 2"',
            'work = "nobody", locator = "chapter 2"',
        )
        self.fails("nobody")

    def test_via_without_work_fails(self):
        self.edit("docs/bibliography/functions.toml", 'read = "direct"', 'read = "via"')
        self.fails("alpha", "via")

    def test_method_heading_missing_fails(self):
        self.edit("docs/methods/m.md", "## beta", "## other")
        self.fails("beta", "method heading missing")

    def test_direct_ref_without_locator_fails(self):
        self.edit(
            "docs/bibliography/functions.toml", 'locator = "chapter 2"', 'locator = "missing"'
        )
        self.fails("alpha", "locator")

    def test_generated_file_differs_fails(self):
        self.edit("src/a.rs", "/// - Method", "/// - Edited method")
        self.fails("src/a.rs", "--write")

    def test_spec_read_stronger_than_register_fails(self):
        self.put(
            "spec/a.yaml", 'citations:\n  - source: "Jones"\n    work: paper2\n    read: direct\n'
        )
        self.fails("paper2")


if __name__ == "__main__":
    unittest.main()
