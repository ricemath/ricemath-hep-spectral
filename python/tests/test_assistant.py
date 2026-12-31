"""Acceptance checks for assistant data in the installed wheel."""

import importlib.resources
import json
import unittest
from pathlib import Path

import pyrmathhepspectral

ROOT = Path(__file__).resolve().parents[2]


class AssistantTests(unittest.TestCase):
    """Given an installed wheel, its assistant data matches the documentation."""

    def test_installed_catalog(self) -> None:
        """Given the wheel, when its resource opens, then the catalog is identical."""
        content = (
            importlib.resources.files(pyrmathhepspectral)
            .joinpath("assistant.json")
            .read_bytes()
        )
        assert content == (ROOT / "docs/assistant/functions.json").read_bytes()
        assert json.loads(content)["library"] == "pyrmathhepspectral"
