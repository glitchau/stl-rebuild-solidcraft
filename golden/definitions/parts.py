"""The golden parts' definitions: SolidCraft parts drawn the way a designer would, each with the
design dimensions a good rebuild should give back as parameters and the features it was made from.

These only define parts. The parts the tests use are frozen in the stl-rebuild-goldens repository
(golden/originals) and never change; `python -I golden/freeze.py` adds parts defined here that
aren't frozen yet. Editing a part that is already frozen changes nothing: define a corrected one
under a new name instead. `python -I golden/definitions/parts.py` lists the parts.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def P(name, value, comment=''):
    return {"command": "parameters.add", "params": {"name": name, "expression": str(value), "comment": comment}}


PARTS = {}


def part(name, what, dims, features, steps, bodies=1):
    """`bodies`: how many separate bodies the part is (more than one: tier G)."""
    PARTS[name] = {"what": what, "dims": dims, "features": features, "bodies": bodies,
                   "steps": [P(k, v) for k, v in dims.items()] + steps}


# 1. A mounting plate: rounded corners, four bolt holes in a pattern, a centre bore.
part("mount-plate", "plate with rounded corners, 2x2 bolt-hole pattern and a centre bore",
     {"plate_length": 90, "plate_width": 60, "plate_thickness": 6, "corner_radius": 6,
      "bolt_hole_diameter": 5.5, "bolt_inset": 8, "bore_diameter": 22},
     {"extrude": 1, "fillet": 1, "hole": 2, "pattern": 1},
     [
         {"command": "solid.box", "params": {"length": "plate_length", "width": "plate_width", "height": "plate_thickness", "body_name": "Mount plate"}},
         {"command": "solid.fillet", "params": {"edges": [[0, 0, 3], [90, 0, 3], [90, 60, 3], [0, 60, 3]], "radius": "corner_radius", "tangent_chain": False}},
         {"command": "solid.hole", "params": {"position": [8, 8, 6], "diameter": "bolt_hole_diameter", "extent": "through_all"}},
         {"command": "solid.pattern.rectangular", "params": {"features": ["Hole1"], "dir1": [1, 0, 0], "count1": 2, "spacing1": "plate_length - 2 * bolt_inset",
                                                            "dir2": [0, 1, 0], "count2": 2, "spacing2": "plate_width - 2 * bolt_inset"}},
         {"command": "solid.hole", "params": {"position": [45, 30, 6], "diameter": "bore_diameter", "extent": "through_all"}},
     ])

# 2. An L bracket: bent-plate profile with an inside bend radius, two holes in each leg.
part("l-bracket", "L bracket with an inside bend fillet and two holes in each leg",
     {"bracket_width": 40, "base_length": 50, "upright_height": 45, "bracket_thickness": 5,
      "bend_radius": 4, "base_hole_diameter": 6.5, "upright_hole_diameter": 5.5},
     {"extrude": 1, "fillet": 1, "hole": 4},
     [
         {"command": "sketch.create", "params": {"plane": "YZ", "name": "Bracket profile"}},
         {"command": "sketch.line", "params": {"points": [[0, 0], [50, 0], [50, 5], [5, 5], [5, 45], [0, 45]], "closed": True}},
         {"command": "sketch.finish", "params": {}},
         {"command": "solid.extrude", "params": {"distance": "bracket_width", "body_name": "L bracket"}},
         {"command": "solid.fillet", "params": {"edges": [[20, 5, 5]], "radius": "bend_radius"}},
         {"command": "solid.hole", "params": {"position": [10, 32, 5], "diameter": "base_hole_diameter", "extent": "through_all"}},
         {"command": "solid.hole", "params": {"position": [30, 32, 5], "diameter": "base_hole_diameter", "extent": "through_all"}},
         {"command": "solid.hole", "params": {"position": [10, 5, 30], "diameter": "upright_hole_diameter", "extent": "through_all"}},
         {"command": "solid.hole", "params": {"position": [30, 5, 30], "diameter": "upright_hole_diameter", "extent": "through_all"}},
     ])

# 3. A flanged bushing: turned, with a chamfered bore and four flange holes.
part("flanged-bushing", "turned bushing with a flange, chamfered bore and four flange holes",
     {"flange_diameter": 44, "flange_thickness": 5, "body_diameter": 24, "body_length": 20,
      "bore_diameter": 14, "flange_hole_diameter": 4.5, "bore_chamfer": 1},
     {"revolve": 1, "chamfer": 1, "hole": 1, "pattern": 1},
     [
         {"command": "sketch.create", "params": {"plane": "XY", "name": "Bushing profile"}},
         {"command": "sketch.line", "params": {"points": [[7, 0], [22, 0], [22, 5], [12, 5], [12, 25], [7, 25]], "closed": True}},
         {"command": "sketch.finish", "params": {}},
         {"command": "solid.revolve", "params": {"axis": "Y", "body_name": "Flanged bushing"}},
         {"command": "solid.chamfer", "params": {"edges": [[7, 25, 0]], "distance": "bore_chamfer"}},
         {"command": "solid.hole", "params": {"position": [17, 5, 0], "diameter": "flange_hole_diameter", "extent": "through_all"}},
         {"command": "solid.pattern.circular", "params": {"features": ["Hole1"], "axis": "Y", "count": 4}},
     ])

# 4. A V-belt pulley: turned, with a groove, a hub and a bore.
part("v-pulley", "turned V pulley with a 40 degree groove, a hub on one side and a bore",
     {"pulley_diameter": 50, "rim_width": 14, "hub_diameter": 20, "hub_length": 8,
      "bore_diameter": 8, "groove_depth": 8},
     {"revolve": 1},
     [
         {"command": "sketch.create", "params": {"plane": "XY", "name": "Pulley profile"}},
         {"command": "sketch.line", "params": {"points": [[4, 0], [25, 0], [25, 2], [17, 4.912], [17, 9.088], [25, 12], [25, 14],
                                                          [10, 14], [10, 22], [4, 22]], "closed": True}},
         {"command": "sketch.finish", "params": {}},
         {"command": "solid.revolve", "params": {"axis": "Y", "body_name": "V pulley"}},
     ])

# 5. A stepped shaft: three diameters, chamfered ends, a fillet at one shoulder.
part("stepped-shaft", "turned shaft with three diameters, chamfered ends and a shoulder fillet",
     {"d1": 20, "l1": 30, "d2": 16, "l2": 40, "d3": 12, "l3": 25, "end_chamfer": 1, "shoulder_radius": 1.5},
     {"revolve": 1, "chamfer": 2, "fillet": 1},
     [
         {"command": "sketch.create", "params": {"plane": "XY", "name": "Shaft profile"}},
         {"command": "sketch.line", "params": {"points": [[0, 0], [10, 0], [10, 30], [8, 30], [8, 70], [6, 70], [6, 95], [0, 95]], "closed": True}},
         {"command": "sketch.finish", "params": {}},
         {"command": "solid.revolve", "params": {"axis": "Y", "body_name": "Stepped shaft"}},
         {"command": "solid.chamfer", "params": {"edges": [[10, 0, 0]], "distance": "end_chamfer"}},
         {"command": "solid.chamfer", "params": {"edges": [[6, 95, 0]], "distance": "end_chamfer"}},
         {"command": "solid.fillet", "params": {"edges": [[8, 30, 0]], "radius": "shoulder_radius"}},
     ])

# 6. A pillow block: base with two bolt holes, a round-topped tower with a horizontal bore.
part("pillow-block", "base with two bolt holes and a round-topped tower with a horizontal bore",
     {"base_length": 80, "base_depth": 30, "base_height": 10, "tower_width": 36, "bore_height": 28,
      "bore_diameter": 16, "bolt_hole_diameter": 8.5, "bolt_spacing": 62},
     {"extrude": 1, "hole": 3},
     [
         {"command": "sketch.create", "params": {"plane": "XZ", "name": "Block profile"}},
         {"command": "sketch.line", "params": {"points": [[-40, 0], [40, 0], [40, -10], [18, -10], [18, -28]], "closed": False}},
         {"command": "sketch.arc.center_point", "params": {"center": [0, -28], "start": [18, -28], "end": [-18, -28], "clockwise": True}},
         {"command": "sketch.line", "params": {"points": [[-18, -28], [-18, -10], [-40, -10], [-40, 0]], "closed": False}},
         {"command": "sketch.finish", "params": {}},
         {"command": "solid.extrude", "params": {"distance": "base_depth", "body_name": "Pillow block"}},
         {"command": "solid.hole", "params": {"position": [0, 0, 28], "diameter": "bore_diameter", "extent": "through_all"}},
         {"command": "solid.hole", "params": {"position": [-31, 15, 10], "diameter": "bolt_hole_diameter", "extent": "through_all"}},
         {"command": "solid.hole", "params": {"position": [31, 15, 10], "diameter": "bolt_hole_diameter", "extent": "through_all"}},
     ])

# 7. A clamp block: split by a slot, a cross bore, a clamping screw hole across the slot.
part("clamp-block", "block with a shaft bore, a slot that splits it and a counterbored clamp screw across the slot",
     {"block_length": 50, "block_depth": 30, "block_height": 40, "bore_diameter": 12, "slot_width": 2,
      "screw_diameter": 5.5, "counterbore_diameter": 10, "counterbore_depth": 5, "edge_chamfer": 1},
     {"extrude": 2, "hole": 2, "chamfer": 1},
     [
         {"command": "solid.box", "params": {"length": "block_length", "width": "block_depth", "height": "block_height", "body_name": "Clamp block"}},
         {"command": "solid.chamfer", "params": {"edges": [[25, 0, 40], [25, 30, 40]], "distance": "edge_chamfer", "tangent_chain": False}},
         {"command": "solid.hole", "params": {"position": [25, 0, 20], "diameter": "bore_diameter", "extent": "through_all"}},
         {"command": "solid.box", "params": {"length": "slot_width", "width": "block_depth", "height": "block_height / 2",
                                             "corner": ["block_length / 2 - slot_width / 2", 0, "block_height / 2"], "operation": "cut"}},
         {"command": "solid.hole", "params": {"position": [50, 15, 32], "diameter": "screw_diameter", "type": "counterbore",
                                              "cb_diameter": "counterbore_diameter", "cb_depth": "counterbore_depth", "extent": "through_all"}},
     ])

# 8. A hex standoff: hexagonal prism, through hole, chamfered ends.
part("hex-standoff", "hexagonal standoff, 10 mm across flats, with a through hole and chamfered ends",
     {"across_flats": 10, "standoff_length": 20, "hole_diameter": 4.2, "end_chamfer": 0.5},
     {"extrude": 1, "hole": 1, "chamfer": 2},
     [
         {"command": "sketch.create", "params": {"plane": "XY", "name": "Hexagon"}},
         {"command": "sketch.line", "params": {"points": [[5.773503, 0], [2.886751, 5], [-2.886751, 5], [-5.773503, 0], [-2.886751, -5], [2.886751, -5]], "closed": True}},
         {"command": "sketch.finish", "params": {}},
         {"command": "solid.extrude", "params": {"distance": "standoff_length", "body_name": "Hex standoff"}},
         {"command": "solid.chamfer", "params": {"edges": [[0, 5, 20]], "distance": "end_chamfer"}},
         {"command": "solid.chamfer", "params": {"edges": [[0, 5, 0]], "distance": "end_chamfer"}},
         {"command": "solid.hole", "params": {"position": [0, 0, 20], "diameter": "hole_diameter", "extent": "through_all"}},
     ])

# 9. A slotted link: a rounded-end bar with a hole at each end and a slot between.
part("slotted-link", "rounded-end link bar with a hole at each end and an adjustment slot",
     {"link_centres": 80, "link_width": 20, "link_thickness": 6, "end_hole_diameter": 8,
      "slot_width": 6, "slot_length": 30},
     {"extrude": 2, "hole": 2},
     [
         {"command": "sketch.create", "params": {"plane": "XY", "name": "Link outline"}},
         {"command": "sketch.line", "params": {"points": [[0, -10], [80, -10]], "closed": False}},
         {"command": "sketch.arc.center_point", "params": {"center": [80, 0], "start": [80, -10], "end": [80, 10]}},
         {"command": "sketch.line", "params": {"points": [[80, 10], [0, 10]], "closed": False}},
         {"command": "sketch.arc.center_point", "params": {"center": [0, 0], "start": [0, 10], "end": [0, -10]}},
         {"command": "sketch.finish", "params": {}},
         {"command": "solid.extrude", "params": {"distance": "link_thickness", "body_name": "Slotted link"}},
         {"command": "solid.hole", "params": {"position": [0, 0, 6], "diameter": "end_hole_diameter", "extent": "through_all"}},
         {"command": "solid.hole", "params": {"position": [80, 0, 6], "diameter": "end_hole_diameter", "extent": "through_all"}},
         {"command": "sketch.create", "params": {"plane": "XY", "name": "Slot outline"}},
         {"command": "sketch.line", "params": {"points": [[25, -3], [55, -3]], "closed": False}},
         {"command": "sketch.arc.center_point", "params": {"center": [55, 0], "start": [55, -3], "end": [55, 3]}},
         {"command": "sketch.line", "params": {"points": [[55, 3], [25, 3]], "closed": False}},
         {"command": "sketch.arc.center_point", "params": {"center": [25, 0], "start": [25, 3], "end": [25, -3]}},
         {"command": "sketch.finish", "params": {}},
         {"command": "solid.extrude", "params": {"distance": "link_thickness", "operation": "cut"}},
     ])

# 10. An enclosure lid: a shelled box with filleted top edges and two screw bosses inside.
part("enclosure-lid", "shelled lid, 2 mm walls, filleted top edges, two screw bosses inside",
     {"lid_length": 80, "lid_width": 50, "lid_height": 15, "wall_thickness": 2, "top_radius": 3,
      "boss_diameter": 7, "boss_hole_diameter": 2.5},
     {"extrude": 1, "fillet": 1, "shell": 1, "extrude_boss": 2, "hole": 2},
     [
         {"command": "solid.box", "params": {"length": "lid_length", "width": "lid_width", "height": "lid_height", "body_name": "Enclosure lid"}},
         {"command": "solid.fillet", "params": {"edges": [[40, 0, 15]], "radius": "top_radius"}},
         {"command": "solid.shell", "params": {"faces": [[40, 25, 0]], "thickness": "wall_thickness"}},
         {"command": "solid.cylinder", "params": {"diameter": "boss_diameter", "height": 13, "base": [10, 25, 0], "operation": "join"}},
         {"command": "solid.cylinder", "params": {"diameter": "boss_diameter", "height": 13, "base": [70, 25, 0], "operation": "join"}},
         {"command": "solid.hole", "params": {"position": [10, 25, 0], "diameter": "boss_hole_diameter", "depth": 10}},
         {"command": "solid.hole", "params": {"position": [70, 25, 0], "diameter": "boss_hole_diameter", "depth": 10}},
     ])


# 11-13: parts like the user's second_box (an open rack: walls with rounded top edges and long
# slots, ribs with V notches, round rails across the top).

# 11. A U channel: base plate, two walls with rounded top edges, a slot through both walls.
part("u-channel", "U channel with rounded wall tops, a long slot through both walls and four base holes",
     {"channel_width": 80, "channel_length": 120, "base_thickness": 4, "wall_thickness": 4, "wall_height": 40,
      "top_radius": 1.5, "slot_width": 6, "slot_length": 80, "base_hole_diameter": 4},
     {"extrude": 3, "fillet": 1, "slot": 1, "hole": 1, "pattern": 1},
     [
         {"command": "solid.box", "params": {"length": "channel_width", "width": "channel_length", "height": "base_thickness", "corner": [-40, 0, 0], "body_name": "U channel"}},
         {"command": "solid.box", "params": {"length": "wall_thickness", "width": "channel_length", "height": "wall_height", "corner": [-40, 0, 0], "operation": "join"}},
         {"command": "solid.box", "params": {"length": "wall_thickness", "width": "channel_length", "height": "wall_height", "corner": [36, 0, 0], "operation": "join"}},
         {"command": "solid.fillet", "params": {"edges": [[-40, 60, 40], [-36, 60, 40], [36, 60, 40], [40, 60, 40]], "radius": "top_radius", "tangent_chain": False}},
         {"command": "sketch.create", "params": {"plane": "YZ", "name": "Slot"}},
         {"command": "sketch.line", "params": {"points": [[20, 15], [100, 15]], "closed": False}},
         {"command": "sketch.arc.center_point", "params": {"center": [100, 18], "start": [100, 15], "end": [100, 21]}},
         {"command": "sketch.line", "params": {"points": [[100, 21], [20, 21]], "closed": False}},
         {"command": "sketch.arc.center_point", "params": {"center": [20, 18], "start": [20, 21], "end": [20, 15]}},
         {"command": "sketch.finish", "params": {}},
         {"command": "solid.extrude", "params": {"distance": 100, "direction": "symmetric", "operation": "cut"}},
         {"command": "solid.hole", "params": {"position": [-20, 20, 4], "diameter": "base_hole_diameter", "extent": "through_all"}},
         {"command": "solid.pattern.rectangular", "params": {"features": ["Hole1"], "dir1": [1, 0, 0], "count1": 2, "spacing1": 40,
                                                            "dir2": [0, 1, 0], "count2": 2, "spacing2": 80}},
     ])

# 12. A ribbed tray: base plate with three cross ribs, each with a V notch from the top.
part("ribbed-tray", "base plate with three cross ribs, each with a V notch cut from the top",
     {"tray_length": 100, "tray_width": 60, "base_thickness": 4, "rib_thickness": 4, "rib_height": 30, "notch_depth": 18},
     {"extrude": 4, "cut": 1},
     [
         {"command": "solid.box", "params": {"length": "tray_length", "width": "tray_width", "height": "base_thickness", "body_name": "Ribbed tray"}},
         {"command": "solid.box", "params": {"length": "tray_length", "width": "rib_thickness", "height": "rib_height", "corner": [0, 8, 0], "operation": "join"}},
         {"command": "solid.box", "params": {"length": "tray_length", "width": "rib_thickness", "height": "rib_height", "corner": [0, 28, 0], "operation": "join"}},
         {"command": "solid.box", "params": {"length": "tray_length", "width": "rib_thickness", "height": "rib_height", "corner": [0, 48, 0], "operation": "join"}},
         {"command": "sketch.create", "params": {"plane": "XZ", "name": "Notch"}},
         {"command": "sketch.line", "params": {"points": [[35, -30], [65, -30], [50, -12]], "closed": True}},
         {"command": "sketch.finish", "params": {}},
         {"command": "solid.extrude", "params": {"distance": 200, "direction": "symmetric", "operation": "cut"}},
     ])

# 13. A rail frame: base plate, two walls with windows, round rails across their tops.
part("rail-frame", "base plate and two walls with windows, joined by three round rails across their tops",
     {"frame_width": 60, "frame_length": 100, "base_thickness": 5, "wall_thickness": 4, "wall_height": 40,
      "rail_diameter": 6, "window_length": 20, "window_height": 18},
     {"extrude": 3, "rail": 3, "window": 1},
     [
         {"command": "solid.box", "params": {"length": "frame_width", "width": "frame_length", "height": "base_thickness", "body_name": "Rail frame"}},
         {"command": "solid.box", "params": {"length": "wall_thickness", "width": "frame_length", "height": "wall_height", "operation": "join"}},
         {"command": "solid.box", "params": {"length": "wall_thickness", "width": "frame_length", "height": "wall_height", "corner": [56, 0, 0], "operation": "join"}},
         {"command": "solid.cylinder", "params": {"diameter": "rail_diameter", "height": "frame_width", "base": [0, 20, 40], "axis": "X", "operation": "join"}},
         {"command": "solid.cylinder", "params": {"diameter": "rail_diameter", "height": "frame_width", "base": [0, 50, 40], "axis": "X", "operation": "join"}},
         {"command": "solid.cylinder", "params": {"diameter": "rail_diameter", "height": "frame_width", "base": [0, 80, 40], "axis": "X", "operation": "join"}},
         {"command": "solid.box", "params": {"length": 80, "width": "window_length", "height": "window_height", "corner": [-10, 25, 12], "operation": "cut"}},
         {"command": "solid.box", "params": {"length": 80, "width": "window_length", "height": "window_height", "corner": [-10, 55, 12], "operation": "cut"}},
     ])


# 14. An arch rack: a U channel with three arches of round bars standing on its walls.
part("arch-rack", "U channel with three arches of round bars (posts and a top rail) standing on its walls",
     {"channel_width": 80, "channel_length": 100, "base_thickness": 4, "wall_thickness": 6, "wall_height": 20,
      "bar_diameter": 6, "arch_height": 60},
     {"extrude": 3, "post": 6, "rail": 3},
     [
         {"command": "solid.box", "params": {"length": "channel_width", "width": "channel_length", "height": "base_thickness", "corner": [-40, 0, 0], "body_name": "Arch rack"}},
         {"command": "solid.box", "params": {"length": "wall_thickness", "width": "channel_length", "height": "wall_height", "corner": [-40, 0, 0], "operation": "join"}},
         {"command": "solid.box", "params": {"length": "wall_thickness", "width": "channel_length", "height": "wall_height", "corner": [34, 0, 0], "operation": "join"}},
     ] + [step for y in (20, 50, 80) for step in [
         {"command": "solid.cylinder", "params": {"diameter": "bar_diameter", "height": 40, "base": [-37, y, 20], "operation": "join"}},
         {"command": "solid.cylinder", "params": {"diameter": "bar_diameter", "height": 40, "base": [37, y, 20], "operation": "join"}},
         {"command": "solid.cylinder", "params": {"diameter": "bar_diameter", "height": 74, "base": [-37, y, 60], "axis": "X", "operation": "join"}},
     ]])


# Later batches, each in a file of its own.
sys.path.insert(0, HERE)
import batch2  # noqa: E402
import batch3  # noqa: E402
import batch4  # noqa: E402
import batch5  # noqa: E402
import batch6  # noqa: E402
import batch7  # noqa: E402
import batch8  # noqa: E402
import batch9  # noqa: E402
import batch10  # noqa: E402
import batch11  # noqa: E402
import batch12  # noqa: E402
import batch13  # noqa: E402
import batch14  # noqa: E402

batch2.add(part)
batch3.add(part)
batch4.add(part)
batch5.add(part)
batch6.add(part)
batch7.add(part)
batch8.add(part)
batch9.add(part)
batch10.add(part)
batch11.add(part)
batch12.add(part)
batch13.add(part)
batch14.add(part)


def main():
    for name, p in PARTS.items():
        print(f"{name}: {p['what']}")
    print(len(PARTS), 'parts')


if __name__ == '__main__':
    main()
