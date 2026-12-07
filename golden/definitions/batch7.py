"""Golden parts 81-96, tier C (PLAN.md G1, decision 164): feature types the plugin doesn't
rebuild yet, so the feature work (draft, shell, hole stacks, threads, patterns, mirror, grooves,
keyways, side features) has known originals to measure against."""
import math


def box(length, width, height, name=None, corner=None, operation=None):
    p = {"length": length, "width": width, "height": height}
    if name:
        p["body_name"] = name
    if corner:
        p["corner"] = corner
    if operation:
        p["operation"] = operation
    return {"command": "solid.box", "params": p}


def shelled_box(name):
    """C3's body: an 80 x 50 x 30 box, vertical edges R6 and bottom edges R2, shelled 2 from its top."""
    return [
        box("box_length", "box_width", "box_height", name),
        {"command": "solid.fillet", "params": {"edges": [[0, 0, 15], [80, 0, 15], [80, 50, 15], [0, 50, 15]], "radius": "corner_radius", "tangent_chain": False}},
        {"command": "solid.fillet", "params": {"edges": [[40, 0, 0]], "radius": "bottom_radius", "tangent_chain": True}},
        {"command": "solid.shell", "params": {"faces": [[40, 25, 30]], "thickness": "wall_thickness"}},
    ]


SHELL_DIMS = {"box_length": 80, "box_width": 50, "box_height": 30, "corner_radius": 6, "bottom_radius": 2, "wall_thickness": 2}


