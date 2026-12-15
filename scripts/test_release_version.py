import unittest

from release_version import project_version, release_tag


class ReleaseVersionTests(unittest.TestCase):
    def test_workspace_and_client_share_a_stable_version(self):
        rust, client = project_version()
        self.assertEqual(release_tag(rust, client), f"v{rust}")

    def test_stable_tags(self):
        for version in ("0.1.0", "1.0.1", "12.34.56"):
            tag = f"v{version}"
            self.assertEqual(release_tag(version, version, tag), tag)

    def test_rejects_noncanonical_versions(self):
        invalid = ("0.1", "01.2.3", "1.02.3", "1.2.03", "1.2.3-rc.1", "1.2.3+build", "1.2.3\n")
        for version in invalid:
            with self.subTest(version=version), self.assertRaises(ValueError):
                release_tag(version, version)

    def test_rejects_mismatched_packages_or_tag(self):
        with self.assertRaises(ValueError):
            release_tag("0.1.0", "0.2.0")
        for tag in ("", "0.1.0", "v0.1", "v0.1.1", "v0.1.0/other"):
            with self.subTest(tag=tag), self.assertRaises(ValueError):
                release_tag("0.1.0", "0.1.0", tag)
