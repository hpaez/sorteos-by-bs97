"""Tests for changelog.py. Run with: python3 -m unittest discover -s .github/scripts"""

import unittest

from changelog import next_version, notes, pending_version, update, versions_in

REPO = "owner/repo"

MAIN = """# Changelog

Intro.

## [3.0.1](https://github.com/owner/repo/releases/tag/v3.0.1)

- Window: palettes ([#49](https://github.com/owner/repo/pull/49))

## 3.0.0

A rewrite.
"""


def run(text, number, title, releases, cargo=(3, 0, 0), known=None):
    if known is None:
        known = {(3, 0, 0), (3, 0, 1)}
    return update(
        text, repo=REPO, number=number, title=title, releases=releases, cargo=cargo, known=known
    )


class NextVersion(unittest.TestCase):
    def test_takes_the_next_patch(self):
        self.assertEqual(next_version((3, 0, 0), {(3, 0, 0), (3, 0, 1)}), (3, 0, 2))

    def test_starts_a_new_line_from_cargo(self):
        self.assertEqual(next_version((3, 1, 0), {(3, 0, 0), (3, 0, 1)}), (3, 1, 0))

    def test_continues_a_released_line(self):
        self.assertEqual(next_version((3, 1, 0), {(3, 1, 0)}), (3, 1, 1))


class Update(unittest.TestCase):
    def test_a_release_gets_the_next_version_on_top(self):
        result = run(MAIN, 58, "Docs: changelog", releases=True)
        self.assertIn(
            "Intro.\n\n## [3.0.2](https://github.com/owner/repo/releases/tag/v3.0.2)\n\n"
            "- Docs: changelog ([#58](https://github.com/owner/repo/pull/58))\n\n## [3.0.1]",
            result,
        )

    def test_no_release_goes_under_unreleased(self):
        result = run(MAIN, 58, "Server: retry", releases=False)
        self.assertIn("## Unreleased\n\n- Server: retry ([#58]", result)
        self.assertNotIn("3.0.2", result)

    def test_unreleased_lines_join_the_next_release(self):
        docs = run(MAIN, 58, "Docs: typo", releases=False)
        result = run(docs, 59, "App: fix", releases=True)
        self.assertNotIn("Unreleased", result)
        self.assertIn("v3.0.2)\n\n- Docs: typo ([#58]", result)
        self.assertIn("[#58](https://github.com/owner/repo/pull/58))\n- App: fix ([#59]", result)

    def test_running_again_changes_nothing(self):
        once = run(MAIN, 58, "App: fix", releases=True)
        self.assertEqual(run(once, 58, "App: fix", releases=True), once)

    def test_a_new_title_replaces_the_line(self):
        once = run(MAIN, 58, "App: fix", releases=True)
        again = run(once, 58, "App: better fix", releases=True)
        self.assertNotIn("App: fix", again)
        self.assertEqual(again.count("[#58]"), 1)

    def test_a_pull_request_that_stops_releasing_moves_back(self):
        once = run(MAIN, 58, "App: fix", releases=True)
        again = run(once, 58, "Docs: fix", releases=False)
        self.assertNotIn("3.0.2", again)
        self.assertIn("## Unreleased\n\n- Docs: fix ([#58]", again)

    def test_a_stale_version_is_worked_out_again(self):
        # #58 took 3.0.2 while #59 was open with 3.0.2 too. #59 is brought up to date with
        # main, keeping main's changelog, and gets the next version.
        main_now = run(MAIN, 58, "App: fix", releases=True)
        result = run(main_now, 59, "App: other", releases=True, known=versions_in(main_now))
        self.assertIn("v3.0.3)\n\n- App: other ([#59]", result)
        self.assertIn("v3.0.2)\n\n- App: fix ([#58]", result)

    def test_a_number_is_not_mistaken_for_a_longer_one(self):
        result = run(MAIN, 4, "Core: x", releases=True)
        self.assertIn("[#49]", result)


class Release(unittest.TestCase):
    def test_pending_is_the_top_untagged_version(self):
        text = run(MAIN, 58, "App: fix", releases=True)
        self.assertEqual(pending_version(text, {(3, 0, 0), (3, 0, 1)}), (3, 0, 2))

    def test_nothing_pending_once_tagged(self):
        self.assertIsNone(pending_version(MAIN, {(3, 0, 0), (3, 0, 1)}))

    def test_notes_are_the_version_lines(self):
        self.assertEqual(
            notes(MAIN, (3, 0, 1)),
            "- Window: palettes ([#49](https://github.com/owner/repo/pull/49))",
        )


if __name__ == "__main__":
    unittest.main()
