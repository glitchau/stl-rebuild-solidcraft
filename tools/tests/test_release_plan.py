#!/usr/bin/env python3
"""Tests for tools/release_plan.py: python -I tools/tests/test_release_plan.py"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import release_plan  # noqa: E402
from release_plan import SEPARATOR, Merged  # noqa: E402


def log(*commits: tuple[str, str]) -> str:
    """`git log` output, newest first, as release_plan asks for it."""
    return "".join(f"{sha}\n{message}\n{SEPARATOR}" for sha, message in commits)


class AnswerOf(unittest.TestCase):
    def test_reads_each_answer(self):
        for word in ("minor", "patch", "none"):
            self.assertEqual(release_plan.answer_of(f"Title (#1)\n\nBody.\n\nVersion: {word}\n"), word)

    def test_case_and_trailing_words(self):
        self.assertEqual(release_plan.answer_of("T\n\nversion: Minor, a new reading\n"), "minor")

    def test_no_line_is_unknown(self):
        self.assertEqual(release_plan.answer_of("T (#3)\n\nChanges a default: no\n"), "unknown")

    def test_other_answer_is_unknown(self):
        self.assertEqual(release_plan.answer_of("T\n\nVersion: major\n"), "unknown")


class ParseLog(unittest.TestCase):
    def test_oldest_first_with_numbers(self):
        got = release_plan.parse_log(log(
            ("b" * 40, "Second thing (#12)\n\nVersion: patch"),
            ("a" * 40, "First thing (#11)\n\nVersion: minor"),
        ))
        self.assertEqual(got, [Merged("aaaaaaa", 11, "First thing", "minor"), Merged("bbbbbbb", 12, "Second thing", "patch")])

    def test_direct_commit_has_no_number(self):
        got = release_plan.parse_log(log(("c" * 40, "A commit pushed before the routine")))
        self.assertEqual(got, [Merged("ccccccc", None, "A commit pushed before the routine", "unknown")])


class LastChange(unittest.TestCase):
    def test_a_forms_version_is_not_the_plugins(self):
        manifest = '{"version": "0.33.0", "forms": [{"version": 1}]}'
        self.assertEqual(release_plan.plugin_version(manifest), "0.33.0")

    def test_a_commit_that_keeps_the_version_is_no_release(self):
        commits = [("form2", "0.33.0"), ("form1", "0.33.0"), ("release", "0.33.0"), ("before", "0.32.0")]
        self.assertEqual(release_plan.last_change(commits), "release")

    def test_the_first_version_of_all(self):
        self.assertEqual(release_plan.last_change([("only", "0.1.0")]), "only")


class Bump(unittest.TestCase):
    def merged(self, *answers: str) -> list[Merged]:
        return [Merged("0000000", n, "t", a) for n, a in enumerate(answers)]

    def test_minor_wins(self):
        self.assertEqual(release_plan.bump("0.27.1", self.merged("patch", "minor", "none")), ("0.28.0", "minor"))

    def test_patch(self):
        self.assertEqual(release_plan.bump("0.27.1", self.merged("none", "patch")), ("0.27.2", "patch"))

    def test_none_keeps_the_version(self):
        self.assertEqual(release_plan.bump("0.27.1", self.merged("none", "none")), ("0.27.1", "none"))

    def test_unknown_doesnt_count(self):
        self.assertEqual(release_plan.bump("1.2.3", self.merged("unknown", "patch")), ("1.2.4", "patch"))


if __name__ == "__main__":
    unittest.main()
