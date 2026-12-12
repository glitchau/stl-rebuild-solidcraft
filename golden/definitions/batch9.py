"""Golden parts from 109, tier E: repeated features that make more than one pattern (issue #16).

Each has equal holes whose centres make several patterns, not one. A designer drills one hole per
ring and patterns it round the axis. The parts are small, so that nothing else decides the result.
"""
from batch8 import hole, pattern, turned


def rings(hole_at, counts, axis):
    """One hole and its circular pattern for each ring: `hole_at(k)` is ring k's first hole."""
    steps = []
    for k, count in enumerate(counts, 1):
        steps += [hole(hole_at(k), "hole_diameter", extent="through_all", name=f"Ring {k} hole"),
                  pattern([f"Ring {k} hole"], count, f"Ring {k}", axis)]
    return steps


def add(part):
    # E1 (109). A disc with three rings of equal holes and one more hole of the same size in no
    # ring, which keeps the middle of all the holes off the disc's axis.
    radii = [12, 22, 32]
    part("disc-hole-rings", "disc 80 across and 5 thick, 4 mm holes in rings of 6, 10 and 16, and one more 4 mm hole between two rings",
         dict(disc_diameter=80, disc_thickness=5, hole_diameter=4, ring_1_diameter=24, ring_2_diameter=44, ring_3_diameter=64),
         {"extrude": 1, "hole": 4, "pattern": 3},
         [{"command": "solid.cylinder", "params": {"diameter": "disc_diameter", "height": "disc_thickness", "base": [0, 0, 0], "body_name": "Ringed disc"}}]
         + rings(lambda k: [radii[k - 1], 0, 5], [6, 10, 16], "Z")
         + [hole([25, 9, 5], "hole_diameter", extent="through_all", name="Locating hole")])

    # E2 (110). A turned dish whose floor has three rings of equal holes and a larger centre hole.
    floor = [13, 18.5, 24]
    part("dish-hole-rings", "turned dish 64 across and 16 high, 2 mm wall and 3 mm floor, 3 mm holes in rings of 10, 15 and 21 in its floor, "
         "a 6 mm hole in the middle",
         dict(dish_diameter=64, dish_height=16, wall_thickness=2, floor_thickness=3, hole_diameter=3, centre_hole_diameter=6,
              ring_1_diameter=26, ring_2_diameter=37, ring_3_diameter=48),
         {"revolve": 1, "hole": 4, "pattern": 3},
         turned("Dish", [(0, 0), (32, 0), (32, 16), (30, 16), (30, 3), (0, 3)], "Dish")
         + rings(lambda k: [floor[k - 1], 3, 0], [10, 15, 21], "Y")
         + [hole([0, 3, 0], "centre_hole_diameter", extent="through_all", name="Centre hole")])
