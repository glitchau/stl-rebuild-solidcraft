"""Tests of tools/bodies.py: `python -I tools/tests/test_bodies.py`."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from bodies import one_reply, pairs, together  # noqa: E402


def box(x, volume):
    return {"volume_mm3": volume, "area_mm2": 6.0, "bbox": {"min": [x, 0, 0], "max": [x + 1, 1, 1]}, "face_types": {"plane": 6}}


class Bodies(unittest.TestCase):
    def test_a_reply_of_one_body_stays_as_it_is(self):
        reply = {"body": "a", "features": []}
        self.assertIs(one_reply(reply), reply)

    def test_trees_are_put_together_with_the_worst_check(self):
        tree = lambda name, off: {"body": name, "off_percent": off, "check": {"of": name}, "features": [name], "parameters": [], "gaps": [],
                                  "notes": [], "flex_test": {"results": [{"name": name, "ok": True}]}, "explained_share": 1 - off / 100}
        one = one_reply({"notes": ["two"], "trees": [tree("a", 0.0), tree("b", 5.0)]})
        self.assertEqual((one["each"], one["check"], one["features"], one["notes"]), (["a", "b"], {"of": "b"}, ["a", "b"], ["two"]))
        self.assertEqual((len(one["flex_test"]["results"]), one["explained_share"], one["compared"]["designer_off_percent"]), (2, 0.95, 5.0))

    def test_the_worst_body_says_what_the_design_is(self):
        tree = lambda design: {"body": "a", "off_percent": 0.0, "design": design, "check": {}, "notes": [], "explained_share": 1.0}
        self.assertEqual(one_reply({"notes": [], "trees": [tree("complete"), tree("unfinished")]})["design"], "unfinished")

    def test_bodies_of_one_volume_are_paired_by_where_they_are(self):
        a, b = box(0, 1.0), box(10, 1.0)
        self.assertEqual(pairs([a, b], [box(10.1, 1.0), box(0.1, 1.0)]), [(a, box(0.1, 1.0)), (b, box(10.1, 1.0))])
        self.assertEqual(pairs([a, b], [a]), [(a, a), (b, None)])

    def test_together_adds_and_boxes(self):
        both = together([box(0, 1.0), box(10, 2.0)])
        self.assertEqual((both["volume_mm3"], both["bbox"]["max"], both["face_types"]), (3.0, [11, 1, 1], {"plane": 12}))


if __name__ == "__main__":
    unittest.main()
