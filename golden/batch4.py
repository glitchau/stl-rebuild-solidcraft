"""Golden parts 39-50: patterns of openings, thin profiles, three-way corners, fins, slopes."""


def add(part):
    # 39. A lattice plate: a grid of square windows.
    part("lattice-plate", "plate with a 3 x 3 grid of square windows",
         {"plate_size": 80, "plate_thickness": 4, "window_size": 16, "window_pitch": 24},
         {"extrude": 1, "pocket": 1, "pattern": 1},
         [
             {"command": "solid.box", "params": {"length": "plate_size", "width": "plate_size", "height": "plate_thickness", "body_name": "Lattice plate"}},
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Window"}},
             {"command": "sketch.line", "params": {"points": [[8, 8], [24, 8], [24, 24], [8, 24]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": 10, "operation": "cut", "name": "Window cut"}},
             {"command": "solid.pattern.rectangular", "params": {"features": ["Window cut"], "dir1": [1, 0, 0], "count1": 3, "spacing1": "window_pitch",
                                                                "dir2": [0, 1, 0], "count2": 3, "spacing2": "window_pitch"}},
         ])

    # 40. A slotted disc: radial slots in a circular pattern.
    part("slotted-disc", "disc with six radial slots round a centre hole",
         {"disc_diameter": 80, "disc_thickness": 5, "slot_width": 6, "slot_length": 16, "centre_hole": 12},
         {"extrude": 1, "cut": 1, "pattern": 1, "hole": 1},
         [
             {"command": "solid.cylinder", "params": {"diameter": "disc_diameter", "height": "disc_thickness", "body_name": "Slotted disc"}},
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Slot"}},
             {"command": "sketch.line", "params": {"points": [[16, -3], [32, -3]], "closed": False}},
             {"command": "sketch.arc.center_point", "params": {"center": [32, 0], "start": [32, -3], "end": [32, 3]}},
             {"command": "sketch.line", "params": {"points": [[32, 3], [16, 3]], "closed": False}},
             {"command": "sketch.arc.center_point", "params": {"center": [16, 0], "start": [16, 3], "end": [16, -3]}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": 10, "operation": "cut", "name": "Slot cut"}},
             {"command": "solid.pattern.circular", "params": {"features": ["Slot cut"], "axis": "Z", "count": 6}},
             {"command": "solid.hole", "params": {"position": [0, 0, 5], "diameter": "centre_hole", "extent": "through_all"}},
         ])

    # 41. A cable clip: a split ring standing on a flat tab with a screw hole.
    part("cable-clip", "cable clip: a split ring standing on a flat tab with a screw hole",
         {"clip_inner_diameter": 10, "clip_outer_diameter": 14, "clip_width": 10, "tab_length": 30, "tab_thickness": 2, "gap": 4, "screw_hole": 4},
         {"extrude": 2, "cut": 2, "hole": 1},
         [
             {"command": "solid.box", "params": {"length": "tab_length", "width": "clip_width", "height": "tab_thickness", "corner": [-15, 0, 0], "body_name": "Cable clip"}},
             {"command": "solid.cylinder", "params": {"diameter": "clip_outer_diameter", "height": "clip_width", "base": [0, 0, 8], "axis": "Y", "operation": "join"}},
             {"command": "solid.cylinder", "params": {"diameter": "clip_inner_diameter", "height": "clip_width", "base": [0, 0, 8], "axis": "Y", "operation": "cut"}},
             {"command": "solid.box", "params": {"length": "gap", "width": 12, "height": 4, "corner": [-2, -1, 12], "operation": "cut"}},
             {"command": "solid.hole", "params": {"position": [10, 5, 2], "diameter": "screw_hole", "extent": "through_all"}},
         ])

    # 42. A three-way corner bracket: three plates meeting at a corner.
    part("corner-bracket", "three square plates meeting at a corner, a hole in each",
         {"plate_size": 40, "plate_thickness": 4, "hole_diameter": 6},
         {"extrude": 3, "hole": 3},
         [
             {"command": "solid.box", "params": {"length": "plate_size", "width": "plate_size", "height": "plate_thickness", "body_name": "Corner bracket"}},
             {"command": "solid.box", "params": {"length": "plate_size", "width": "plate_thickness", "height": "plate_size", "operation": "join"}},
             {"command": "solid.box", "params": {"length": "plate_thickness", "width": "plate_size", "height": "plate_size", "operation": "join"}},
             {"command": "solid.hole", "params": {"position": [24, 24, 4], "diameter": "hole_diameter", "extent": "through_all"}},
             {"command": "solid.hole", "params": {"position": [24, 4, 24], "diameter": "hole_diameter", "extent": "through_all"}},
             {"command": "solid.hole", "params": {"position": [4, 24, 24], "diameter": "hole_diameter", "extent": "through_all"}},
         ])

    # 43. A cross-drilled cylinder: two holes at right angles through a round bar.
    part("cross-drilled", "round bar with two holes drilled across it at right angles, at different heights",
         {"bar_diameter": 30, "bar_length": 40, "cross_hole_diameter": 8},
         {"extrude": 1, "hole": 2},
         [
             {"command": "solid.cylinder", "params": {"diameter": "bar_diameter", "height": "bar_length", "body_name": "Cross drilled"}},
             {"command": "solid.cylinder", "params": {"diameter": "cross_hole_diameter", "height": 40, "base": [-20, 0, 12], "axis": "X", "operation": "cut"}},
             {"command": "solid.cylinder", "params": {"diameter": "cross_hole_diameter", "height": 40, "base": [0, -20, 28], "axis": "Y", "operation": "cut"}},
         ])

    # 44. A wedge: a sloped top, with a hole square to the base.
    part("wedge", "wedge block with a sloped top and a hole through its base",
         {"wedge_length": 60, "wedge_width": 30, "low_height": 10, "high_height": 30, "hole_diameter": 8},
         {"extrude": 1, "hole": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XZ", "name": "Wedge profile"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, -10], [0, -30]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "wedge_width", "body_name": "Wedge"}},
             {"command": "solid.hole", "params": {"position": [45, 15, 0], "diameter": "hole_diameter", "depth": 8}},
         ])

    # 45. A rounded rectangular tube.
    part("rect-tube", "rectangular tube with rounded corners inside and out",
         {"tube_width": 40, "tube_height": 25, "tube_length": 70, "wall": 3, "outer_radius": 5},
         {"extrude": 1, "fillet": 1, "shell": 1},
         [
             {"command": "solid.box", "params": {"length": "tube_width", "width": "tube_height", "height": "tube_length", "body_name": "Rect tube"}},
             {"command": "solid.fillet", "params": {"edges": [[0, 0, 35], [40, 0, 35], [40, 25, 35], [0, 25, 35]], "radius": "outer_radius", "tangent_chain": False}},
             {"command": "solid.shell", "params": {"faces": [[20, 12.5, 70], [20, 12.5, 0]], "thickness": "wall"}},
         ])

    # 46. A grooved standoff: turned, with a relief groove, chamfers and a tapped-size hole.
    part("grooved-standoff", "turned standoff with a relief groove, chamfered ends and a tapping hole each end",
         {"standoff_diameter": 12, "standoff_length": 30, "groove_width": 2, "groove_depth": 1, "tap_hole": 4.2, "end_chamfer": 0.8},
         {"revolve": 1, "chamfer": 2, "hole": 2},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Standoff profile"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [6, 0], [6, 20], [5, 20], [5, 22], [6, 22], [6, 30], [0, 30]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.revolve", "params": {"axis": "Y", "body_name": "Grooved standoff"}},
             {"command": "solid.chamfer", "params": {"edges": [[6, 0, 0]], "distance": "end_chamfer"}},
             {"command": "solid.chamfer", "params": {"edges": [[6, 30, 0]], "distance": "end_chamfer"}},
             {"command": "solid.hole", "params": {"position": [0, 30, 0], "diameter": "tap_hole", "depth": 10}},
             {"command": "solid.hole", "params": {"position": [0, 0, 0], "diameter": "tap_hole", "depth": 10}},
         ])

    # 47. A U handle: a bent-bar profile with rounded inside corners, feet with holes.
    part("u-handle", "U-shaped handle with rounded inside corners and a screw hole in each foot",
         {"handle_span": 80, "handle_height": 30, "bar_thickness": 6, "handle_width": 12, "inner_radius": 4, "screw_hole": 4.5},
         {"extrude": 1, "fillet": 1, "hole": 2},
         [
             {"command": "sketch.create", "params": {"plane": "XZ", "name": "Handle profile"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [12, 0], [12, -24], [68, -24], [68, 0], [80, 0], [80, -6], [74, -6], [74, -30],
                                                              [6, -30], [6, -6], [0, -6]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "handle_width", "body_name": "U handle"}},
             {"command": "solid.fillet", "params": {"edges": [[12, 6, 24], [68, 6, 24]], "radius": "inner_radius", "tangent_chain": False}},
             {"command": "solid.hole", "params": {"position": [3, 6, 0], "diameter": "screw_hole", "extent": "through_all"}},
             {"command": "solid.hole", "params": {"position": [77, 6, 0], "diameter": "screw_hole", "extent": "through_all"}},
         ])

    # 48. A snap hook: a cantilever with a hook lip at its end.
    part("snap-hook", "snap-fit hook: a thin cantilever on a base with a sloped catch at its tip",
         {"base_length": 20, "beam_length": 30, "beam_thickness": 2, "hook_depth": 2, "hook_width": 8},
         {"extrude": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XZ", "name": "Hook profile"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [20, 0], [20, -6], [8, -6], [8, -34], [10, -34], [10, -36], [6, -40], [6, -6], [0, -6]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "hook_width", "body_name": "Snap hook"}},
         ])

    # 49. A heat sink: a base plate with a row of thin fins.
    part("heat-sink", "heat sink: a base plate with eight thin fins",
         {"base_length": 50, "base_width": 40, "base_thickness": 4, "fin_thickness": 2, "fin_height": 20, "fin_pitch": 6},
         {"extrude": 2, "pattern": 1},
         [
             {"command": "solid.box", "params": {"length": "base_length", "width": "base_width", "height": "base_thickness", "body_name": "Heat sink"}},
             {"command": "solid.box", "params": {"length": "fin_thickness", "width": "base_width", "height": "fin_height", "corner": [4, 0, 4], "operation": "join", "name": "Fin"}},
             {"command": "solid.pattern.rectangular", "params": {"features": ["Fin"], "dir1": [1, 0, 0], "count1": 8, "spacing1": "fin_pitch"}},
         ])

    # 50. A sloped block: a large chamfer along one top edge and a pocket in a side.
    part("sloped-block", "block with a large 45 degree chamfer along one top edge and a pocket in one side",
         {"block_length": 60, "block_width": 40, "block_height": 30, "slope": 12, "pocket_depth": 6},
         {"extrude": 1, "chamfer": 1, "pocket": 1},
         [
             {"command": "solid.box", "params": {"length": "block_length", "width": "block_width", "height": "block_height", "body_name": "Sloped block"}},
             {"command": "solid.chamfer", "params": {"edges": [[30, 0, 30]], "distance": "slope", "tangent_chain": False}},
             {"command": "solid.box", "params": {"length": 20, "width": "pocket_depth", "height": 10, "corner": [20, 34, 5], "operation": "cut"}},
         ])
