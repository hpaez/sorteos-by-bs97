"""Tests for changelog.py. Run with: python3 -m unittest discover -s .github/scripts"""

import unittest

from changelog import REPO, add, news

BEFORE = "# Changelog\n\nIntro.\n\n## [3.0.4](x)\n\n- App: old\n"


class News(unittest.TestCase):
    def test_each_title_is_a_line_with_its_link(self):
        self.assertEqual(
            news(["Chat: faster (#70)", "App: fix #3 (#71)"]),
            f"- Chat: faster ([#70]({REPO}/pull/70))\n- App: fix #3 ([#71]({REPO}/pull/71))\n",
        )

    def test_what_does_not_change_the_app_is_left_out(self):
        self.assertEqual(news(["Docs: typo (#72)", "Server: retry (#73)"]), "Internal improvements.\n")


class Add(unittest.TestCase):
    def test_goes_on_top_and_keeps_the_rest(self):
        self.assertEqual(
            add(BEFORE, "3.0.5", "- Chat: faster\n"),
            f"# Changelog\n\nIntro.\n\n## [3.0.5]({REPO}/releases/tag/v3.0.5)\n\n"
            "- Chat: faster\n\n## [3.0.4](x)\n\n- App: old\n",
        )

    def test_adding_it_again_changes_nothing(self):
        once = add(BEFORE, "3.0.5", "- Chat: faster\n")
        self.assertEqual(add(once, "3.0.5", "- Chat: faster\n"), once)


if __name__ == "__main__":
    unittest.main()
