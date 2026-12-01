"""Golden parts 15-26: features the first fourteen do not have."""
import math


def add(part):
    # 15. A star plate: an outline of many straight edges at odd angles.
    star = []
    for k in range(12):
        r = 40 if k % 2 == 0 else 22
        t = math.pi * k / 6
        star.append([round(r * math.cos(t), 6), round(r * math.sin(t), 6)])
    part("star-plate", "six-pointed star plate with a centre hole",
         {"star_thickness": 6, "outer_radius": 40, "inner_radius": 22, "hole_diameter": 10},
         {"extrude": 1, "hole": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Star"}},
             {"command": "sketch.line", "params": {"points": star, "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "star_thickness", "body_name": "Star plate"}},
             {"command": "solid.hole", "params": {"position": [0, 0, 6], "diameter": "hole_diameter", "extent": "through_all"}},
         ])

    # 16. A keyhole plate: a round hole running into a slot, one opening.
    part("keyhole-plate", "plate with a keyhole opening (a round hole running into a slot) and rounded corners",
         {"plate_length": 60, "plate_width": 40, "plate_thickness": 5, "head_diameter": 10, "slot_width": 5, "corner_radius": 4},
         {"extrude": 1, "cut": 1, "fillet": 1},
         [
             {"command": "solid.box", "params": {"length": "plate_length", "width": "plate_width", "height": "plate_thickness", "body_name": "Keyhole plate"}},
             {"command": "solid.fillet", "params": {"edges": [[0, 0, 2.5], [60, 0, 2.5], [60, 40, 2.5], [0, 40, 2.5]], "radius": "corner_radius", "tangent_chain": False}},
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Keyhole"}},
             {"command": "sketch.arc.center_point", "params": {"center": [30, 14], "start": [32.5, 18.330127], "end": [27.5, 18.330127], "clockwise": True}},
             {"command": "sketch.line", "params": {"points": [[27.5, 18.330127], [27.5, 30]], "closed": False}},
             {"command": "sketch.arc.center_point", "params": {"center": [30, 30], "start": [27.5, 30], "end": [32.5, 30], "clockwise": True}},
             {"command": "sketch.line", "params": {"points": [[32.5, 30], [32.5, 18.330127]], "closed": False}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": 20, "direction": "symmetric", "operation": "cut"}},
         ])

    # 17. A countersunk mounting strip.
    part("countersunk-strip", "strip with three countersunk holes in a row",
         {"strip_length": 90, "strip_width": 20, "strip_thickness": 6, "hole_diameter": 4.5, "countersink_diameter": 9, "hole_pitch": 30},
         {"extrude": 1, "countersunk hole": 1, "pattern": 1},
         [
             {"command": "solid.box", "params": {"length": "strip_length", "width": "strip_width", "height": "strip_thickness", "body_name": "Countersunk strip"}},
             {"command": "solid.hole", "params": {"position": [15, 10, 6], "diameter": "hole_diameter", "type": "countersink", "cs_diameter": "countersink_diameter", "extent": "through_all"}},
             {"command": "solid.pattern.rectangular", "params": {"features": ["Hole1"], "dir1": [1, 0, 0], "count1": 3, "spacing1": "hole_pitch"}},
         ])

    # 18. A pocket with an island: a boss standing inside a pocket.
    part("pocket-island", "block with a rectangular pocket and a round island boss standing in it",
         {"block_length": 70, "block_width": 50, "block_height": 20, "pocket_depth": 12, "island_diameter": 14},
         {"extrude": 1, "pocket": 1, "boss": 1},
         [
             {"command": "solid.box", "params": {"length": "block_length", "width": "block_width", "height": "block_height", "body_name": "Pocket island"}},
             {"command": "solid.box", "params": {"length": 50, "width": 30, "height": "pocket_depth", "corner": [10, 10, 8], "operation": "cut"}},
             {"command": "solid.cylinder", "params": {"diameter": "island_diameter", "height": "pocket_depth", "base": [35, 25, 8], "operation": "join"}},
         ])

    # 19. A stepped block: three steps, like a staircase.
    part("stepped-block", "block with three steps down its length",
         {"block_width": 30, "step_length": 20, "step_rise": 10},
         {"extrude": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XZ", "name": "Steps"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, -10], [40, -10], [40, -20], [20, -20], [20, -30], [0, -30]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "block_width", "body_name": "Stepped block"}},
         ])

    # 20. A T-slot block: a T-shaped slot running the length of a block.
    part("t-slot-block", "block with a T slot running its length and two blind holes from the top",
         {"block_length": 80, "block_width": 40, "block_height": 30, "slot_width": 8, "slot_head_width": 16, "hole_diameter": 6},
         {"extrude": 1, "cut": 1, "hole": 2},
         [
             {"command": "solid.box", "params": {"length": "block_length", "width": "block_width", "height": "block_height", "body_name": "T-slot block"}},
             {"command": "sketch.create", "params": {"plane": "YZ", "name": "T slot"}},
             {"command": "sketch.line", "params": {"points": [[16, 30], [24, 30], [24, 22], [28, 22], [28, 14], [12, 14], [12, 22], [16, 22]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": 200, "direction": "symmetric", "operation": "cut"}},
             {"command": "solid.hole", "params": {"position": [10, 5, 30], "diameter": "hole_diameter", "depth": 12}},
             {"command": "solid.hole", "params": {"position": [70, 35, 30], "diameter": "hole_diameter", "depth": 12}},
         ])

    # 21. A dovetail slide: a dovetail-section bar.
    part("dovetail-slide", "dovetail-section bar with two through holes",
         {"slide_length": 80, "base_width": 40, "top_width": 28, "slide_height": 12, "hole_diameter": 5},
         {"extrude": 1, "hole": 2},
         [
             {"command": "sketch.create", "params": {"plane": "YZ", "name": "Dovetail"}},
             {"command": "sketch.line", "params": {"points": [[6, 0], [34, 0], [40, 12], [0, 12]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "slide_length", "body_name": "Dovetail slide"}},
             {"command": "solid.hole", "params": {"position": [20, 20, 12], "diameter": "hole_diameter", "extent": "through_all"}},
             {"command": "solid.hole", "params": {"position": [60, 20, 12], "diameter": "hole_diameter", "extent": "through_all"}},
         ])

    # 22. A gusseted angle: an L angle with a triangular rib in the middle.
    part("gusset-angle", "L angle stiffened by a triangular gusset in the middle",
         {"angle_length": 60, "leg": 40, "thickness": 5, "gusset_thickness": 5},
         {"extrude": 2},
         [
             {"command": "sketch.create", "params": {"plane": "YZ", "name": "Angle"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [40, 0], [40, 5], [5, 5], [5, 40], [0, 40]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "angle_length", "body_name": "Gusset angle"}},
             {"command": "sketch.create", "params": {"plane": {"origin": [27.5, 0, 0], "x_dir": [0, 1, 0], "y_dir": [0, 0, 1]}, "name": "Gusset"}},
             {"command": "sketch.line", "params": {"points": [[5, 5], [35, 5], [5, 35]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "gusset_thickness", "operation": "join"}},
         ])

    # 23. A cross plate: plus-shaped, inside corners rounded.
    part("cross-plate", "plus-shaped plate with rounded inside corners and a hole in each arm",
         {"arm_length": 80, "arm_width": 24, "plate_thickness": 6, "inner_radius": 5, "hole_diameter": 6},
         {"extrude": 1, "fillet": 1, "hole": 1, "pattern": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Cross"}},
             {"command": "sketch.line", "params": {"points": [[-12, -40], [12, -40], [12, -12], [40, -12], [40, 12], [12, 12], [12, 40], [-12, 40],
                                                              [-12, 12], [-40, 12], [-40, -12], [-12, -12]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "plate_thickness", "body_name": "Cross plate"}},
             {"command": "solid.fillet", "params": {"edges": [[12, 12, 3], [-12, 12, 3], [-12, -12, 3], [12, -12, 3]], "radius": "inner_radius", "tangent_chain": False}},
             {"command": "solid.hole", "params": {"position": [30, 0, 6], "diameter": "hole_diameter", "extent": "through_all"}},
             {"command": "solid.pattern.circular", "params": {"features": ["Hole1"], "axis": "Z", "count": 4}},
         ])

    # 24. A washer: a flat ring, chamfered on the outer top edge.
    part("washer", "flat washer with a chamfered outer top edge",
         {"outer_diameter": 30, "inner_diameter": 13, "washer_thickness": 3, "edge_chamfer": 0.5},
         {"revolve": 1, "chamfer": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Washer profile"}},
             {"command": "sketch.line", "params": {"points": [[6.5, 0], [15, 0], [15, 3], [6.5, 3]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.revolve", "params": {"axis": "Y", "body_name": "Washer"}},
             {"command": "solid.chamfer", "params": {"edges": [[15, 3, 0]], "distance": "edge_chamfer"}},
         ])

    # 25. A spacer with flats: a round bar with two flats and a bore.
    part("flatted-spacer", "round spacer with two flats across it and a bore",
         {"spacer_diameter": 20, "spacer_length": 30, "across_flats": 16, "bore_diameter": 8},
         {"extrude": 1, "cut": 2, "hole": 1},
         [
             {"command": "solid.cylinder", "params": {"diameter": "spacer_diameter", "height": "spacer_length", "body_name": "Flatted spacer"}},
             {"command": "solid.box", "params": {"length": 10, "width": 40, "height": 40, "corner": [8, -20, -5], "operation": "cut"}},
             {"command": "solid.box", "params": {"length": 10, "width": 40, "height": 40, "corner": [-18, -20, -5], "operation": "cut"}},
             {"command": "solid.hole", "params": {"position": [0, 0, 30], "diameter": "bore_diameter", "extent": "through_all"}},
         ])

    # 26. A domed knob: turned, spherical top, blind bore underneath.
    part("domed-knob", "turned knob with a domed top, a grip step and a blind bore underneath",
         {"knob_diameter": 30, "grip_height": 12, "dome_radius": 20, "stem_diameter": 16, "bore_diameter": 6},
         {"revolve": 1, "hole": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Knob profile"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [8, 0], [8, 6], [15, 6], [15, 18]], "closed": False}},
             {"command": "sketch.arc.center_point", "params": {"center": [0, 4.771243], "start": [15, 18], "end": [0, 24.771243]}},
             {"command": "sketch.line", "params": {"points": [[0, 24.771243], [0, 0]], "closed": False}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.revolve", "params": {"axis": "Y", "body_name": "Domed knob"}},
             {"command": "solid.hole", "params": {"position": [0, 0, 0], "diameter": "bore_diameter", "depth": 10}},
         ])
