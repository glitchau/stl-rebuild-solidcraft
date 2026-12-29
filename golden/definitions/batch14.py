"""Golden parts from 135, tier H: one part, or a few, for each kind of shape that the issues #422,
#425, #426 and #435 to #441 taught the plugin to read. What each issue mended stays mended.
"""
import math

from batch8 import arc, circle, finish, hexagon, lines, sketch
from batch10 import loft
from batch13 import UP, box, chamfer, corners, drawn, hole, polar, push, rectangle, rod, round_, rounded, row, solid


def new(kind, name, body_name, **more):
    """The part's first feature, with both a name of its own and its body's."""
    return {"command": f"solid.{kind}", "params": {**more, "name": name, "body_name": body_name}}


def thread(at, designation, **more):
    return solid("thread", "Thread", {"face": at, "designation": designation, "modeled": True, **more})


def ellipse(length, width):
    return {"command": "sketch.ellipse", "params": {"center": [0, 0], "major": [length / 2, 0], "minor_radius": width / 2, "axes": False}}


def add(part):
    closed_hollow(part)
    rounded_feet(part)
    threads(part)
    free_outlines(part)
    drafted(part)
    patterns(part)
    paths(part)
    helices(part)
    lofts(part)


def closed_hollow(part):
    # 135 (#425). A float: hollow, with no opening at all.
    part("closed-float", "float 40 across and 50 long with ends rounded by 10, hollow with a 2 mm wall and closed all round",
         dict(float_diameter=40, float_length=50, end_radius=10, wall_thickness=2),
         {"extrude": 1, "fillet": 1, "shell": 1},
         [rod("Float", "float_diameter", "float_length", [0, 0, 0], body_name="Float"),
          round_("Ends", [[20, 0, 0], [20, 0, 50]], "end_radius"),
          solid("shell", "Hollow", {"faces": [], "thickness": "wall_thickness"})])


def rounded_feet(part):
    # 136 (#426). A stub on a pipe: its foot follows the pipe's round.
    part("pipe-stub", "bar 40 across and 80 long with a stub 24 across standing 40 above its axis, its foot rounded by 4",
         dict(bar_diameter=40, bar_length=80, stub_diameter=24, stub_height=40, foot_radius=4),
         {"extrude": 2, "fillet": 1},
         [rod("Bar", "bar_diameter", "bar_length", [-40, 0, 0], [1, 0, 0], body_name="Pipe stub"),
          rod("Stub", "stub_diameter", "stub_height", [0, 0, 0], operation="join"),
          round_("Foot", [[12, 0, 20]], "foot_radius")])

    # 137 (#426). An upright boss on a slope.
    part("slope-boss", "wedge 60 x 40 that rises from 10 to 25, with an upright boss 16 across and 35 high, its foot rounded by 3",
         dict(wedge_width=40, boss_diameter=16, boss_height=35, foot_radius=3),
         {"extrude": 2, "fillet": 1},
         [*drawn("Wedge sketch", {**UP, "origin": [0, 20, 0]}, lines([(-30, 0), (30, 0), (30, 25), (-30, 10)])), new("extrude", "Wedge", "Slope boss", distance="wedge_width"),
          rod("Boss", "boss_diameter", "boss_height", [0, 0, 0], operation="join"),
          round_("Foot", [[8, 0, 19.5]], "foot_radius")])


def threads(part):
    # 138 to 140 (#422). A screw for each kind of thread that isn't a plain metric one.
    for name, what, diameter, head, designation in [
            ("screw-unf", "a modelled 3/8-24 UNF thread", 9.525, 16, "3/8-24 UNF"),
            ("plug-g14", "a modelled G1/4 pipe thread", 13.157, 20, "G1/4"),
            ("screw-two-start", "a modelled M10 thread of 1.5 pitch with two starts", 10, 16, "M10xPh3P1.5")]:
        part(name, f"screw with a {head} round head 5 high and a 25 shank with {what}",
             dict(head_diameter=head, head_height=5, shank_diameter=diameter, shank_length=25),
             {"extrude": 2, "thread": 1},
             [rod("Head", "head_diameter", "head_height", [0, 0, 0], body_name="Screw"), rod("Shank", "shank_diameter", "shank_length", [0, 0, 5], operation="join"),
              thread([diameter / 2, 0, 20], designation)])


