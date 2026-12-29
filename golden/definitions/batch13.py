"""Golden parts from 116, tier H: parts the plugin had never met when they were first rebuilt (issue
#446), so that what was mended for them stays mended. Everyday parts, each different from tiers A-G.
"""
import math

from batch8 import arc, finish, lines, sketch

UP = {"origin": [0, 0, 0], "x_dir": [1, 0, 0], "y_dir": [0, 0, 1]}  # sketch x is X, sketch y is Z


def solid(kind, name, params, operation=None, body_name=None):
    params = {**params, "name": name}
    if operation:
        params["operation"] = operation
    if body_name:
        params = {**{k: v for k, v in params.items() if k != "name"}, "body_name": body_name}
    return {"command": f"solid.{kind}", "params": params}


def box(name, size, corner, operation=None, body_name=None):
    return solid("box", name, {"length": size[0], "width": size[1], "height": size[2], "corner": corner}, operation, body_name)


def rod(name, diameter, height, base, axis="Z", operation=None, body_name=None):
    return solid("cylinder", name, {"diameter": diameter, "height": height, "base": base, "axis": axis}, operation, body_name)


def hole(name, at, diameter, **more):
    return solid("hole", name, {"position": at, "diameter": diameter, **(more or {"extent": "through_all"})})


def push(name, distance, operation="join", **more):
    return solid("extrude", name, {"distance": distance, **more}, operation)


def turn(name, axis="Z", operation="join", **more):
    return solid("revolve", name, {"axis": axis, **more}, operation)


def round_(name, edges, radius):
    return solid("fillet", name, {"edges": edges, "radius": radius, "tangent_chain": True})


def chamfer(name, edges, distance):
    return solid("chamfer", name, {"edges": edges, "distance": distance})


def ring(name, features, count, axis="Z"):
    return solid("pattern.circular", name, {"features": features, "axis": axis, "count": count})


def row(name, features, count, spacing, dir1=(1, 0, 0), second=None):
    """Copies along `dir1`, and along Y as well with `second`: its count and spacing."""
    params = {"features": features, "dir1": list(dir1), "count1": count, "spacing1": spacing}
    if second:
        params.update({"dir2": [0, 1, 0], "count2": second[0], "spacing2": second[1]})
    return solid("pattern.rectangular", name, params)


def drawn(name, plane, *curves, offset=None):
    """A finished sketch of `curves`."""
    return [sketch(name, plane, offset), *curves, finish()]


def rectangle(middle, corner):
    return {"command": "sketch.rectangle.center", "params": {"center": middle, "corner": corner}}


def corners(x, y, z):
    """The middles of a box's four upright edges."""
    return [[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]]


def polar(radius, degrees):
    return (radius * math.cos(math.radians(degrees)), radius * math.sin(math.radians(degrees)))


def rounded(x, y, r):
    """A rectangle 2x by 2y about the origin with its corners rounded by r, as lines and arcs."""
    out = []
    ends = [((x, -y + r), (x, y - r)), ((x - r, y), (-x + r, y)), ((-x, y - r), (-x, -y + r)), ((-x + r, -y), (x - r, -y))]
    for k, (a, b) in enumerate(ends):
        c = ends[(k + 1) % 4][0]
        middle = (math.copysign(x - r, b[0] + c[0]), math.copysign(y - r, b[1] + c[1]))
        out += [lines([a, b], closed=False), arc(middle, b, c, False)]
    return out


