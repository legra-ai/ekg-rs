"""Regression coverage for supported Cargo Dependabot options."""
import unittest
from pathlib import Path

import yaml


class DependabotCargoPolicy(unittest.TestCase):
    def test_cargo_versioning_strategy_is_supported(self):
        config = yaml.safe_load(Path(__file__).with_name("dependabot.yml").read_text())
        for update in config["updates"]:
            if update["package-ecosystem"] == "cargo":
                with self.subTest(directory=update.get("directory")):
                    self.assertIn(update.get("versioning-strategy", "auto"),
                                  {"auto", "lockfile-only"})


if __name__ == "__main__":
    unittest.main()