def free_outlines(part):
    # 141 (#435). An ellipse, which no arc draws.
    part("ellipse-plate", "elliptical plate 60 x 40 and 6 thick with a 10 hole in its middle",
         dict(plate_thickness=6, hole_diameter=10), {"extrude": 1, "hole": 1},
         [*drawn("Plate sketch", "XY", ellipse(60, 40)), new("extrude", "Plate", "Ellipse plate", distance="plate_thickness"),
          hole("Hole", [0, 0, 6], "hole_diameter")])

    # 142 (#435). Three straight sides and one free curve.
    part("spline-plate", "plate 60 wide and 6 thick with three straight sides and one curved by a spline through five points, and two 5 mm holes 40 apart",
         dict(plate_thickness=6, hole_diameter=5, hole_spacing=40), {"extrude": 1, "hole": 1, "pattern": 1},
         [*drawn("Plate sketch", "XY", lines([(-30, 20), (-30, -20), (30, -20), (30, 20)], closed=False),
                 {"command": "sketch.spline.fit_point", "params": {"points": [[30, 20], [15, 24], [0, 20], [-15, 16], [-30, 20]]}}),
          new("extrude", "Plate", "Spline plate", distance="plate_thickness"),
          hole("Hole", [-20, -10, 6], "hole_diameter"), row("Holes", ["Hole"], 2, "hole_spacing")])

    # 143 (#435). Raised letters: curves both ways round, and one with an island.
    part("raised-letters", "plate 50 x 20 x 3 with the letters COS raised 1 on it, 10 high in Arial bold",
         dict(plate_length=50, plate_width=20, plate_thickness=3, letter_height=1), {"extrude": 2},
         [box("Plate", ["plate_length", "plate_width", "plate_thickness"], [-25, -10, 0], body_name="Name plate"),
          *drawn("Text", "XY", {"command": "sketch.text", "params": {"text": "COS", "at": [-12, -5], "height": 10, "font": "Arial", "bold": True}}, offset=3),
          push("Letters", "letter_height")])


def drafted(part):
    # 144 (#436). A moulded case: every wall and post leans.
    part("moulded-case", "case 80 x 50 at its floor and 25 high, with walls drafted 2 degrees, corners rounded by 6, a 2 mm wall and four drafted screw posts with 2.5 pilot holes",
         dict(case_height=25, wall_thickness=2, floor_radius=1.5, post_diameter=7.6, post_height=18, pilot_diameter=2.5, pilot_depth=15, post_spacing_x=62, post_spacing_y=32),
         {"extrude": 2, "shell": 1, "fillet": 1, "hole": 1, "pattern": 1},
         [*drawn("Case sketch", "XY", *rounded(40, 25, 6)), new("extrude", "Case", "Moulded case", distance="case_height", taper=2),
          solid("shell", "Shell", {"faces": [[0, 0, 25]], "thickness": "wall_thickness"}), round_("Floor edge", [[40, 0, 0]], "floor_radius"),
          *drawn("Post sketch", "XY", circle((-31, -16), 3.8), offset=1.5), push("Post", "post_height", taper=-1),
          hole("Pilot", [-31, -16, 19.5], "pilot_diameter", depth="pilot_depth"),
          row("Posts", ["Post", "Pilot"], 2, "post_spacing_x", second=(2, "post_spacing_y"))])

    # 145 (#436). A bin on a stepped foot: 45 degrees, straight, 45 degrees.
    part("stepped-bin", "bin 41.5 square and 30 high with 1.2 walls, on a foot that widens at 45 degrees, goes straight and widens at 45 degrees again",
         dict(foot_step_1=0.8, foot_step_2=1.8, foot_step_3=2.15, bin_height=25.25), {"extrude": 4, "cut": 1},
         [*drawn("Foot 1 sketch", "XY", *rounded(17.8, 17.8, 0.8)), new("extrude", "Foot 1", "Bin", distance="foot_step_1", taper=45),
          *drawn("Foot 2 sketch", "XY", *rounded(18.6, 18.6, 1.6), offset=0.8), push("Foot 2", "foot_step_2"),
          *drawn("Foot 3 sketch", "XY", *rounded(18.6, 18.6, 1.6), offset=2.6), push("Foot 3", "foot_step_3", taper=45),
          *drawn("Bin sketch", "XY", *rounded(20.75, 20.75, 3.75), offset=4.75), push("Bin", "bin_height"),
          *drawn("Room sketch", "XY", *rounded(19.55, 19.55, 2.55), offset=6), push("Room", 30, "cut")])


