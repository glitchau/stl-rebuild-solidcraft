"""Golden parts 51-60: fillets and chamfers - convex and concave, straight and round edges, chains,
two-distance chamfers, mixed on one body."""


def add(part):
    # 51. A rounded plate with its whole top edge rounded (a tangent chain round the outline).
    part("round-top-plate", "plate with rounded corners and its whole top edge rounded",
         {"plate_length": 80, "plate_width": 50, "plate_thickness": 8, "corner_radius": 8, "top_radius": 2},
         {"extrude": 1, "fillet": 2},
         [
             {"command": "solid.box", "params": {"length": "plate_length", "width": "plate_width", "height": "plate_thickness", "body_name": "Round top plate"}},
             {"command": "solid.fillet", "params": {"edges": [[0, 0, 4], [80, 0, 4], [80, 50, 4], [0, 50, 4]], "radius": "corner_radius", "tangent_chain": False}},
             {"command": "solid.fillet", "params": {"edges": [[40, 0, 8]], "radius": "top_radius", "tangent_chain": True}},
         ])

    # 52. A block with its top edges chamfered all round, the vertical edges sharp.
    part("chamfer-top-block", "block with all four top edges chamfered, the vertical edges left sharp",
         {"block_length": 60, "block_width": 40, "block_height": 20, "top_chamfer": 2},
         {"extrude": 1, "chamfer": 1},
         [
             {"command": "solid.box", "params": {"length": "block_length", "width": "block_width", "height": "block_height", "body_name": "Chamfer top block"}},
             {"command": "solid.chamfer", "params": {"edges": [[30, 0, 20], [60, 20, 20], [30, 40, 20], [0, 20, 20]], "distance": "top_chamfer", "tangent_chain": False}},
         ])

    # 53. A boss with a fillet where it meets the plate and its top edge rounded.
    part("filleted-boss", "plate with a round boss, a concave fillet round its foot and its top edge rounded",
         {"plate_size": 60, "plate_thickness": 6, "boss_diameter": 20, "boss_height": 15, "foot_radius": 3, "top_radius": 1.5},
         {"extrude": 2, "fillet": 2},
         [
             {"command": "solid.box", "params": {"length": "plate_size", "width": "plate_size", "height": "plate_thickness", "corner": [-30, -30, 0], "body_name": "Filleted boss"}},
             {"command": "solid.cylinder", "params": {"diameter": "boss_diameter", "height": "boss_height", "base": [0, 0, 6], "operation": "join"}},
             {"command": "solid.fillet", "params": {"edges": [[10, 0, 6]], "radius": "foot_radius"}},
             {"command": "solid.fillet", "params": {"edges": [[10, 0, 21]], "radius": "top_radius"}},
         ])

    # 54. A plate whose holes have their top edges chamfered.
    part("chamfered-holes", "plate with four holes, each with its top edge chamfered",
         {"plate_length": 70, "plate_width": 40, "plate_thickness": 8, "hole_diameter": 8, "hole_chamfer": 1},
         {"extrude": 1, "hole": 1, "pattern": 1, "chamfer": 1},
         [
             {"command": "solid.box", "params": {"length": "plate_length", "width": "plate_width", "height": "plate_thickness", "body_name": "Chamfered holes"}},
             {"command": "solid.hole", "params": {"position": [15, 12, 8], "diameter": "hole_diameter", "extent": "through_all"}},
             {"command": "solid.pattern.rectangular", "params": {"features": ["Hole1"], "dir1": [1, 0, 0], "count1": 2, "spacing1": 40, "dir2": [0, 1, 0], "count2": 2, "spacing2": 16}},
             {"command": "solid.chamfer", "params": {"edges": [[19, 12, 8], [59, 12, 8], [19, 28, 8], [59, 28, 8]], "distance": "hole_chamfer", "tangent_chain": False}},
         ])

    # 55. A two-distance chamfer: 6 mm down the front face, 3 mm across the top.
    part("two-distance-chamfer", "block with one edge chamfered unequally: 6 mm one way, 3 mm the other",
         {"block_length": 50, "block_width": 30, "block_height": 25, "chamfer_a": 6, "chamfer_b": 3},
         {"extrude": 1, "chamfer": 1},
         [
             {"command": "solid.box", "params": {"length": "block_length", "width": "block_width", "height": "block_height", "body_name": "Two distance chamfer"}},
             {"command": "solid.chamfer", "params": {"edges": [[25, 0, 25]], "distance": "chamfer_a", "distance2": "chamfer_b", "tangent_chain": False}},
         ])

    # 56. A pocket with filleted floor edges and rounded vertical corners.
    part("filleted-pocket", "block with a pocket whose vertical corners are rounded and whose floor edges are filleted",
         {"block_length": 70, "block_width": 50, "block_height": 20, "pocket_depth": 10, "corner_radius": 6, "floor_radius": 2},
         {"extrude": 1, "pocket": 1, "fillet": 2},
         [
             {"command": "solid.box", "params": {"length": "block_length", "width": "block_width", "height": "block_height", "body_name": "Filleted pocket"}},
             {"command": "solid.box", "params": {"length": 50, "width": 30, "height": "pocket_depth", "corner": [10, 10, 10], "operation": "cut"}},
             {"command": "solid.fillet", "params": {"edges": [[10, 10, 15], [60, 10, 15], [60, 40, 15], [10, 40, 15]], "radius": "corner_radius", "tangent_chain": False}},
             {"command": "solid.fillet", "params": {"edges": [[35, 10, 10]], "radius": "floor_radius", "tangent_chain": True}},
         ])

    # 57. A round and a chamfer on one body, on edges side by side.
    part("round-and-chamfer", "block with one top edge rounded and the next one chamfered",
         {"block_length": 50, "block_width": 40, "block_height": 30, "edge_radius": 5, "edge_chamfer": 4},
         {"extrude": 1, "fillet": 1, "chamfer": 1},
         [
             {"command": "solid.box", "params": {"length": "block_length", "width": "block_width", "height": "block_height", "body_name": "Round and chamfer"}},
             {"command": "solid.fillet", "params": {"edges": [[25, 0, 30]], "radius": "edge_radius", "tangent_chain": False}},
             {"command": "solid.chamfer", "params": {"edges": [[25, 40, 30]], "distance": "edge_chamfer", "tangent_chain": False}},
         ])

    # 58. A bent bracket with an inside and an outside bend radius.
    part("bent-bracket", "L bracket bent like sheet: inside bend R4, outside bend R8",
         {"bracket_width": 30, "leg": 40, "thickness": 4, "inside_radius": 4, "outside_radius": 8},
         {"extrude": 1, "fillet": 2},
         [
             {"command": "sketch.create", "params": {"plane": "YZ", "name": "Bracket profile"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [40, 0], [40, 4], [4, 4], [4, 40], [0, 40]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "bracket_width", "body_name": "Bent bracket"}},
             {"command": "solid.fillet", "params": {"edges": [[15, 4, 4]], "radius": "inside_radius"}},
             {"command": "solid.fillet", "params": {"edges": [[15, 0, 0]], "radius": "outside_radius"}},
         ])

    # 59. A slot whose top edges are rounded.
    part("rounded-slot", "plate with a through slot whose top edges are rounded",
         {"plate_length": 70, "plate_width": 40, "plate_thickness": 8, "slot_length": 40, "slot_width": 10, "slot_edge_radius": 1.5},
         {"extrude": 1, "cut": 1, "fillet": 1},
         [
             {"command": "solid.box", "params": {"length": "plate_length", "width": "plate_width", "height": "plate_thickness", "body_name": "Rounded slot"}},
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Slot"}},
             {"command": "sketch.line", "params": {"points": [[20, 15], [50, 15]], "closed": False}},
             {"command": "sketch.arc.center_point", "params": {"center": [50, 20], "start": [50, 15], "end": [50, 25]}},
             {"command": "sketch.line", "params": {"points": [[50, 25], [20, 25]], "closed": False}},
             {"command": "sketch.arc.center_point", "params": {"center": [20, 20], "start": [20, 25], "end": [20, 15]}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": 20, "operation": "cut"}},
             {"command": "solid.fillet", "params": {"edges": [[35, 15, 8]], "radius": "slot_edge_radius", "tangent_chain": True}},
         ])

    # 60. A round puck: its top edge rounded, its bottom edge chamfered.
    part("round-puck", "round puck with its top edge rounded and its bottom edge chamfered",
         {"puck_diameter": 40, "puck_height": 15, "top_radius": 3, "bottom_chamfer": 1.5},
         {"extrude": 1, "fillet": 1, "chamfer": 1},
         [
             {"command": "solid.cylinder", "params": {"diameter": "puck_diameter", "height": "puck_height", "body_name": "Round puck"}},
             {"command": "solid.fillet", "params": {"edges": [[20, 0, 15]], "radius": "top_radius"}},
             {"command": "solid.chamfer", "params": {"edges": [[20, 0, 0]], "distance": "bottom_chamfer"}},
         ])
