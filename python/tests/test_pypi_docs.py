# Copyright (C) 2026 Kevin J. Rice
"""Check the documents that the package page links: install, wheels and Python notes.

Plain pytest (this project has no pytest-bdd). Each test states its Given / When / Then.
"""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-dynamics/blob/main/"
PAGES = {
    "Install": "docs/python-install.md",
    "Wheels": "docs/python-wheels.md",
    "Python notes": "docs/python-notes.md",
}


def read(name: str) -> str:
    """Return the text of a repository file."""
    return (ROOT / name).read_text(encoding="utf-8")


@pytest.mark.parametrize("name", PAGES.values())
def test_page(name: str) -> None:
    """Given a page, when read, then it has a title, good relative links and no repository text."""
    text = read(name)
    require(text.startswith("# "), f"{name}: no title")
    for link in re.findall(r"\]\(\s*([^)\s]+)", text):
        target = link.split("#")[0]
        if target and "://" not in target:
            require((ROOT / name).parent.joinpath(target).is_file(), f"{name}: broken {link}")
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(word not in text, f"{name}: forbidden text {word}")


def test_install_page() -> None:
    """Given the install page, when read, then it has the commands that a user needs."""
    text = read(PAGES["Install"])
    for part in (
        "pip install pyrmathdynamics",
        "Python 3.11",
        "bin/activate",
        "Activate.ps1",
        "RICEMATH_DYNAMICS_LIB",
        "LibraryNotFoundError",
    ):
        require(part in text, f"Missing: {part}")
    build = re.search(r"\(cd python && (maturin build [^)]*)\)", read("tools/gate.sh"))
    require(build is not None and build.group(1) in text, "Not the build command of the gate")


def test_wheels_page() -> None:
    """Given wheels.yml, when the wheels page is read, then its table has each built platform."""
    workflow = read(".github/workflows/wheels.yml")
    targets = re.findall(r"^\s+target: ([a-z0-9_]+-[a-z0-9_-]+)$", workflow, re.MULTILINE)
    tags = {
        "x86_64-unknown-linux-gnu": "manylinux_2_28_x86_64",
        "aarch64-unknown-linux-gnu": "manylinux_2_28_aarch64",
        "x86_64-apple-darwin": "macosx_11_0_x86_64",
        "aarch64-apple-darwin": "macosx_11_0_arm64",
        "x86_64-pc-windows-msvc": "win_amd64",
    }
    require(sorted(targets) == sorted(tags), f"Workflow targets differ: {targets}")
    rows = re.findall(r"^\|.*`cp311-abi3` \|$", read(PAGES["Wheels"]), re.MULTILINE)
    require(len(rows) == len(tags), f"Table rows differ: {rows}")
    for tag in tags.values():
        require(any(f"`{tag}`" in row for row in rows), f"Missing wheel: {tag}")


def test_links_to_the_pages() -> None:
    """Given pyproject.toml and the README, when read, then both link the three pages."""
    urls = tomllib.loads(read("python/pyproject.toml"))["project"]["urls"]
    expected = dict(PAGES)
    if (ROOT / "CHANGELOG.md").is_file():
        expected["Changelog"] = "CHANGELOG.md"
    for key, name in expected.items():
        require(urls.get(key) == BASE + name, f"Wrong link {key}: {urls.get(key)}")
    readme = read("python/README.md")
    for name in PAGES.values():
        require(f"]({BASE}{name})" in readme, f"README does not link {name}")


@pytest.mark.parametrize("name", [PAGES["Install"], PAGES["Python notes"]])
def test_python_blocks_run(name: str) -> None:
    """Given a page, when each of its Python blocks runs, then no error occurs."""
    blocks = re.findall(r"^```python\n(.*?)^```$", read(name), re.MULTILINE | re.DOTALL)
    require(blocks, f"{name}: no Python block")
    for block in blocks:
        if block.startswith("# not run\n"):
            continue
        result = subprocess.run(
            [sys.executable, "-"],
            input=block,
            check=False,
            capture_output=True,
            text=True,
            timeout=20,
        )
        require(result.returncode == 0, f"{name}: {block}\n{result.stderr}")