def patterns(part):
    # 146 (#437). Hexagons in staggered rows: two square grids, one between the other's places.
    high = 10 * math.sqrt(3)  # from one row to the next but one
    cells = []
    for name, x, y, count, rows in (("Cell 1", -30, -high, 7, 3), ("Cell 2", -25, -high / 2, 6, 2)):
        cells += [*drawn(f"{name} sketch", "XY", lines([(x + a, y + b) for a, b in hexagon(8)]), offset=3), push(name, -3, "cut"),
                  row(f"{name} copies", [name], count, "cell_spacing", second=(rows, "cell_spacing * sqrt(3)"))]
    part("honeycomb-panel", "panel 90 x 60 x 3 with corners rounded by 5 and 33 hexagons 8 across the flats, 10 apart in staggered rows",
         dict(panel_length=90, panel_width=60, panel_thickness=3, corner_radius=5, cell_spacing=10), {"extrude": 1, "fillet": 1, "cut": 2, "pattern": 2},
         [box("Panel", ["panel_length", "panel_width", "panel_thickness"], [-45, -30, 0], body_name="Honeycomb panel"),
          round_("Corners", corners(45, 30, 1.5), "corner_radius"), *cells])

    # 147 (#437). A square grid with a corner left out, for a label.
    part("windows-gap", "plate 90 x 60 x 4 with 6 mm square windows in 8 columns and 5 rows, 10 apart, without the 6 at one corner",
         dict(plate_length=90, plate_width=60, plate_thickness=4, window_size=6, window_spacing=10), {"extrude": 1, "cut": 1, "pattern": 1},
         [box("Plate", ["plate_length", "plate_width", "plate_thickness"], [-45, -30, 0], body_name="Window plate"),
          box("Window", ["window_size", "window_size", 10], [-38, -23, -3], "cut"),
          solid("pattern.rectangular", "Windows", {"features": ["Window"], "dir1": [1, 0, 0], "count1": 8, "spacing1": "window_spacing",
                                                   "dir2": [0, 1, 0], "count2": 5, "spacing2": "window_spacing", "skip": [29, 30, 34, 35, 39, 40]})])

    # 148 (#437). Slots laid like bricks: staggered, with unequal steps.
    part("slots-brick", "plate 100 x 50 x 3 with slots 10 x 3 in five staggered rows of 6 and 5, 15 apart, the rows 8 apart",
         dict(plate_length=100, plate_width=50, plate_thickness=3, slot_length=10, slot_width=3, slot_spacing=15, row_spacing=8), {"extrude": 1, "cut": 2, "pattern": 2},
         [box("Plate", ["plate_length", "plate_width", "plate_thickness"], [-50, -25, 0], body_name="Slotted plate"),
          box("Slot 1", ["slot_length", "slot_width", 10], [-42.5, -17.5, -3], "cut"), row("Slot 1 copies", ["Slot 1"], 6, "slot_spacing", second=(3, "2 * row_spacing")),
          box("Slot 2", ["slot_length", "slot_width", 10], [-35, -9.5, -3], "cut"), row("Slot 2 copies", ["Slot 2"], 5, "slot_spacing", second=(2, "2 * row_spacing"))])

    # 149 (#438). A hexagon socket with a drill's point at its floor.
    part("socket-screw", "M8 socket head cap screw 25 long: a 13 head 8 high, a hexagon socket 6 across the flats and 4 deep with a drill's point, a 20 thread",
         dict(head_diameter=13, head_height=8, shank_diameter=8, shank_length=25, socket_depth=4, thread_length=20, rim_chamfer=0.8),
         {"extrude": 2, "hole": 1, "cut": 1, "chamfer": 1, "thread": 1},
         [rod("Head", "head_diameter", "head_height", [0, 0, 0], body_name="Socket screw"), rod("Shank", "shank_diameter", "shank_length", [0, 0, -25], operation="join"),
          hole("Socket drill", [0, 0, 8], 6, depth="socket_depth", tip_angle=120),
          *drawn("Socket sketch", "XY", lines(hexagon(6)), offset=8), push("Socket", "-socket_depth", "cut"),
          chamfer("Head rim", [[6.5, 0, 8]], "rim_chamfer"), thread([4, 0, -20], "M8", length="thread_length", **{"from": [0, 0, -25]})])


