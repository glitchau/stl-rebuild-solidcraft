"""Golden parts from 115, tier G: files of several separate bodies (issue #128).

Parts laid out side by side for printing, in one STL. Each body is a part of its own with its own
feature tree, and the rebuild is compared body by body.
"""
from batch8 import extrude, finish, lines, sketch


def hole(at, diameter, name):
    return {"command": "solid.hole", "params": {"position": at, "diameter": diameter, "extent": "through_all", "name": name}}


def bracket(side, x, wall_hole):
    """An angle bracket 40 wide from `x`: its profile drawn on YZ, two screw holes through the
    base, and a cable hole through the wall at `wall_hole`, nearer one side."""
    push = extrude(f"{side} bracket", "bracket_width", "new")
    push["params"].update({"body_name": f"{side} bracket", "start_offset": x})
    return [sketch(f"{side} profile", "YZ"),
            lines([(0, 0), (30, 0), (30, 5), (5, 5), (5, 32), (0, 32)]),
            finish(),
            push,
            hole([x + 9, 20, 5], "screw_hole_diameter", f"{side} screw hole 1"),
            hole([x + 31, 20, 5], "screw_hole_diameter", f"{side} screw hole 2"),
            hole([wall_hole, 0, 20], "cable_hole_diameter", f"{side} cable hole")]


def add(part):
    # G1 (115). Left and right angle brackets 20 mm apart, each the mirror of the other.
    part("bracket-pair", "a left and a right angle bracket side by side: 40 x 30 x 32, 5 thick, two 5.5 screw holes and an 8 cable hole off centre",
         dict(bracket_width=40, base_length=30, bracket_height=32, bracket_thickness=5, screw_hole_diameter=5.5, cable_hole_diameter=8),
         {"extrude": 2, "hole": 6},
         [*bracket("Left", 0, 12), *bracket("Right", 60, 88)], bodies=2)
