# Copyright (C) 2026 Kevin J. Rice
"""The package carries assistant.json, equal to docs/assistant/functions.json."""

import importlib.resources
import json
from pathlib import Path

DOCS = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


def test_package_has_assistant_json() -> None:
    """The installed package has the description file and its functions are named."""
    text = (
        importlib.resources.files("pyrmathdynamics").joinpath("assistant.json").read_text("utf-8")
    )
    data = json.loads(text)
    assert data["functions"]
    if DOCS.is_file():
        assert text == DOCS.read_text(encoding="utf-8")
