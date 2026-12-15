# Copyright (C) 2026 Kevin J. Rice
"""Check the executable Python example and the complete public API table."""

import re
import subprocess
import sys
from pathlib import Path

import pyrmathdynamics as dynamics

from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Extract the nonempty text block immediately after the example marker."""
    marker = f"<!-- expected output of {example} -->"
    match = re.search(re.escape(marker) + r"\s*```text\n([^`]+)```", document)
    if match is None:
        message = f"Missing nonempty output block for {example}"
        raise AssertionError(message)
    require(match.group(1).strip(), f"Empty output block for {example}")
    return match.group(1)


def test_example_matches_python_and_c_docs() -> None:
    """Given the example, when run, then stdout equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    require(result.stdout == expected, f"Example output differs: {result.stdout!r}")
    require(not result.stderr, f"Unexpected stderr: {result.stderr}")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    require(
        expected == expected_output(c_document, "capi/examples/example.c"),
        "C block differs",
    )


def test_document_sections_and_public_api() -> None:
    """Given the document, when inspected, then sections and every export exist."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for heading in (
        "Status",
        "Why ctypes",
        "Setup",
        "API",
        "Threads",
        "Equal bits",
        "Example",
    ):
        require(f"## {heading}\n" in document, f"Missing section: {heading}")
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = {
        name
        for line in api.splitlines()
        if line.startswith("| ")
        for name in re.findall(r"`([^`]+)`", line.split("|", 2)[1])
    }
    exports = set(vars(dynamics)["__all__"])
    require(exports == names, f"API table differs: {exports ^ names}")
