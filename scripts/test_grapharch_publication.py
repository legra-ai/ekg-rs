"""Keep the Pages caller on the reviewed shared publication contract."""

from pathlib import Path
import re
import unittest


ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github/workflows/grapharch.yml"
SHARED = "EKGF/grapharch/.github/workflows/publish-repository-pages.yml"
REFERENCE = re.compile(
    r"^    uses: " + re.escape(SHARED) + r"@latest(?:[ \t]+#[^\n]*)?[ \t]*$",
    re.MULTILINE,
)


def job(text, name):
    match = re.search(r"^  " + re.escape(name) + r":\n(.*?)(?=^  [\w-]+:|\Z)", text, re.M | re.S)
    if match is None:
        raise AssertionError(f"missing {name} job")
    return match.group(1)


class GraphArchPublicationTest(unittest.TestCase):
    def setUp(self):
        self.workflow = WORKFLOW.read_text(encoding="utf-8")

    def test_reviewed_shared_workflow_owns_publication(self):
        documentation = job(self.workflow, "documentation")
        self.assertRegex(documentation, REFERENCE)
        self.assertRegex(documentation, r"(?m)^      deploy: true$")
        self.assertRegex(documentation, r"(?m)^      source: \"\.\"$")
        self.assertNotRegex(documentation, r"(?m)^    (?:runs-on|steps):")
        self.assertNotIn("actions/deploy-pages@", self.workflow)
        self.assertNotIn("actions/upload-pages-artifact@", self.workflow)
        self.assertNotIn("actions/upload-artifact@", self.workflow)

    def test_only_latest_publisher_is_accepted(self):
        latest = "    uses: " + SHARED + "@latest"
        self.assertRegex(latest + " # v999.0.0", REFERENCE)
        self.assertRegex(latest + "\t# v999.0.0", REFERENCE)
        self.assertNotRegex("    uses: " + SHARED + "@main # v999.0.0", REFERENCE)
        self.assertNotRegex("    uses: " + SHARED + "@" + "f" * 40, REFERENCE)

    def test_global_and_contract_permissions_are_read_only(self):
        prefix = self.workflow.split("\njobs:", 1)[0]
        self.assertIn("\npermissions:\n  contents: read\n", prefix)
        self.assertNotRegex(prefix, r"(?m):\s*(?:write|write-all)\s*$")
        contract = job(self.workflow, "publication-contract")
        self.assertIn("    permissions:\n      contents: read\n", contract)
        self.assertNotRegex(contract, r"(?m):\s*(?:write|write-all)\s*$")
        self.assertIn("persist-credentials: false", contract)

    def test_caller_contract_is_required_before_shared_workflow(self):
        documentation = job(self.workflow, "documentation")
        self.assertIn("    needs: publication-contract\n", documentation)
        contract = job(self.workflow, "publication-contract")
        self.assertIn(
            "python3 -m unittest discover -s scripts -p test_grapharch_publication.py -v",
            contract,
        )

    def test_only_shared_call_receives_pages_delegation(self):
        documentation = job(self.workflow, "documentation")
        self.assertIn(
            "    permissions:\n      contents: read\n      pages: write\n      id-token: write\n",
            documentation,
        )
        self.assertEqual(self.workflow.count("pages: write"), 1)
        self.assertEqual(self.workflow.count("id-token: write"), 1)


if __name__ == "__main__":
    unittest.main()
