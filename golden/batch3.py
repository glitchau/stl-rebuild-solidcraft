"""Golden parts 27-38: turned parts with cuts, shells, drafts, all-edge blends, cross bosses."""


def add(part):
    # 27. A pulley with a keyway: turned, then a keyway cut along the bore.
    part("keyed-pulley", "turned flat-belt pulley with a hub, a bore and a keyway along the bore",
         {"pulley_diameter": 40, "rim_width": 12, "hub_diameter": 18, "hub_length": 6, "bore_diameter": 10, "key_width": 3},
         {"revolve": 1, "cut": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Pulley profile"}},
             {"command": "sketch.line", "params": {"points": [[5, 0], [20, 0], [20, 12], [9, 12], [9, 18], [5, 18]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.revolve", "params": {"axis": "Y", "body_name": "Keyed pulley"}},
             {"command": "solid.box", "params": {"length": "key_width", "width": 40, "height": 1.5, "corner": [-1.5, -10, 4.5], "operation": "cut"}},
         ])

    # 28. A keyed shaft: a round shaft along X with a flat-bottomed keyway on top.
    part("keyed-shaft", "round shaft with a keyway milled along its top and chamfered ends",
         {"shaft_diameter": 16, "shaft_length": 60, "key_width": 5, "key_depth": 3, "key_length": 30, "end_chamfer": 1},
         {"extrude": 1, "pocket": 1, "chamfer": 2},
         [
             {"command": "solid.cylinder", "params": {"diameter": "shaft_diameter", "height": "shaft_length", "axis": "X", "body_name": "Keyed shaft"}},
             {"command": "solid.chamfer", "params": {"edges": [[0, 0, 8]], "distance": "end_chamfer"}},
             {"command": "solid.chamfer", "params": {"edges": [[60, 0, 8]], "distance": "end_chamfer"}},
             {"command": "solid.box", "params": {"length": "key_length", "width": "key_width", "height": 10, "corner": [15, -2.5, 5], "operation": "cut"}},
         ])

    # 29. A hex bolt blank: a hex head and a round shank, chamfered at the end.
    part("hex-bolt-blank", "hex head on a round shank, the shank end chamfered",
         {"across_flats": 17, "head_height": 7, "shank_diameter": 10, "shank_length": 30, "end_chamfer": 1},
         {"extrude": 2, "chamfer": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Head"}},
             {"command": "sketch.line", "params": {"points": [[9.814955, 0], [4.907477, 8.5], [-4.907477, 8.5], [-9.814955, 0], [-4.907477, -8.5], [4.907477, -8.5]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "head_height", "body_name": "Hex bolt blank"}},
             {"command": "solid.cylinder", "params": {"diameter": "shank_diameter", "height": "shank_length", "base": [0, 0, 7], "operation": "join"}},
             {"command": "solid.chamfer", "params": {"edges": [[5, 0, 37]], "distance": "end_chamfer"}},
         ])

    # 30. A flanged pipe: a tube with a bolted flange at each end.
    part("flanged-pipe", "tube with a flange at each end, each with four bolt holes",
         {"pipe_diameter": 30, "bore_diameter": 24, "pipe_length": 60, "flange_diameter": 60, "flange_thickness": 6, "bolt_hole_diameter": 6},
         {"extrude": 3, "hole": 3, "pattern": 2},
         [
             {"command": "solid.cylinder", "params": {"diameter": "flange_diameter", "height": "flange_thickness", "body_name": "Flanged pipe"}},
             {"command": "solid.cylinder", "params": {"diameter": "pipe_diameter", "height": 48, "base": [0, 0, 6], "operation": "join"}},
             {"command": "solid.cylinder", "params": {"diameter": "flange_diameter", "height": "flange_thickness", "base": [0, 0, 54], "operation": "join"}},
             {"command": "solid.hole", "params": {"position": [0, 0, 60], "diameter": "bore_diameter", "extent": "through_all"}},
             {"command": "solid.hole", "params": {"position": [23, 0, 60], "diameter": "bolt_hole_diameter", "depth": 6}},
             {"command": "solid.pattern.circular", "params": {"features": ["Hole2"], "axis": "Z", "count": 4}},
             {"command": "solid.hole", "params": {"position": [23, 0, 0], "diameter": "bolt_hole_diameter", "depth": 6}},
             {"command": "solid.pattern.circular", "params": {"features": ["Hole3"], "axis": "Z", "count": 4}},
         ])

    # 31. A funnel: a thin turned cone with a spout.
    part("funnel", "thin-walled turned funnel: a cone of 2 mm wall running into a spout",
         {"mouth_diameter": 60, "spout_diameter": 12, "wall": 2, "cone_height": 30, "spout_length": 20},
         {"revolve": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Funnel profile"}},
             {"command": "sketch.line", "params": {"points": [[4, 0], [6, 0], [6, 20], [30, 50], [28, 50], [4, 20]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.revolve", "params": {"axis": "Y", "body_name": "Funnel"}},
         ])

    # 32. A pin with rounded ends: turned, hemispherical ends, a groove.
    part("round-end-pin", "turned pin with hemispherical ends and a retaining groove",
         {"pin_diameter": 10, "pin_length": 50, "groove_width": 2, "groove_depth": 1},
         {"revolve": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Pin profile"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [0, 50]], "closed": False}},
             {"command": "sketch.arc.center_point", "params": {"center": [0, 45], "start": [0, 50], "end": [5, 45], "clockwise": True}},
             {"command": "sketch.line", "params": {"points": [[5, 45], [5, 40], [4, 40], [4, 38], [5, 38], [5, 5]], "closed": False}},
             {"command": "sketch.arc.center_point", "params": {"center": [0, 5], "start": [5, 5], "end": [0, 0], "clockwise": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.revolve", "params": {"axis": "Y", "body_name": "Round end pin"}},
         ])

    # 33. An open box: rounded vertical corners, then shelled from the top.
    part("open-box", "open-topped box with rounded vertical corners and 2 mm walls",
         {"box_length": 60, "box_width": 40, "box_height": 30, "corner_radius": 6, "wall": 2},
         {"extrude": 1, "fillet": 1, "shell": 1},
         [
             {"command": "solid.box", "params": {"length": "box_length", "width": "box_width", "height": "box_height", "body_name": "Open box"}},
             {"command": "solid.fillet", "params": {"edges": [[0, 0, 15], [60, 0, 15], [60, 40, 15], [0, 40, 15]], "radius": "corner_radius", "tangent_chain": False}},
             {"command": "solid.shell", "params": {"faces": [[30, 20, 30]], "thickness": "wall"}},
         ])

    # 34. A drafted boss: a plate with a tapered round boss and a hole down it.
    part("drafted-boss", "plate with a 5 degree drafted round boss and a hole through it",
         {"plate_size": 60, "plate_thickness": 5, "boss_diameter": 20, "boss_height": 15, "draft_angle": 5, "hole_diameter": 8},
         {"extrude": 2, "hole": 1},
         [
             {"command": "solid.box", "params": {"length": "plate_size", "width": "plate_size", "height": "plate_thickness", "corner": [-30, -30, 0], "body_name": "Drafted boss"}},
             {"command": "sketch.create", "params": {"plane": {"face": [20, 20, 5]}, "name": "Boss"}},
             {"command": "sketch.circle.center", "params": {"center": [0, 0], "radius": 10}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "boss_height", "taper": "-5 deg", "operation": "join"}},
             {"command": "solid.hole", "params": {"position": [0, 0, 20], "diameter": "hole_diameter", "extent": "through_all"}},
         ])

    # 35. A chamfered cube: every edge chamfered.
    part("chamfered-cube", "cube with all twelve edges chamfered",
         {"cube_size": 30, "edge_chamfer": 2},
         {"extrude": 1, "chamfer": 1},
         [
             {"command": "solid.box", "params": {"length": "cube_size", "width": "cube_size", "height": "cube_size", "body_name": "Chamfered cube"}},
             {"command": "solid.chamfer", "params": {"edges": [[15, 0, 0], [15, 30, 0], [15, 0, 30], [15, 30, 30], [0, 15, 0], [30, 15, 0], [0, 15, 30], [30, 15, 30],
                                                               [0, 0, 15], [30, 0, 15], [0, 30, 15], [30, 30, 15]], "distance": "edge_chamfer", "tangent_chain": False}},
         ])

    # 36. A filleted cube: every edge rounded (spherical corner blends).
    part("filleted-cube", "cube with all twelve edges rounded",
         {"cube_size": 30, "edge_radius": 3},
         {"extrude": 1, "fillet": 1},
         [
             {"command": "solid.box", "params": {"length": "cube_size", "width": "cube_size", "height": "cube_size", "body_name": "Filleted cube"}},
             {"command": "solid.fillet", "params": {"edges": [[15, 0, 0], [15, 30, 0], [15, 0, 30], [15, 30, 30], [0, 15, 0], [30, 15, 0], [0, 15, 30], [30, 15, 30],
                                                              [0, 0, 15], [30, 0, 15], [0, 30, 15], [30, 30, 15]], "radius": "edge_radius", "tangent_chain": False}},
         ])

    # 37. A hinge leaf: a plate with a knuckle along one edge, gapped, with a pin hole.
    part("hinge-leaf", "hinge leaf: a plate with a gapped knuckle along one edge and a pin hole through it",
         {"leaf_length": 50, "leaf_width": 30, "leaf_thickness": 3, "knuckle_diameter": 8, "pin_diameter": 3, "gap_width": 10},
         {"extrude": 2, "cut": 1, "hole": 1},
         [
             {"command": "solid.box", "params": {"length": "leaf_length", "width": "leaf_width", "height": "leaf_thickness", "body_name": "Hinge leaf"}},
             {"command": "solid.cylinder", "params": {"diameter": "knuckle_diameter", "height": "leaf_length", "base": [0, 0, 4], "axis": "X", "operation": "join"}},
             {"command": "solid.box", "params": {"length": "gap_width", "width": 10, "height": 10, "corner": [20, -5, -1], "operation": "cut"}},
             {"command": "solid.cylinder", "params": {"diameter": "pin_diameter", "height": 60, "base": [-5, 0, 4], "axis": "X", "operation": "cut"}},
         ])

    # 38. A bearing housing: a base with a cross boss lying along Y, bored.
    part("bearing-housing", "base plate with a round boss lying across it, bored through, and two base holes",
         {"base_length": 80, "base_width": 30, "base_height": 10, "boss_diameter": 40, "bore_diameter": 22, "axis_height": 30, "bolt_hole_diameter": 8},
         {"extrude": 2, "hole": 3},
         [
             {"command": "solid.box", "params": {"length": "base_length", "width": "base_width", "height": "base_height", "corner": [-40, 0, 0], "body_name": "Bearing housing"}},
             {"command": "solid.box", "params": {"length": 40, "width": "base_width", "height": 20, "corner": [-20, 0, 10], "operation": "join"}},
             {"command": "solid.cylinder", "params": {"diameter": "boss_diameter", "height": "base_width", "base": [0, 0, 30], "axis": "Y", "operation": "join"}},
             {"command": "solid.hole", "params": {"position": [0, 0, 30], "diameter": "bore_diameter", "extent": "through_all"}},
             {"command": "solid.hole", "params": {"position": [-32, 15, 10], "diameter": "bolt_hole_diameter", "extent": "through_all"}},
             {"command": "solid.hole", "params": {"position": [32, 15, 10], "diameter": "bolt_hole_diameter", "extent": "through_all"}},
         ])