def add(part):
    # C1 (81). A drafted block on a plate: its four sides drafted 2 degrees from the plate, the
    # foot filleted R2.
    part("drafted-block-foot-fillet", "plate with a block on it, the block's sides drafted 2 degrees and its foot filleted R2",
         {"plate_length": 80, "plate_width": 60, "plate_thickness": 5, "block_length": 50, "block_width": 30, "block_height": 20,
          "draft_angle": 2, "foot_radius": 2},
         {"extrude": 2, "draft": 1, "fillet": 1},
         [
             box("plate_length", "plate_width", "plate_thickness", "Drafted block"),
             box("block_length", "block_width", "block_height", corner=[15, 15, 5], operation="join"),
             {"command": "solid.draft", "params": {"faces": [[40, 15, 15], [65, 30, 15], [40, 45, 15], [15, 30, 15]], "angle": "draft_angle / 1 mm * 1 deg",
                                                   "neutral": {"origin": [0, 0, 5], "normal": [0, 0, 1]}}},
             {"command": "solid.fillet", "params": {"edges": [[40, 15, 5], [65, 30, 5], [40, 45, 5], [15, 30, 5]], "radius": "foot_radius", "tangent_chain": False}},
         ])

    # C2 (82). A pocket whose walls are drafted 3 degrees, narrower at its floor.
    part("drafted-pocket", "plate with a rectangular pocket whose walls are drafted 3 degrees, narrowing to its floor",
         {"plate_length": 80, "plate_width": 60, "plate_thickness": 20, "pocket_length": 40, "pocket_width": 30, "pocket_depth": 12,
          "draft_angle": 3},
         {"extrude": 1, "pocket": 1, "draft": 1},
         [
             box("plate_length", "plate_width", "plate_thickness", "Drafted pocket"),
             box("pocket_length", "pocket_width", "pocket_depth", corner=[20, 15, 8], operation="cut"),
             {"command": "solid.draft", "params": {"faces": [[40, 15, 14], [60, 30, 14], [40, 45, 14], [20, 30, 14]], "angle": "draft_angle / 1 mm * 1 deg",
                                                   "neutral": {"origin": [0, 0, 20], "normal": [0, 0, 1]}}},
         ])

    # C3 (83). An open box: rounded outside, shelled 2 from its top.
    part("shelled-box", "box 80 x 50 x 30, vertical edges R6 and bottom edges R2, shelled 2 mm with its top open",
         dict(SHELL_DIMS),
         {"extrude": 1, "fillet": 2, "shell": 1},
         shelled_box("Shelled box"))

    # C4 (84). C3 with two ribs across it.
    part("shelled-box-ribs", "C3's shelled box with two 2 mm ribs across it, 20 mm tall",
         dict(SHELL_DIMS, rib_thickness=2, rib_height=20),
         {"extrude": 3, "fillet": 2, "shell": 1},
         shelled_box("Shelled box ribs") + [
             box("rib_thickness", "box_width - 2 * wall_thickness", "rib_height", corner=[29, 2, 2], operation="join"),
             box("rib_thickness", "box_width - 2 * wall_thickness", "rib_height", corner=[49, 2, 2], operation="join"),
         ])

    # C5 (85). C3 with four screw bosses inside it, each with a blind hole.
    corners = [[12, 12], [68, 12], [68, 38], [12, 38]]
    part("shelled-box-bosses", "C3's shelled box with four 8 mm screw bosses inside, 20 mm tall, each with a 3 mm hole 15 deep",
         dict(SHELL_DIMS, boss_diameter=8, boss_height=20, hole_diameter=3, hole_depth=15),
         {"extrude": 5, "fillet": 2, "shell": 1, "hole": 4},
         shelled_box("Shelled box bosses")
         + [{"command": "solid.cylinder", "params": {"diameter": "boss_diameter", "height": "boss_height", "base": [x, y, 2], "operation": "join"}} for x, y in corners]
         + [{"command": "solid.hole", "params": {"position": [x, y, 22], "diameter": "hole_diameter", "depth": "hole_depth"}} for x, y in corners])

    # C6 (86). One of each hole stack in a row.
    part("hole-stacks", "plate with a row of hole stacks: M6 socket-head counterbore, M6 countersink, a drilled blind hole with a 118 degree tip, a spot face, an M6 clearance hole",
         {"plate_length": 100, "plate_width": 40, "plate_thickness": 15, "drill_diameter": 8, "drill_depth": 10,
          "spot_diameter": 16, "spot_depth": 1, "spot_hole_diameter": 8},
         {"extrude": 1, "hole": 5},
         [
             box("plate_length", "plate_width", "plate_thickness", "Hole stacks"),
             {"command": "solid.hole", "params": {"position": [12, 20, 15], "clearance": "M6", "fit": "normal", "head": "ISO 4762"}},
             {"command": "solid.hole", "params": {"position": [32, 20, 15], "clearance": "M6", "fit": "normal", "head": "ISO 10642"}},
             {"command": "solid.hole", "params": {"position": [52, 20, 15], "diameter": "drill_diameter", "depth": "drill_depth", "type": "drilled", "tip_angle": 118}},
             {"command": "solid.hole", "params": {"position": [72, 20, 15], "diameter": "spot_hole_diameter", "type": "counterbore", "cb_diameter": "spot_diameter", "cb_depth": "spot_depth"}},
             {"command": "solid.hole", "params": {"position": [90, 20, 15], "clearance": "M6", "fit": "normal"}},
         ])

    # C7 (87). A modelled M6 tapped hole through a plate.
    part("tapped-hole-m6", "plate 40 x 40 x 12 with a modelled M6 tapped hole through its middle",
         {"plate_size": 40, "plate_thickness": 12},
         {"extrude": 1, "tapped hole": 1},
         [
             box("plate_size", "plate_size", "plate_thickness", "Tapped hole"),
             {"command": "solid.hole", "params": {"position": [20, 20, 12], "thread": "M6", "modeled": True}},
         ])

    # C8 (88). A modelled M10 external thread on a rod.
    part("threaded-rod-m10", "rod 10 mm across and 30 long with a modelled M10 thread along it",
         {"rod_diameter": 10, "rod_length": 30},
         {"extrude": 1, "thread": 1},
         [
             {"command": "solid.cylinder", "params": {"diameter": "rod_diameter", "height": "rod_length", "base": [0, 0, 0], "body_name": "Threaded rod"}},
             {"command": "solid.thread", "params": {"face": [5, 0, 15], "designation": "M10x1.5", "modeled": True}},
         ])

    # C9 (89). Five holes over 120 degrees of a bolt circle.
    part("partial-bolt-circle", "disc 100 across and 10 thick with five 8 mm holes over 120 degrees of an 80 mm bolt circle",
         {"disc_diameter": 100, "disc_thickness": 10, "hole_diameter": 8, "bolt_circle_diameter": 80, "hole_count": 5, "spread_angle": 120},
         {"extrude": 1, "hole": 1, "pattern": 1},
         [
             {"command": "solid.cylinder", "params": {"diameter": "disc_diameter", "height": "disc_thickness", "base": [0, 0, 0], "body_name": "Partial bolt circle"}},
             {"command": "solid.hole", "params": {"position": [40, 0, 10], "diameter": "hole_diameter", "extent": "through_all", "name": "Bolt hole"}},
             {"command": "solid.pattern.circular", "params": {"features": ["Bolt hole"], "axis": "Z", "count": "hole_count / 1 mm", "angle": "spread_angle / 1 mm * 1 deg"}},
         ])

    # C10 (90). Six slots in a row at 15 mm pitch.
    part("slot-row", "plate 120 x 40 x 8 with a row of six 6 x 16 slots at 15 mm pitch",
         {"plate_length": 120, "plate_width": 40, "plate_thickness": 8, "slot_width": 6, "slot_length": 16, "slot_count": 6, "slot_pitch": 15},
         {"extrude": 1, "cut": 3, "pattern": 1},
         [
             box("plate_length", "plate_width", "plate_thickness", "Slot row"),
             {"command": "solid.box", "params": {"length": "slot_width", "width": "slot_length - slot_width", "height": "plate_thickness", "corner": [17, 15, 0],
                                                 "operation": "cut", "name": "Slot middle"}},
             {"command": "solid.cylinder", "params": {"diameter": "slot_width", "height": "plate_thickness", "base": [20, 15, 0], "operation": "cut", "name": "Slot end 1"}},
             {"command": "solid.cylinder", "params": {"diameter": "slot_width", "height": "plate_thickness", "base": [20, 25, 0], "operation": "cut", "name": "Slot end 2"}},
             {"command": "solid.pattern.rectangular", "params": {"features": ["Slot middle", "Slot end 1", "Slot end 2"], "dir1": [1, 0, 0], "count1": "slot_count / 1 mm", "spacing1": "slot_pitch"}},
         ])

    # C11 (91). A bracket built as one half and mirrored.
    part("mirrored-bracket", "bracket mirrored about its middle: a 100 x 40 x 6 base, a 6 mm upright 40 tall in the middle, a hole in each end",
         {"half_length": 50, "bracket_width": 40, "base_thickness": 6, "upright_half_thickness": 3, "upright_height": 40, "hole_diameter": 8},
         {"extrude": 2, "hole": 1, "mirror": 1},
         [
             box("half_length", "bracket_width", "base_thickness", "Mirrored bracket"),
             box("upright_half_thickness", "bracket_width", "upright_height", corner=[0, 0, 6], operation="join"),
             {"command": "solid.hole", "params": {"position": [35, 20, 6], "diameter": "hole_diameter", "extent": "through_all"}},
             {"command": "solid.mirror", "params": {"bodies": ["Mirrored bracket"], "plane": "YZ", "combine": True}},
         ])

    # C12 (92). A flange whose face has an O-ring groove, with six bolt holes outside it.
    part("flange-oring-groove", "flange 80 across and 12 thick, a 30 mm bore, an O-ring groove 44 to 52 across and 2.5 deep in its face, six 9 mm holes on a 66 mm circle",
         {"flange_diameter": 80, "flange_thickness": 12, "bore_diameter": 30, "groove_inner_diameter": 44, "groove_outer_diameter": 52, "groove_depth": 2.5,
          "hole_diameter": 9, "bolt_circle_diameter": 66, "hole_count": 6},
         {"extrude": 3, "hole": 2, "pattern": 1},
         [
             {"command": "solid.cylinder", "params": {"diameter": "flange_diameter", "height": "flange_thickness", "base": [0, 0, 0], "body_name": "O-ring flange"}},
             {"command": "solid.cylinder", "params": {"diameter": "groove_outer_diameter", "height": "groove_depth", "base": [0, 0, 9.5], "operation": "cut"}},
             {"command": "solid.cylinder", "params": {"diameter": "groove_inner_diameter", "height": "groove_depth", "base": [0, 0, 9.5], "operation": "join"}},
             {"command": "solid.hole", "params": {"position": [0, 0, 12], "diameter": "bore_diameter", "extent": "through_all"}},
             {"command": "solid.hole", "params": {"position": [33, 0, 12], "diameter": "hole_diameter", "extent": "through_all", "name": "Flange hole"}},
             {"command": "solid.pattern.circular", "params": {"features": ["Flange hole"], "axis": "Z", "count": "hole_count / 1 mm"}},
         ])

    # C13 (93). A shaft with a circlip groove near one end, both ends chamfered.
    part("shaft-circlip-groove", "turned shaft 20 across and 60 long, a circlip groove 1.3 wide down to 19 across at 45 mm, both ends chamfered 1",
         {"shaft_diameter": 20, "shaft_length": 60, "groove_diameter": 19, "groove_width": 1.3, "groove_position": 45, "end_chamfer": 1},
         {"revolve": 1, "chamfer": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Shaft profile"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [10, 0], [10, 45], [9.5, 45], [9.5, 46.3], [10, 46.3], [10, 60], [0, 60]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.revolve", "params": {"axis": "Y", "body_name": "Circlip shaft"}},
             {"command": "solid.chamfer", "params": {"edges": [[10, 0, 0], [10, 60, 0]], "distance": "end_chamfer", "tangent_chain": False}},
         ])

    # C14 (94). A hub whose bore has a keyway, the bore's ends chamfered 1.
    part("bore-keyway-chamfered", "hub 50 across and 30 long, a 20 mm bore with a 6 mm keyway 2.8 deep, the bore's ends chamfered 1",
         {"hub_diameter": 50, "hub_length": 30, "bore_diameter": 20, "key_width": 6, "key_depth": 2.8, "bore_chamfer": 1},
         {"extrude": 1, "hole": 1, "cut": 1, "chamfer": 1},
         [
             {"command": "solid.cylinder", "params": {"diameter": "hub_diameter", "height": "hub_length", "base": [0, 0, 0], "body_name": "Keyed hub"}},
             {"command": "solid.hole", "params": {"position": [0, 0, 30], "diameter": "bore_diameter", "extent": "through_all"}},
             {"command": "solid.chamfer", "params": {"edges": [[0, -10, 0], [0, -10, 30]], "distance": "bore_chamfer", "tangent_chain": False}},
             box("key_width", "bore_diameter / 2 + key_depth", "hub_length", corner=[-3, 0, 0], operation="cut"),
         ])

    # C15 (95). A block with a step (rebate) along one top edge, and a hole in the step's floor.
    part("side-step", "block 60 x 40 x 30 with a 10 x 12 step along its top back edge and an 8 mm hole in the step's floor",
         {"block_length": 60, "block_width": 40, "block_height": 30, "step_width": 10, "step_depth": 12, "hole_diameter": 8},
         {"extrude": 1, "cut": 1, "hole": 1},
         [
             box("block_length", "block_width", "block_height", "Side step"),
             box("block_length", "step_width", "step_depth", corner=[0, 30, 18], operation="cut"),
             {"command": "solid.hole", "params": {"position": [30, 35, 18], "diameter": "hole_diameter", "extent": "through_all"}},
         ])

    # C16 (96). A wedge with a round boss standing square to its sloped face.
    # The sketch's x along Y, its y up the slope: its normal is the slope's outward normal.
    up = [round(-60 / math.hypot(20, 60), 9), 0, round(20 / math.hypot(20, 60), 9)]
    part("boss-on-slope", "wedge 60 long, 40 wide, 40 tall falling to 20, with a 12 mm boss 8 tall standing square to its slope",
         {"wedge_length": 60, "wedge_width": 40, "high_end": 40, "low_end": 20, "boss_diameter": 12, "boss_height": 8},
         {"extrude": 2},
         [
             # On XZ a sketch's y runs down Z, and the extrude goes along +Y.
             {"command": "sketch.create", "params": {"plane": "XZ", "name": "Wedge"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, -20], [0, -40]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "wedge_width", "body_name": "Boss on slope"}},
             {"command": "sketch.create", "params": {"plane": {"origin": [30, 20, 30], "x_dir": [0, 1, 0], "y_dir": up}, "name": "Boss"}},
             {"command": "sketch.circle.center", "params": {"center": [0, 0], "diameter": "boss_diameter"}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "boss_height", "operation": "join"}},
         ])
