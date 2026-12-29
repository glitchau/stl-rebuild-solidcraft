"""Tests of tools/decision_index.py: `python -I tools/tests/test_decision_index.py`."""
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import decision_index as di  # noqa: E402


class Index(unittest.TestCase):
    def test_every_decision_is_listed_once(self):
        found = di.decisions()
        names = [name for name, _, _, _ in found]
        self.assertEqual(len(names), len(set(names)))
        files = [n[:-3] for n in os.listdir(os.path.join(di.ROOT, "decisions")) if re.match(r"\d+-p", n)]
        self.assertEqual(set(files) - set(names), set())
        with open(os.path.join(di.ROOT, "DECISIONS.md"), encoding="utf-8") as f:
            self.assertEqual(set(re.findall(r"(?m)^(\d{3})\. ", f.read())) - set(names), set())
        self.assertEqual(di.index(found).count("\n- ["), len(found))

    def test_a_title_decides_before_the_text(self):
        self.assertEqual(di.subject("A thread names its series.", "holes"), "Threads, knurls and helices")
        self.assertEqual(di.subject("T3, part 7b: equal cuts are a circular pattern.", ""), "Patterns and mirrors")
        self.assertEqual(di.subject("It stays.", "Every shell."), "Shells and hollows")
        self.assertEqual(di.subject("It stays.", ""), di.OTHER)


if __name__ == "__main__":
    unittest.main()
