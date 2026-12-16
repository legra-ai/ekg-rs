"""Dependabot merges must use the dedicated App without release authority."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


class DependabotPolicyTests(unittest.TestCase):
    def test_use_default_labels_for_both_ecosystems(self):
        root = Path(__file__).resolve().parents[1]
        config = (root / ".github/dependabot.yml").read_text()
        # Custom labels replace Dependabot's defaults and must already exist.
        self.assertNotRegex(config, r"(?m)^\s*labels\s*:")

    def test_formatter_pin_matches_local_hooks(self):
        root = Path(__file__).resolve().parents[1]
        workflow = (root / ".github/workflows/ci.yml").read_text()
        formatter = workflow.split("  fmt:", 1)[1].split("  clippy:", 1)[0]
        self.assertIn("nightly-2026-10-16", formatter)
        self.assertIn("nightly-2026-10-16", (root / ".githooks/pre-commit").read_text())

    def test_dedicated_merge_identity(self):
        root = Path(__file__).resolve().parents[1]
        path = root / ".github/workflows/dependabot-merge.yml"
        self.assertTrue(path.exists(), "A trusted completed-CI handler is required")
        workflow = path.read_text()
        self.assertNotIn("secrets.RELEASE_WRITER_APP_", workflow)
        self.assertIn("app-id: ${{ secrets.RELEASE_MERGER_APP_ID }}", workflow)
        self.assertIn("private-key: ${{ secrets.RELEASE_MERGER_APP_KEY }}", workflow)
        action = workflow.split("merge-tested-dependabot@", 1)[1]
        self.assertIn("app-id: ${{ secrets.RELEASE_MERGER_APP_ID }}", action)
        self.assertIn("workflow_run:", workflow)
        self.assertNotIn("pull_request_target:", workflow)


class CommitMessageTests(unittest.TestCase):
    def test_scoped_breaking_commit_requires_a_footer(self):
        root = Path(__file__).resolve().parents[1]
        hook = root / ".githooks/commit-msg"
        heading = "fix(build)!: update the supported compiler"
        cases = (
            (heading + "\n\nBREAKING CHANGE: Rust 1.95 is required.\n", True),
            (heading + "\n", False),
            ("fix!: unscoped update\n\nBREAKING CHANGE: Rust 1.95 is required.\n", False),
        )
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory)
            subprocess.run(["git", "init", "--quiet"], cwd=fixture, check=True)
            subprocess.run(
                ["git", "config", "user.name", "Commit Policy Test"], cwd=fixture, check=True
            )
            subprocess.run(
                ["git", "config", "user.email", "policy-test@example.invalid"],
                cwd=fixture,
                check=True,
            )
            shutil.copyfile(root / "cog.toml", fixture / "cog.toml")
            message = fixture / "message"
            for content, allowed in cases:
                with self.subTest(content=content):
                    message.write_text(content)
                    result = subprocess.run(
                        [str(hook), str(message)], cwd=fixture, capture_output=True, text=True
                    )
                    self.assertEqual(result.returncode == 0, allowed, result.stderr)


if __name__ == "__main__":
    unittest.main()
