#!/usr/bin/env python3
"""Tests for tools/long_dims.py: python -I tools/tests/test_long_dims.py"""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import long_dims  # noqa: E402


def counted(features: list[dict]) -> dict:
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "part.sc"
        with zipfile.ZipFile(path, "w") as z:
            z.writestr("document.json", json.dumps({"features": features}))
        return long_dims.count(path)


def sketch(*constraints: dict) -> dict:
    return {"name": "Base sketch", "sketch": {"constraints": list(constraints)}}


class LongDimensions(unittest.TestCase):
    def test_every_length_is_listed_and_no_angle(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "part.sc"
            with zipfile.ZipFile(path, "w") as z:
                z.writestr("document.json", json.dumps({"features": [sketch({"type": "distance", "value": 8.0}, {"type": "angle", "value": 0.5}, {"type": "radius", "value": 3.123})]}))
            dims = long_dims.listed_values(path)
        self.assertEqual([(d["type"], d["value"], d["long"]) for d in dims], [("distance", 8.0, False), ("radius", 3.123, True)])

    def test_two_places_is_not_long(self):
        for value in (12, 12.3, 12.35, 0.01, 0.29, 1234.57, 12.3500000004):
            self.assertFalse(long_dims.is_long(value), value)

    def test_a_third_place_is_long(self):
        for value in (3.175, 12.351, 12.347912, 0.005, 2.967498, 5.999998):
            self.assertTrue(long_dims.is_long(value), value)

    def test_every_sketch_is_counted(self):
        dims = counted([sketch({"type": "length", "value": 60.0}, {"type": "radius", "value": 2.9674980076661}),
                        {"name": "Extrude"},
                        sketch({"type": "distance_x", "value": 11.18034})])
        self.assertEqual(dims["total"], 3)
        self.assertEqual([d["value"] for d in dims["long"]], [2.967498008, 11.18034])

    def test_angles_driven_and_plain_constraints_are_left_out(self):
        dims = counted([sketch({"type": "angle", "value": 33.333}, {"type": "length", "value": 11.18034, "driven": True},
                               {"type": "horizontal"})])
        self.assertEqual(dims, {"total": 0, "long": []})

    def test_a_long_list_is_cut_short(self):
        words = long_dims.listed([{"feature": "S", "type": "distance_x", "value": 1.234}] * 3, most=2)
        self.assertEqual(words, "S distance x 1.234; S distance x 1.234; and 1 more")


if __name__ == "__main__":
    unittest.main()
