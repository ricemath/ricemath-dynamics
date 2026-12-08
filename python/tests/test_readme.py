# Copyright (C) 2026 Kevin J. Rice
"""Check the package page: python/README.md and its entry in python/pyproject.toml."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

from .test_replay import require

PACKAGE = Path(__file__).resolve().parents[1]
DESCRIPTION_LIMIT = 120
README = (PACKAGE / "README.md").read_text(encoding="utf-8")


def test_example_prints_the_documented_output() -> None:
    """Given the README, when its first Python block runs, then stdout equals the next block."""
    match = re.search(
        r"^```python\n(.*?)^```$.*?^```text\n(.*?)^```$",
        README,
        re.MULTILINE | re.DOTALL,
    )
    if match is None:
        message = "README.md needs a python block and then a text block"
        raise AssertionError(message)
    code, expected = match.groups()
    result = subprocess.run(
        [sys.executable, "-"],
        input=code,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    require(result.stdout == expected, f"Example output differs: {result.stdout!r}")


def test_sections_are_in_order() -> None:
    """Given the README, when read, then it has the title, the sections and the pip command."""
    require(README.startswith("# pyrmathdynamics\n"), "Wrong first line")
    require("\npip install pyrmathdynamics\n" in README, "Missing pip command")
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    wanted = [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    require(headings == wanted, f"Sections differ: {headings}")


def test_project_metadata() -> None:
    """Given pyproject.toml, when read, then it names the README and the project links."""
    with (PACKAGE / "pyproject.toml").open("rb") as file:
        project = tomllib.load(file)["project"]
    require(project["readme"] == "README.md", f"Wrong readme: {project['readme']!r}")
    require(len(project["description"]) <= DESCRIPTION_LIMIT, "Description is too long")
    keys = {"Homepage", "Documentation", "Repository", "Issues"}
    require(keys <= project["urls"].keys(), f"Missing links: {keys - project['urls'].keys()}")


def test_text_is_fit_for_the_package_page() -> None:
    """Given the README, when read, then links are absolute and no repository text occurs."""
    links = re.findall(r"\]\(\s*([^)\s]+)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    require(links, "No link found")
    require(all(link.startswith("https://") for link in links), f"Relative link: {links}")
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(word not in README, f"Forbidden text: {word}")
