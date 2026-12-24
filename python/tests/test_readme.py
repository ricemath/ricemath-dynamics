# Copyright (C) 2026 Kevin J. Rice
"""Check the package page: python/README.md and its entry in python/pyproject.toml."""

import ast
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

from .test_replay import require

PACKAGE = Path(__file__).resolve().parents[1]
DESCRIPTION_LIMIT = 120
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
MIN_EXAMPLES = 40
MIN_FUNCTIONS = 38
MIN_KEYWORDS = 5
BODY = r"((?:(?!```).*\n)*)"
EXAMPLE = re.compile(rf"^```python\n{BODY}```\n\n```text\n{BODY}```$", re.MULTILINE)
STUB = (PACKAGE / "pyrmathdynamics" / "__init__.pyi").read_text(encoding="utf-8")


def run_example(code: str) -> str:
    """Run one example block in a new interpreter and return its stdout."""
    env = os.environ | {"PYTHONPATH": str(PACKAGE)}
    result = subprocess.run(
        [sys.executable, "-"],
        input=code,
        check=True,
        capture_output=True,
        text=True,
        timeout=20,
        env=env,
    )
    return result.stdout


def test_every_example_prints_the_documented_output() -> None:
    """Given the README, when each python block runs, then stdout equals the text block after it."""
    examples = EXAMPLE.findall(README)
    require(len(examples) >= MIN_EXAMPLES, f"Too few examples: {len(examples)}")
    for code, expected in examples:
        output = run_example(code)
        require(output == expected, f"Example output differs: {output!r} for {code!r}")


def test_sections_are_in_order() -> None:
    """Given the README, when read, then it has the title, the sections and the pip command."""
    require(README.startswith("# pyrmathdynamics\n"), "Wrong first line")
    require("\npip install pyrmathdynamics\n" in README, "Missing pip command")
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    wanted = [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Numbers with an uncertainty",
        "Help",
    ]
    require(headings == wanted, f"Sections differ: {headings}")
    require(
        README.rstrip().endswith("<!-- user-page -->"),
        "The page ends with the page marker",
    )


def test_each_public_function_has_a_full_section() -> None:
    """Given the stubs, when compared with the README, then each function has all its parts."""
    tree = ast.parse(STUB)
    names = [n.name for n in tree.body if isinstance(n, ast.FunctionDef)]
    require(len(names) >= MIN_FUNCTIONS, f"Too few functions: {len(names)}")
    parts = (
        "In plain words:",
        "Call:",
        "Inputs:",
        "Result:",
        "Errors:",
        "Method:",
        "Example:",
    )
    for name in names:
        match = re.search(rf"^### `{name}`\n(.*?)(?=^### |^## )", README, re.MULTILINE | re.DOTALL)
        require(match is not None, f"No section for {name}")
        section = match.group(1) if match else ""
        for part in parts:
            require(f"**{part}**" in section, f"{name}: missing {part}")
        require(f"`{name}(" in section, f"{name}: missing signature")
        require(f"](#{name})" in README, f"{name}: missing index link")


def test_project_metadata() -> None:
    """Given pyproject.toml, when read, then it names the README, the links and the keywords."""
    with (PACKAGE / "pyproject.toml").open("rb") as file:
        project = tomllib.load(file)["project"]
    require(project["readme"] == "README.md", f"Wrong readme: {project['readme']!r}")
    require(len(project["description"]) <= DESCRIPTION_LIMIT, "Description is too long")
    keys = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"}
    require(
        keys <= project["urls"].keys(),
        f"Missing links: {keys - project['urls'].keys()}",
    )
    require(len(project["keywords"]) >= MIN_KEYWORDS, "Too few keywords")
    require(
        not any(c.startswith("License ::") for c in project["classifiers"]),
        "A licence classifier occurs with a licence expression",
    )


def test_text_is_fit_for_the_package_page() -> None:
    """Given the README, when read, then links are absolute and no repository text occurs."""
    links = re.findall(r"\]\(\s*([^)\s]+)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    require(links, "No link found")
    require(
        all(link.startswith(("https://", "#")) for link in links),
        f"Relative link: {[x for x in links if not x.startswith(('https://', '#'))]}",
    )
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        require(word not in README, f"Forbidden text: {word}")