def add(part):
    # H1 (116). A clamping lever: a hub and an end boss joined by a tapered arm.
    part("lever-hub", "lever 80 between centres: a 28 hub with a 12 bore and a keyway, a tapered arm 8 thick, and a 14 end boss",
         dict(hub_diameter=28, hub_height=20, bore_diameter=12, key_width=4, arm_length=80, arm_thickness=8, boss_diameter=14, boss_height=14,
              end_hole_diameter=6, hub_chamfer=1),
         {"extrude": 3, "cut": 1, "hole": 2, "chamfer": 1},
         [rod("Hub", "hub_diameter", "hub_height", [0, 0, 0], body_name="Lever"),
          *drawn("Arm", "XY", lines([(0, 8.99367), (80, 7), (80, -7), (0, -8.99367)]), offset=6), push("Arm", "arm_thickness"),
          rod("End boss", "boss_diameter", "boss_height", [80, 0, 3], operation="join"),
          hole("Bore", [0, 0, 20], "bore_diameter"),
          box("Keyway", ["key_width", 8, 30], [-2, 0, -5], "cut"),
          hole("End hole", [80, 0, 17], "end_hole_diameter"),
          chamfer("Hub edges", [[0, -14, 0], [0, -14, 20]], "hub_chamfer")])

    # H2 (117). A fan's duct: a flange, and a hollow loft between two rectangles.
    part("fan-duct", "52 square flange 3 thick with a 2 mm walled duct that goes from 36 x 36 to 40 x 10 in 30 mm, 8 off the middle",
         dict(flange_size=52, flange_thickness=3, corner_radius=4, duct_height=30, inlet_size=32, screw_hole_diameter=3.4, screw_spacing=42),
         {"extrude": 1, "fillet": 1, "loft": 2, "cut": 1, "hole": 1, "pattern": 1},
         [box("Flange", ["flange_size", "flange_size", "flange_thickness"], [-26, -26, 0], body_name="Fan duct"),
          round_("Flange corners", corners(26, 26, 1.5), "corner_radius"),
          *drawn("Duct base", "XY", rectangle([0, 0], [18, 18]), offset=3), *drawn("Duct top", "XY", rectangle([0, 8], [20, 13]), offset=33),
          solid("loft", "Duct", {"sections": [{"sketch": "Duct base"}, {"sketch": "Duct top"}], "targets": ["Fan duct"]}, "join"),
          *drawn("Bore base", "XY", rectangle([0, 0], [16, 16]), offset=3), *drawn("Bore top", "XY", rectangle([0, 8], [18, 11]), offset=33),
          solid("loft", "Duct bore", {"sections": [{"sketch": "Bore base"}, {"sketch": "Bore top"}], "targets": ["Fan duct"]}, "cut"),
          box("Inlet", ["inlet_size", "inlet_size", "flange_thickness"], [-16, -16, 0], "cut"),
          hole("Screw", [-21, -21, 3], "screw_hole_diameter"),
          row("Screws", ["Screw"], 2, "screw_spacing", second=(2, "screw_spacing"))])

    # H3 (118). A phone stand: one side drawn and pushed 70, with two windows.
    part("phone-stand", "stand 70 wide drawn from its side: a foot 80 deep and 5 thick, a leaning back and a lip, with a cable slot and a window",
         dict(stand_width=70, foot_depth=80, foot_thickness=5, lip_height=15, window_size=40, window_radius=6, slot_width=14, lip_radius=2),
         {"extrude": 1, "cut": 2, "fillet": 2},
         [*drawn("Side", "YZ", lines([(0, 0), (80, 0), (80, 5), (74, 5), (100, 85), (95, 87), (68, 5), (5, 5), (5, 15), (0, 15)])),
          {"command": "solid.extrude", "params": {"distance": "stand_width", "body_name": "Phone stand"}},
          box("Cable slot", ["slot_width", 30, 30], [28, -5, 5], "cut"),
          box("Window", ["window_size", "window_size", 20], [15, 15, -5], "cut"),
          round_("Window corners", [[15, 15, 2.5], [55, 15, 2.5], [55, 55, 2.5], [15, 55, 2.5]], "window_radius"),
          round_("Lip top", [[10, 0, 15], [60, 0, 15]], "lip_radius")])

    # H4 (119). A bottle cap: 24 grip ribs, and an inside thread.
    part("bottle-cap", "cap 34 across and 18 high with 24 grip ribs, a rounded top edge and a modelled M30x3 inside thread",
         dict(cap_diameter=34, cap_height=18, bore_diameter=27, bore_depth=15.5, edge_radius=1.5, rib_width=1.6, rib_height=14, rib_count=24),
         {"extrude": 2, "fillet": 1, "pattern": 1, "hole": 1, "thread": 1},
         [rod("Cap", "cap_diameter", "cap_height", [0, 0, 0], body_name="Bottle cap"),
          round_("Top edge", [[17, 0, 18]], "edge_radius"),
          box("Grip rib", [2, "rib_width", "rib_height"], [16.2, -0.8, 0], "join"),
          ring("Grip", ["Grip rib"], 24),
          hole("Bore", [0, 0, 0], "bore_diameter", depth="bore_depth", direction=[0, 0, 1]),
          solid("thread", "Thread", {"face": [13.5, 0, 7], "designation": "M30x3", "modeled": True})])

    # H5 (120). A hose barb: a hexagon, turned barbs above it and a grooved spigot below.
    part("hose-barb", "fitting with a 22 hexagon, four barbs for a 12 hose, a 16 spigot with an O-ring groove, and a stepped bore",
         dict(across_flats=22, hexagon_height=8, spigot_diameter=16, groove_width=2.4, bore_diameter=8, counterbore_diameter=11, counterbore_depth=10,
              tip_chamfer=1, barb_diameter=14.4),
         {"extrude": 2, "revolve": 2, "hole": 2, "chamfer": 1},
         [*drawn("Hexagon", "XY", lines([polar(11 / math.cos(math.pi / 6), 60 * k) for k in range(6)]), offset=6),
          {"command": "solid.extrude", "params": {"distance": "hexagon_height", "body_name": "Hose barb"}},
          *drawn("Barb profile", UP, lines([(0, 14), (6, 14), *[p for k in range(4) for p in ((6, 16 + 5 * k), (7.2, 16 + 5 * k))], (6, 36), (0, 36)])),
          turn("Barbs"),
          rod("Spigot", "spigot_diameter", 12, [0, 0, -6], operation="join"),
          *drawn("Groove profile", UP, lines([(6.6, -2), (9, -2), (9, 0.4), (6.6, 0.4)])), turn("O-ring groove", operation="cut"),
          hole("Bore", [0, 0, -6], "bore_diameter"),
          hole("Counterbore", [0, 0, -6], "counterbore_diameter", depth="counterbore_depth"),
          chamfer("Spigot tip", [[8, 0, -6]], "tip_chamfer")])

    # H6 (121). A box's lid: a lip with four snap hooks, and six vents.
    hook = lines([(0, 2), (2, 2), (2, 9), (3.2, 10), (2, 12), (0, 12)])
    part("lid-snap-hooks", "lid 90 x 60 x 2 with rounded corners, a 2 mm lip inside its edge, four snap hooks on the lip and six vents",
         dict(lid_length=90, lid_width=60, lid_thickness=2, corner_radius=5, lip_height=3, hook_width=10, hook_spacing=30, vent_width=3, vent_length=20,
              vent_count=6, vent_spacing=7),
         {"extrude": 4, "fillet": 1, "cut": 2, "pattern": 2},
         [box("Lid", ["lid_length", "lid_width", "lid_thickness"], [0, 0, 0], body_name="Snap lid"),
          round_("Corners", [[0, 0, 1], [90, 0, 1], [90, 60, 1], [0, 60, 1]], "corner_radius"),
          box("Lip", [82, 52, "lip_height"], [4, 4, 2], "join"), box("Lip inside", [78, 48, "lip_height"], [6, 6, 2], "cut"),
          *drawn("Hook 1 sketch", {"origin": [30, 6, 0], "x_dir": [0, -1, 0], "y_dir": [0, 0, 1]}, hook), push("Hook 1", "hook_width", direction="symmetric"),
          *drawn("Hook 2 sketch", {"origin": [30, 54, 0], "x_dir": [0, 1, 0], "y_dir": [0, 0, 1]}, hook), push("Hook 2", "hook_width", direction="symmetric"),
          row("Hooks", ["Hook 1", "Hook 2"], 2, "hook_spacing"),
          box("Vent", ["vent_width", "vent_length", 10], [26, 20, -2], "cut"),
          row("Vents", ["Vent"], 6, "vent_spacing")])

    # H7 (122). A cable chain's link: a round-ended block hollowed by three boxes, two pins, a pin hole.
    along = [0, 1, 0]
    part("cable-chain-link", "chain link 24 wide and 16 high between two round ends 24 apart, open through its length, with pins at one end and holes at the other",
         dict(link_width=24, link_height=16, pitch=24, channel_width=18, channel_height=11, pin_diameter=6, pin_length=2.5, pin_hole_diameter=6.4),
         {"extrude": 5, "cut": 3, "hole": 1},
         [box("Block", ["pitch", "link_width", "link_height"], [0, 0, 0], body_name="Chain link"),
          rod("Round end 1", "link_height", "link_width", [0, 0, 8], along, "join"), rod("Round end 2", "link_height", "link_width", [24, 0, 8], along, "join"),
          box("Channel", [60, "channel_width", "channel_height"], [-20, 3, 2.5], "cut"),
          box("Hinge room 1", [18, "channel_width", 30], [-14, 3, -5], "cut"), box("Hinge room 2", [14, "channel_width", 30], [20, 3, -5], "cut"),
          rod("Pin 1", "pin_diameter", "pin_length", [0, -2.5, 8], along, "join"), rod("Pin 2", "pin_diameter", "pin_length", [0, 24, 8], along, "join"),
          rod("Pin hole", "pin_hole_diameter", 40, [24, -5, 8], along, "cut")])

    # H8 (123). A timing gear: 20 straight-sided teeth on a disc, a hub, six holes, a grub screw's hole.
    root, tip = 17, 22  # where a tooth starts, inside the disc, and ends
    part("timing-gear", "gear of 20 straight-sided teeth, 44 across the tips and 35 at the disc, 10 thick, with an 18 hub, an 8 bore and six 5 mm holes",
         dict(root_diameter=35, gear_thickness=10, tooth_count=20, hub_diameter=18, hub_height=10, bore_diameter=8, lightening_hole_diameter=5,
              lightening_hole_count=6, grub_hole_diameter=3),
         {"extrude": 3, "pattern": 2, "hole": 3},
         [rod("Disc", "root_diameter", "gear_thickness", [0, 0, 0], body_name="Gear"),
          *drawn("Tooth", "XY", lines([polar(root, -5.5), polar(tip, -2.5), polar(tip, 2.5), polar(root, 5.5)])), push("Tooth", "gear_thickness"),
          ring("Teeth", ["Tooth"], 20),
          rod("Hub", "hub_diameter", "hub_height", [0, 0, 10], operation="join"),
          hole("Bore", [0, 0, 20], "bore_diameter"),
          hole("Lightening hole", [13, 0, 10], "lightening_hole_diameter"), ring("Lightening holes", ["Lightening hole"], 6),
          rod("Grub hole", "grub_hole_diameter", 12, [0, 0, 15], along, "cut")])

    # H9 (124). A ratchet wheel, its 12 teeth in one outline.
    teeth = [p for k in range(12) for p in (polar(25, 30 * k), polar(21, 30 * k + 3))]
    part("ratchet-wheel", "ratchet wheel 50 across with 12 teeth 4 deep, 8 thick, an 18 hub, an 8 mm square hole, a turned recess and three 5 mm holes",
         dict(tip_diameter=50, wheel_thickness=8, tooth_count=12, hub_diameter=18, hub_height=6, square_size=8, recess_depth=2, weight_hole_diameter=5,
              weight_hole_count=3),
         {"extrude": 2, "cut": 2, "revolve": 1, "hole": 1, "pattern": 2},
         [*drawn("Teeth", "XY", lines(teeth)), {"command": "solid.extrude", "params": {"distance": "wheel_thickness", "body_name": "Ratchet wheel"}},
          rod("Hub", "hub_diameter", "hub_height", [0, 0, 8], operation="join"),
          box("Square hole", ["square_size", "square_size", 40], [-4, -4, -5], "cut"),
          *drawn("Recess sketch", UP, lines([(8, 0), (17.5, 0), (17.5, 2), (8, 2)])), turn("Recess", operation="cut"),
          rod("Weight hole", "weight_hole_diameter", 30, [13.2, 0, -5], operation="cut"), ring("Weight holes", ["Weight hole"], 3)])

    # H10 (125). A spool's adapter, turned about Y, with a slit barrel.
    part("spool-adapter", "turned adapter: a 70 flange 4 thick, a slit barrel 50 across and 25 high, a 10 bore in a 30 boss, and six 6 mm holes",
         dict(flange_diameter=70, flange_thickness=4, barrel_diameter=50, barrel_height=25, boss_diameter=30, bore_diameter=10, flange_hole_diameter=6,
              flange_hole_count=6, slit_width=3, tip_chamfer=1),
         {"revolve": 1, "hole": 1, "pattern": 2, "cut": 1, "chamfer": 1},
         [*drawn("Adapter profile", "XY", lines([(5, 0), (35, 0), (35, 4), (25, 4), (25, 29), (22, 29), (22, 4), (15, 4), (15, 11), (11, 11), (11, 4), (5, 4)])),
          {"command": "solid.revolve", "params": {"axis": "Y", "name": "Adapter", "operation": "new", "body_name": "Spool adapter"}},
          hole("Flange hole", [30, 4, 0], "flange_hole_diameter"), ring("Flange holes", ["Flange hole"], 6, "Y"),
          box("Slit", ["slit_width", 18, 60], [-1.5, 14, -30], "cut"), ring("Slits", ["Slit"], 2, "Y"),
          chamfer("Barrel tip", [[13.507558, 29, 21.036775], [-21.422219, 29, 12.887534], [13.507558, 29, -21.036775], [-21.422219, 29, -12.887534]], "tip_chamfer")])

    # H11 (126). A manifold: a long blind gallery met by counterbored ports and blind cross holes.
    part("manifold", "block 80 x 40 x 30 with a 10 gallery 70 deep, three counterbored ports into it, two cross holes and two bolt holes",
         dict(block_length=80, block_width=40, block_height=30, gallery_diameter=10, gallery_depth=70, port_diameter=6, counterbore_diameter=11,
              counterbore_depth=2, port_count=3, port_spacing=20, cross_diameter=5, bolt_hole_diameter=6.5, bolt_spacing=66),
         {"extrude": 1, "hole": 4, "pattern": 3},
         [box("Block", ["block_length", "block_width", "block_height"], [-40, -20, 0], body_name="Manifold"),
          hole("Gallery", [-40, 0, 12], "gallery_diameter", depth="gallery_depth", direction=[1, 0, 0], tip_angle=118),
          hole("Port", [-25, 0, 30], "port_diameter", depth=18, direction=[0, 0, -1], type="counterbore", cb_diameter="counterbore_diameter", cb_depth="counterbore_depth"),
          row("Ports", ["Port"], 3, "port_spacing"),
          hole("Cross", [-15, -20, 12], "cross_diameter", depth=20, direction=[0, 1, 0]), row("Crosses", ["Cross"], 2, 20),
          hole("Bolt", [-33, 14, 30], "bolt_hole_diameter"), row("Bolts", ["Bolt"], 2, "bolt_spacing")])

    # H12 (127). A ball joint's socket, slit four ways.
    part("ball-socket", "socket 28 across and 24 high with room for a 20 ball, four 2 mm slits, a screw hole and a chamfered foot",
         dict(socket_diameter=28, socket_height=24, ball_diameter=20, slit_width=2, slit_depth=12, screw_hole_diameter=6.6, foot_chamfer=2),
         {"extrude": 1, "revolve": 1, "cut": 1, "pattern": 1, "hole": 1, "chamfer": 1},
         [rod("Socket", "socket_diameter", "socket_height", [0, 0, 0], body_name="Ball socket"),
          solid("sphere", "Ball room", {"center": [0, 0, 17], "diameter": "ball_diameter"}, "cut"),
          box("Slit", [40, "slit_width", "slit_depth"], [0, -1, 12], "cut"), ring("Slits", ["Slit"], 4),
          hole("Hole", [0, 0, 0], "screw_hole_diameter", depth=10, direction=[0, 0, 1]),
          chamfer("Foot", [[14, 0, 0]], "foot_chamfer")])

    # H13 (128). A block rounded all over: nothing of its box's edges is left.
    part("pebble", "block 70 x 40 x 20 with its corners rounded by 15 and both rims by 8",
         dict(pebble_length=70, pebble_width=40, pebble_height=20, corner_radius=15, rim_radius=8),
         {"extrude": 1, "fillet": 2},
         [box("Block", ["pebble_length", "pebble_width", "pebble_height"], [-35, -20, 0], body_name="Pebble"),
          round_("Corners", corners(35, 20, 10), "corner_radius"), round_("Rims", [[0, -20, 0], [0, -20, 20]], "rim_radius")])

    # H14 (129). A row of round-ended slots.
    part("slots-row", "plate 80 x 40 x 3 with eight round-ended slots 3 wide, 8 apart",
         dict(plate_length=80, plate_width=40, plate_thickness=3, slot_width=3, slot_count=8, slot_spacing=8),
         {"extrude": 1, "cut": 1, "pattern": 1},
         [box("Plate", ["plate_length", "plate_width", "plate_thickness"], [-40, -20, 0], body_name="Vent plate"),
          *drawn("Slot", "XY", {"command": "sketch.slot.center_to_center", "params": {"p0": [-28, -8.5], "p1": [-28, 8.5], "width": 3}}, offset=3),
          push("Slot", -3, "cut"), row("Slots", ["Slot"], 8, "slot_spacing")])

    # H15 (130). A plate with a narrow tab bent up from its edge.
    part("sheet-tab", "plate 37 x 40 x 1.5 with a tab 12 wide bent up at its edge, 25 high, 3 outside radius",
         dict(plate_length=37, plate_width=40, sheet_thickness=1.5, tab_width=12, tab_height=25, bend_radius=3),
         {"extrude": 2},
         [box("Plate", ["plate_length", "plate_width", "sheet_thickness"], [-20, -20, 0], body_name="Bent plate"),
          *drawn("Tab", {"origin": [0, 6, 0], "x_dir": [1, 0, 0], "y_dir": [0, 0, 1]}, lines([(16, 0), (17, 0)], closed=False), arc((17, 3), (17, 0), (20, 3), False),
                 lines([(20, 3), (20, 25), (18.5, 25), (18.5, 3)], closed=False), arc((17, 3), (18.5, 3), (17, 1.5), True),
                 lines([(17, 1.5), (16, 1.5), (16, 0)], closed=False)),
          push("Tab", "tab_width")])

    # H16 (131). A shelled tray with two drafted screw posts.
    part("posts-in-tray", "tray 60 x 40 x 20 with 2 mm walls and two drafted posts 14 high, each with a 2.5 pilot hole",
         dict(tray_length=60, tray_width=40, tray_height=20, corner_radius=6, wall_thickness=2, post_diameter=7.6, pilot_diameter=2.5, pilot_depth=12, post_spacing=42),
         {"extrude": 2, "shell": 1, "hole": 1, "pattern": 1},
         [*drawn("Case", "XY", *rounded(30, 20, 6)), {"command": "solid.extrude", "params": {"distance": "tray_height", "body_name": "Tray", "name": "Case"}},
          solid("shell", "Shell", {"faces": [[0, 0, 20]], "thickness": "wall_thickness"}),
          *drawn("Post", "XY", {"command": "sketch.circle.center", "params": {"center": [-21, -11], "radius": 3.8}}, offset=1.5), push("Post", 14, taper=-1),
          hole("Pilot", [-21, -11, 15.5], "pilot_diameter", depth="pilot_depth"), row("Posts", ["Post", "Pilot"], 2, "post_spacing")])

    # H17 (132). A screw with a left-hand thread.
    part("thread-m8-lh", "screw with a 14 round head 5 high and a 25 shank with a modelled left-hand M8 thread",
         dict(head_diameter=14, head_height=5, shank_diameter=8, shank_length=25),
         {"extrude": 2, "thread": 1},
         [rod("Head", "head_diameter", "head_height", [0, 0, 0], body_name="Screw"), rod("Shank", "shank_diameter", "shank_length", [0, 0, 5], operation="join"),
          solid("thread", "Thread", {"face": [4, 0, 20], "designation": "M8x1.25-LH", "modeled": True})])

    # H18 (133). A crank: two bosses at two heights and a tapered arm that nothing else is square to.
    part("v-crank", "crank 80 between centres: a 28 hub and a 16 pin boss 6 higher, joined by a tapered arm 8 thick",
         dict(hub_diameter=28, hub_height=20, arm_thickness=8, arm_length=80, boss_diameter=16, bore_diameter=12, pin_hole_diameter=6),
         {"extrude": 3, "hole": 2},
         [rod("Hub", "hub_diameter", "hub_height", [0, 0, 0], body_name="Crank"),
          *drawn("Arm", "XY", lines([(0, 9), (80, 7), (80, -7), (0, -9)]), offset=6), push("Arm", "arm_thickness"),
          rod("Pin boss", "boss_diameter", "hub_height", [80, 0, 6], operation="join"),
          hole("Bore", [0, 0, 20], "bore_diameter"), hole("Pin hole", [80, 0, 26], "pin_hole_diameter")])

    # H19 (134). A caster's fork: legs whose sides touch the round at their end.
    x, z = 8.893711, -39.379096  # where a line from (15, 0) touches the circle of 9 about (0, -38)
    part("caster-fork", "fork: a 44 square plate 4 thick with rounded corners and four bolt holes, and two legs 4 thick, 20 apart, with an 8 axle hole",
         dict(plate_size=44, plate_thickness=4, corner_radius=5, leg_thickness=4, leg_radius=9, axle_hole_diameter=8, axle_height=38, bolt_hole_diameter=4.5,
              bolt_spacing=33),
         {"extrude": 2, "fillet": 1, "pattern": 2, "hole": 2},
         [box("Plate", ["plate_size", "plate_size", "plate_thickness"], [-22, -22, 0], body_name="Caster fork"),
          round_("Plate corners", corners(22, 22, 2), "corner_radius"),
          *drawn("Leg sketch", {"origin": [10, 0, 0], "x_dir": [0, 1, 0], "y_dir": [0, 0, 1]}, lines([(-x, z), (-15, 0), (15, 0), (x, z)], closed=False),
                 arc((0, -38), (-x, z), (x, z), False)),
          push("Leg", "leg_thickness"), row("Legs", ["Leg"], 2, 24, dir1=(-1, 0, 0)),
          rod("Axle hole", "axle_hole_diameter", 60, [-30, 0, -38], [1, 0, 0], "cut"),
          hole("Bolt", [-16.5, -16.5, 4], "bolt_hole_diameter"), row("Bolts", ["Bolt"], 2, "bolt_spacing", second=(2, "bolt_spacing"))])