def paths(part):
    # 150 (#439). A rod bent in two planes, as two sweeps.
    second = {"origin": [30, 0, 0], "x_dir": [0, 1, 0], "y_dir": [0, 0, 1]}
    bent = {"path": ["l1", "a1", "l2"]}
    part("rod-two-planes", "rod 8 across that goes up 42, along X 57 and along Y 35, with both bends 12 in radius",
         dict(), {"sweep": 2},
         [*drawn("Path 1", UP, lines([(0, 0), (0, 30)], closed=False), arc((12, 30), (0, 30), (12, 42), True), lines([(12, 42), (30, 42)], closed=False)),
          *drawn("Section 1", "XY", circle((0, 0), 4)), new("sweep", "Bend 1", "Bent rod", sketch="Section 1", path_sketch="Path 1", operation="new", **bent),
          *drawn("Path 2", "XY", lines([(30, 0), (45, 0)], closed=False), arc((45, 12), (45, 0), (57, 12), False), lines([(57, 12), (57, 35)], closed=False), offset=42),
          *drawn("Section 2", second, circle((0, 42), 4)), solid("sweep", "Bend 2", {"sketch": "Section 2", "path_sketch": "Path 2", **bent}, "join")])

    # 151 (#439). A groove that ends where it starts.
    part("closed-groove", "plate 80 x 60 x 6 with a half-round groove 4 wide round it, 10 inside its edges, its corners 6 in radius",
         dict(plate_length=80, plate_width=60, plate_thickness=6), {"extrude": 1, "sweep": 1},
         [box("Plate", ["plate_length", "plate_width", "plate_thickness"], [-40, -30, 0], body_name="Grooved plate"),
          *drawn("Path", "XY", *rounded(30, 20, 6), offset=6), *drawn("Section", UP, circle((30, 6), 2)),
          solid("sweep", "Groove", {"sketch": "Section", "path_sketch": "Path", "path": [f"{c}{k}" for k in range(1, 5) for c in "la"]}, "cut")])


def helices(part):
    # 152 (#440). A spring: the whole part is one helix.
    part("spring", "spring of 2 wire, 20 across the wire's middle, six turns 6 apart",
         dict(coil_diameter=20, coil_pitch=6, wire_diameter=2), {"coil": 1},
         [new("coil", "Spring", "Spring", axis="Z", base=[0, 0, 0], diameter="coil_diameter", pitch="coil_pitch", revolutions=6, section_size="wire_diameter", operation="new")])

    # 153 (#440). A helical track round a boss.
    part("boss-track", "block 60 x 40 x 10 with a boss 20 across and 30 high, a track 3 wide and 2 deep once round the boss at 14 pitch, and two 5 mm holes",
         dict(block_length=60, block_width=40, block_height=10, boss_diameter=20, boss_height=30, hole_diameter=5, track_pitch=14), {"extrude": 2, "hole": 2, "coil": 1},
         [box("Block", ["block_length", "block_width", "block_height"], [-30, -20, 0], body_name="Track boss"), rod("Boss", "boss_diameter", "boss_height", [0, 0, 10], operation="join"),
          hole("Hole 1", [22, 12, 10], "hole_diameter"), hole("Hole 2", [-22, -12, 10], "hole_diameter"),
          *drawn("Track section", UP, lines([(8, 16.5), (11, 16.5), (11, 19.5), (8, 19.5)])),
          solid("coil", "Track", {"axis": "Z", "base": [0, 0, 0], "sketch": "Track section", "pitch": "track_pitch", "revolutions": 1}, "cut")])

    # 154 (#440). A helical gear: its outline turns as it rises.
    teeth = [polar(r, 20 * k + a) for k in range(18) for r, a in ((14.5, -6.6), (18, -2.8), (18, 2.8), (14.5, 6.6))]
    part("helical-gear", "helical gear of 18 straight-sided teeth 3.5 deep, 36 across and 10 thick, turned 20 degrees over its thickness, with an 8 bore",
         dict(bore_diameter=8), {"sweep": 1, "hole": 1},
         [*drawn("Teeth", "XY", lines(teeth)), *drawn("Axis", UP, lines([(0, 0), (0, 10)], closed=False)),
          new("sweep", "Gear", "Helical gear", sketch="Teeth", path_sketch="Axis", path=["l1"], twist=20, operation="new"), hole("Bore", [0, 0, 10], "bore_diameter")])


def lofts(part):
    # 155 (#441). A loft between two rounds that don't share an axis.
    part("offset-loft", "loft from a 40 round to a 20 round 40 higher and 10 to the side", dict(), {"loft": 1},
         [*drawn("Foot", "XY", circle((0, 0), 20)), *drawn("Top", "XY", circle((10, 0), 10), offset=40), loft("Loft", ["Foot", "Top"], operation="new", body_name="Offset loft")])

    # 156 (#441). A hollow loft through three sections.
    part("square-vase", "square vase: 40 at its foot, 60 at 40 high and 30 at its top at 80, with a 2 mm wall and open at the top",
         dict(wall_thickness=2), {"loft": 1, "shell": 1},
         [*drawn("Foot", "XY", rectangle([0, 0], [20, 20])), *drawn("Belly", "XY", rectangle([0, 0], [30, 30]), offset=40), *drawn("Top", "XY", rectangle([0, 0], [15, 15]), offset=80),
          loft("Vase", ["Foot", "Belly", "Top"], operation="new", body_name="Vase"), solid("shell", "Shell", {"faces": [[0, 0, 80]], "thickness": "wall_thickness"})])
