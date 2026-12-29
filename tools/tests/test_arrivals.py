"""Tests of golden/arrivals.py: `python -I tools/tests/test_arrivals.py`."""
import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "golden"))
import arrivals  # noqa: E402

SOLID = [(0, 0, 0, 0, 10, 0, 10, 0, 0), (0, 0, 0, 10, 0, 0, 0, 0, 10), (0, 0, 0, 0, 0, 10, 0, 10, 0), (10, 0, 0, 0, 10, 0, 0, 0, 10.004)]


class Arrivals(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.stl = os.path.join(self.dir.name, "part.stl")
        arrivals.copies.write(self.stl, SOLID)

    def tearDown(self):
        self.dir.cleanup()

    def test_a_placed_part_moves_and_keeps_its_triangles(self):
        self.assertTrue(arrivals.place("moved", self.stl))
        self.assertAlmostEqual(arrivals.box(self.stl)["min"][0], 13.37, 4)
        self.assertEqual(len(arrivals.copies.read(self.stl)), 4)

    def test_damage_leaves_a_part_where_it_is(self):
        self.assertFalse(arrivals.place("missing", self.stl))
        arrivals.damage("missing", self.stl)
        self.assertEqual(len(arrivals.copies.read(self.stl)), 3)

    def test_rounded_points_have_two_decimals(self):
        arrivals.damage("rounded", self.stl)
        self.assertAlmostEqual(arrivals.box(self.stl)["max"][2], 10.0, 6)

    def test_the_report_counts_only_the_same_build_of_the_plugin(self):
        result = lambda part, ok, build: {"part": part, "golden": "match" if ok else "differs", "plugin_zip_time": build}
        plain = [result("a", True, "new"), result("b", True, "new"), result("c", False, "new")]
        os.makedirs(os.path.join(self.dir.name, "rounded"))
        with open(os.path.join(self.dir.name, "rounded", "results.json"), "w", encoding="utf-8") as f:
            json.dump([result("a", False, "new"), result("b", True, "old"), result("c", False, "new")], f)
        rows = [line for line in arrivals.section(self.dir.name, plain, lambda r: r["golden"] == "match") if line.startswith("| rounded")]
        self.assertEqual(rows, ["| rounded to 0.01 mm | 2 | 0 | 1 → 0 | a |"])
        self.assertEqual(arrivals.section(self.dir.name, [], None), [])


if __name__ == "__main__":
    unittest.main()
