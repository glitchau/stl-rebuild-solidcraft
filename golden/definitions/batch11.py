"""Golden parts from 113, tier F: sweeps (issue #9, part 8).

Each is one sweep: a round section carried along a path of straight legs and bends, which no
extrude or revolve makes alone. The parts are small, so that nothing else decides the result.
"""
from batch8 import arc, finish, lines, sketch


def dimensioned(creator, params, dimensions):
    return {"command": "sketch.draw.dimensioned", "params": {"command": creator, "params": params, "dimensions": dimensions}}


def sweep(name, profile, path, curves, body_name):
    return {"command": "solid.sweep", "params": {"sketch": profile, "path_sketch": path, "path": curves, "operation": "new",
                                                 "name": name, "body_name": body_name}}


def add(part):
    # F3 (113). A bent tube: 40 mm up, a quarter bend on a 30 mm radius, then 50 mm along. The path
    # is drawn on XZ (sketch y is -Z), the section on XY at the path's start.
    part("bent-tube", "tube 16 across with a 12 mm bore, 40 mm up, bent a quarter turn on a 30 mm radius, then 50 mm along",
         dict(tube_diameter=16, bore_diameter=12, leg_1_length=40, bend_radius=30, leg_2_length=50),
         {"sweep": 1},
         [sketch("Tube path", "XZ"),
          lines([(0, 0), (0, -40)], closed=False),
          arc((30, -40), (0, -40), (30, -70), False),
          lines([(30, -70), (80, -70)], closed=False),
          finish(),
          sketch("Tube section"),
          dimensioned("sketch.circle.center", {"center": [0, 0], "radius": 8}, {"diameter": "tube_diameter"}),
          dimensioned("sketch.circle.center", {"center": [0, 0], "radius": 6}, {"diameter": "bore_diameter"}),
          finish(),
          sweep("Tube", "Tube section", "Tube path", ["l1", "a1", "l2"], "Bent tube")])

    # F4 (114). A U handle: a 10 mm rod 30 up, a quarter bend on 20, 60 along, a quarter bend
    # down on 20, and 30 down again, both feet on the XY plane.
    part("bent-rod-handle", "rod 10 across bent into a U handle: 30 mm legs, two quarter bends on a 20 mm radius, 60 mm between them",
         dict(rod_diameter=10, leg_length=30, bend_radius=20, grip_length=60),
         {"sweep": 1},
         [sketch("Handle path", "XZ"),
          lines([(0, 0), (0, -30)], closed=False),
          arc((20, -30), (0, -30), (20, -50), False),
          lines([(20, -50), (80, -50)], closed=False),
          arc((80, -30), (80, -50), (100, -30), False),
          lines([(100, -30), (100, 0)], closed=False),
          finish(),
          sketch("Handle section"),
          dimensioned("sketch.circle.center", {"center": [0, 0], "radius": 5}, {"diameter": "rod_diameter"}),
          finish(),
          sweep("Handle", "Handle section", "Handle path", ["l1", "a1", "l2", "a2", "l3"], "U handle")])
