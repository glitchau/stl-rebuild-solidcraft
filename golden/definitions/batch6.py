"""Golden parts 61-80, tier B: blends. Fillets and chamfers in both orders,
every edge rounded or chamfered, set-back and variable rounds, blends along arcs, concave and
convex on one chain, blends from other features (a cone cut, a pattern), and a cover block (a worked example of the retired plan)."""
import math


def box(length, width, height, name, corner=None):
    p = {"length": length, "width": width, "height": height, "body_name": name}
    if corner:
        p["corner"] = corner
    return {"command": "solid.box", "params": p}


def mids(l, w, h):
    """A point on each of a box's 12 edges (corner at the origin)."""
    return [[l / 2, 0, 0], [l / 2, w, 0], [l / 2, 0, h], [l / 2, w, h],
            [0, w / 2, 0], [l, w / 2, 0], [0, w / 2, h], [l, w / 2, h],
            [0, 0, h / 2], [l, 0, h / 2], [0, w, h / 2], [l, w, h / 2]]


def verticals(l, w, h):
    return [[0, 0, h / 2], [l, 0, h / 2], [l, w, h / 2], [0, w, h / 2]]


def add(part):
    # B1 (61). Vertical edges R5, then the top outline chamfered 2 round them (a tangent chain).
    part("block-round-then-chamfer", "block with its vertical edges rounded R5, then its top outline chamfered 2 round the rounds",
         {"block_length": 60, "block_width": 40, "block_height": 20, "corner_radius": 5, "top_chamfer": 2},
         {"extrude": 1, "fillet": 1, "chamfer": 1},
         [
             box("block_length", "block_width", "block_height", "Round then chamfer"),
             {"command": "solid.fillet", "params": {"edges": verticals(60, 40, 20), "radius": "corner_radius", "tangent_chain": False}},
             {"command": "solid.chamfer", "params": {"edges": [[30, 0, 20]], "distance": "top_chamfer", "tangent_chain": True}},
         ])

    # B2 (62). The same block with the top chamfered first, then the vertical edges R5.
    part("block-chamfer-then-round", "block with its top edges chamfered 2, then its vertical edges rounded R5 (B1 in the other order)",
         {"block_length": 60, "block_width": 40, "block_height": 20, "corner_radius": 5, "top_chamfer": 2},
         {"extrude": 1, "chamfer": 1, "fillet": 1},
         [
             box("block_length", "block_width", "block_height", "Chamfer then round"),
             {"command": "solid.chamfer", "params": {"edges": [[30, 0, 20], [60, 20, 20], [30, 40, 20], [0, 20, 20]], "distance": "top_chamfer", "tangent_chain": False}},
             {"command": "solid.fillet", "params": {"edges": verticals(60, 40, 20), "radius": "corner_radius", "tangent_chain": False}},
         ])

    # B3 (63). Every edge R3: rolling-ball corners.
    part("block-all-round", "block with every edge rounded R3, rolling-ball spheres at the corners",
         {"block_length": 40, "block_width": 30, "block_height": 20, "edge_radius": 3},
         {"extrude": 1, "fillet": 1},
         [
             box("block_length", "block_width", "block_height", "All round"),
             {"command": "solid.fillet", "params": {"edges": mids(40, 30, 20), "radius": "edge_radius", "tangent_chain": False}},
         ])

    # B4 (64). Every edge chamfered 2: three-chamfer corners.
    part("block-all-chamfer", "block with every edge chamfered 2, a small triangle at each corner",
         {"block_length": 40, "block_width": 30, "block_height": 20, "edge_chamfer": 2},
         {"extrude": 1, "chamfer": 1},
         [
             box("block_length", "block_width", "block_height", "All chamfer"),
             {"command": "solid.chamfer", "params": {"edges": mids(40, 30, 20), "distance": "edge_chamfer", "tangent_chain": False}},
         ])

    # B5 (65). Vertical R6, top outline R3, bottom outline chamfered 1.5.
    part("block-three-blends", "block with vertical edges R6, its top outline rounded R3 and its bottom outline chamfered 1.5",
         {"block_length": 60, "block_width": 40, "block_height": 20, "corner_radius": 6, "top_radius": 3, "bottom_chamfer": 1.5},
         {"extrude": 1, "fillet": 2, "chamfer": 1},
         [
             box("block_length", "block_width", "block_height", "Three blends"),
             {"command": "solid.fillet", "params": {"edges": verticals(60, 40, 20), "radius": "corner_radius", "tangent_chain": False}},
             {"command": "solid.fillet", "params": {"edges": [[30, 0, 20]], "radius": "top_radius", "tangent_chain": True}},
             {"command": "solid.chamfer", "params": {"edges": [[30, 0, 0]], "distance": "bottom_chamfer", "tangent_chain": True}},
         ])

    # B6 (66). Every edge R3 with set-back G2 corners (6 along each edge).
    corners = [[x, y, z] for x in (0, 40) for y in (0, 30) for z in (0, 20)]
    part("block-setback-corners", "block with every edge rounded R3 and its corners set back 6 with curvature-continuous patches",
         {"block_length": 40, "block_width": 30, "block_height": 20, "edge_radius": 3, "setback": 6},
         {"extrude": 1, "fillet": 1},
         [
             box("block_length", "block_width", "block_height", "Setback corners"),
             {"command": "solid.fillet", "params": {"edges": mids(40, 30, 20), "radius": "edge_radius", "tangent_chain": False, "corner": "g2",
                                                    "setbacks": [{"vertex": c, "distance": "setback"} for c in corners]}},
         ])

    # B7 (67). One top edge rounded from R2 at one end to R6 at the other.
    part("block-variable-round", "block with one top edge rounded with a radius running from 2 to 6",
         {"block_length": 60, "block_width": 40, "block_height": 20, "start_radius": 2, "end_radius": 6},
         {"extrude": 1, "fillet": 1},
         [
             box("block_length", "block_width", "block_height", "Variable round"),
             {"command": "solid.fillet", "params": {"edges": [[30, 0, 20]], "type": "variable", "radius": "start_radius", "radius2": "end_radius",
                                                    "start": [0, 0, 20], "tangent_chain": False}},
         ])

    # B8 (68). A plate with a rounded-rectangle pocket: floor fillet R2 (concave), rim chamfer 1
    # (convex), both running round the R5 corners.
    part("pocket-floor-and-rim", "plate with a rounded-rectangle pocket, its floor edges filleted R2 and its rim chamfered 1",
         {"plate_length": 80, "plate_width": 60, "plate_thickness": 10, "pocket_length": 40, "pocket_width": 30, "pocket_depth": 6,
          "corner_radius": 5, "floor_radius": 2, "rim_chamfer": 1},
         {"extrude": 1, "pocket": 1, "fillet": 2, "chamfer": 1},
         [
             box("plate_length", "plate_width", "plate_thickness", "Pocket floor and rim"),
             {"command": "solid.box", "params": {"length": "pocket_length", "width": "pocket_width", "height": "pocket_depth", "corner": [20, 15, 4], "operation": "cut"}},
             {"command": "solid.fillet", "params": {"edges": [[20, 15, 7], [60, 15, 7], [60, 45, 7], [20, 45, 7]], "radius": "corner_radius", "tangent_chain": False}},
             {"command": "solid.fillet", "params": {"edges": [[40, 15, 4]], "radius": "floor_radius", "tangent_chain": True}},
             {"command": "solid.chamfer", "params": {"edges": [[40, 15, 10]], "distance": "rim_chamfer", "tangent_chain": True}},
         ])

    # B9 (69). A boss: foot fillet R3, top chamfer 1.
    part("boss-fillet-chamfer", "plate with a round boss, a fillet R3 at its foot and its top edge chamfered 1",
         {"plate_size": 60, "plate_thickness": 6, "boss_diameter": 20, "boss_height": 12, "foot_radius": 3, "top_chamfer": 1},
         {"extrude": 2, "fillet": 1, "chamfer": 1},
         [
             box("plate_size", "plate_size", "plate_thickness", "Boss fillet chamfer", corner=[-30, -30, 0]),
             {"command": "solid.cylinder", "params": {"diameter": "boss_diameter", "height": "boss_height", "base": [0, 0, 6], "operation": "join"}},
             {"command": "solid.fillet", "params": {"edges": [[10, 0, 6]], "radius": "foot_radius"}},
             {"command": "solid.chamfer", "params": {"edges": [[10, 0, 18]], "distance": "top_chamfer"}},
         ])

    # B10 (70). A turned pin along Y: both ends chamfered 1, a shoulder fillet R1, a groove with
    # R0.5 at its bottom corners.
    part("turned-pin-blends", "turned pin: a Ø12 shank and Ø18 head, both ends chamfered 1, the shoulder filleted R1, a groove with R0.5 corners",
         {"shank_diameter": 12, "head_diameter": 18, "shank_length": 40, "head_length": 10, "groove_depth": 1, "groove_width": 3,
          "end_chamfer": 1, "shoulder_radius": 1, "groove_radius": 0.5},
         {"revolve": 1, "chamfer": 2, "fillet": 2},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Pin profile"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [6, 0], [6, 14], [5, 14], [5, 17], [6, 17], [6, 40], [9, 40], [9, 50], [0, 50]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.revolve", "params": {"axis": "Y", "body_name": "Turned pin"}},
             {"command": "solid.chamfer", "params": {"edges": [[6, 0, 0]], "distance": "end_chamfer"}},
             {"command": "solid.chamfer", "params": {"edges": [[9, 50, 0]], "distance": "end_chamfer"}},
             {"command": "solid.fillet", "params": {"edges": [[6, 40, 0]], "radius": "shoulder_radius"}},
             {"command": "solid.fillet", "params": {"edges": [[5, 14, 0], [5, 17, 0]], "radius": "groove_radius"}},
         ])

    # B11 (71). An L bracket: inside bend R4, outside R8, two holes with 0.5 chamfers.
    part("l-bracket-blends", "L bracket with its inside bend filleted R4 and outside rounded R8, two holes in the base chamfered 0.5",
         {"base_length": 60, "bracket_width": 40, "thickness": 6, "upright_height": 50, "inside_radius": 4, "outside_radius": 8,
          "hole_diameter": 6, "hole_chamfer": 0.5},
         {"extrude": 2, "fillet": 2, "hole": 2, "chamfer": 1},
         [
             box("base_length", "bracket_width", "thickness", "L bracket blends"),
             {"command": "solid.box", "params": {"length": "thickness", "width": "bracket_width", "height": "upright_height", "operation": "join"}},
             {"command": "solid.fillet", "params": {"edges": [[6, 20, 6]], "radius": "inside_radius"}},
             {"command": "solid.fillet", "params": {"edges": [[0, 20, 0]], "radius": "outside_radius"}},
             {"command": "solid.hole", "params": {"position": [40, 12, 6], "diameter": "hole_diameter", "extent": "through_all"}},
             {"command": "solid.hole", "params": {"position": [40, 28, 6], "diameter": "hole_diameter", "extent": "through_all"}},
             {"command": "solid.chamfer", "params": {"edges": [[43, 12, 6], [43, 28, 6]], "distance": "hole_chamfer", "tangent_chain": False}},
         ])

    # B12 (72). A plate with a through slot: its top edge R1.5, its bottom edge chamfered 0.5.
    part("slot-round-and-chamfer", "plate with a through slot, the slot's top edge rounded R1.5 and its bottom edge chamfered 0.5",
         {"plate_length": 70, "plate_width": 40, "plate_thickness": 8, "slot_length": 28, "slot_width": 8, "slot_round": 1.5, "slot_chamfer": 0.5},
         {"extrude": 1, "cut": 1, "fillet": 1, "chamfer": 1},
         [
             box("plate_length", "plate_width", "plate_thickness", "Slot round and chamfer"),
             {"command": "solid.box", "params": {"length": 20, "width": "slot_width", "height": "plate_thickness", "corner": [25, 16, 0], "operation": "cut"}},
             {"command": "solid.cylinder", "params": {"diameter": "slot_width", "height": "plate_thickness", "base": [25, 20, 0], "operation": "cut"}},
             {"command": "solid.cylinder", "params": {"diameter": "slot_width", "height": "plate_thickness", "base": [45, 20, 0], "operation": "cut"}},
             {"command": "solid.fillet", "params": {"edges": [[35, 16, 8]], "radius": "slot_round", "tangent_chain": True}},
             {"command": "solid.chamfer", "params": {"edges": [[35, 16, 0]], "distance": "slot_chamfer", "tangent_chain": True}},
         ])

    # B13 (73). A five-point star plate: its 10 vertical corners R2 (convex at the tips, concave
    # between them), then its top edge R1 as one tangent chain.
    star = []
    for k in range(10):
        r = 30 if k % 2 == 0 else 15
        a = math.radians(90 + 36 * k)
        star.append([round(r * math.cos(a), 6), round(r * math.sin(a), 6)])
    mid = [round((star[0][0] + star[1][0]) / 2, 6), round((star[0][1] + star[1][1]) / 2, 6), 8]
    part("star-plate-blends", "five-point star plate, its vertical corners R2 (convex and concave) and its top edge R1 all round",
         {"outer_radius": 30, "inner_radius": 15, "plate_thickness": 8, "corner_radius": 2, "top_radius": 1},
         {"extrude": 1, "fillet": 2},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Star"}},
             {"command": "sketch.line", "params": {"points": star, "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "plate_thickness", "body_name": "Star plate blends"}},
             {"command": "solid.fillet", "params": {"edges": [[p[0], p[1], 4] for p in star], "radius": "corner_radius", "tangent_chain": False}},
             {"command": "solid.fillet", "params": {"edges": [mid], "radius": "top_radius", "tangent_chain": True}},
         ])

    # B14 (74). A chamfer given by a distance and an angle: 4 mm at 30°.
    part("angle-chamfer", "block with one top edge chamfered 4 mm at 30 degrees",
         {"block_length": 50, "block_width": 30, "block_height": 25, "chamfer_distance": 4, "chamfer_angle": 30},
         {"extrude": 1, "chamfer": 1},
         [
             box("block_length", "block_width", "block_height", "Angle chamfer"),
             {"command": "solid.chamfer", "params": {"edges": [[25, 0, 25]], "distance": "chamfer_distance", "angle": "chamfer_angle / 1 mm * 1 deg", "tangent_chain": False}},
         ])

    # B15 (75). A hex prism whose top corners are turned off at 30° (a cone intersect, as a nut's
    # chamfer is made: no solid.chamfer).
    s = 20 / math.sqrt(3)
    hexagon = [[round(s * math.cos(math.radians(60 * k)), 6), round(s * math.sin(math.radians(60 * k)), 6)] for k in range(6)]
    part("hex-cone-chamfer", "hex prism 20 across flats whose top corners are turned off by a 30 degree cone, as a nut's are",
         {"across_flats": 20, "prism_height": 15, "chamfer_angle": 30},
         {"extrude": 1, "revolve": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Hexagon"}},
             {"command": "sketch.line", "params": {"points": hexagon, "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "prism_height", "body_name": "Hex cone chamfer"}},
             # A frustum r = 10 at the top, widening at 30° from the top plane going down.
             {"command": "solid.cone", "params": {"radius": round(10 + 15 / math.tan(math.radians(30)), 6), "top_radius": 10, "height": 15, "operation": "intersect"}},
         ])

    # B16 (76). A roof-shaped prism: its 120° ridge rounded R2.
    ridge = round(10 + 20 * math.tan(math.radians(30)), 6)
    part("ridge-round", "prism with a roof-shaped section (slopes of 30 degrees), its 120 degree ridge rounded R2",
         {"prism_length": 50, "prism_width": 40, "wall_height": 10, "roof_slope": 30, "ridge_radius": 2},
         {"extrude": 1, "fillet": 1},
         [
             {"command": "sketch.create", "params": {"plane": "XY", "name": "Roof section"}},
             {"command": "sketch.line", "params": {"points": [[0, 0], [40, 0], [40, 10], [20, ridge], [0, 10]], "closed": True}},
             {"command": "sketch.finish", "params": {}},
             {"command": "solid.extrude", "params": {"distance": "prism_length", "body_name": "Ridge round"}},
             {"command": "solid.fillet", "params": {"edges": [[20, ridge, 25]], "radius": "ridge_radius"}},
         ])

    # B17 (77). A T-slot block with R1 in the slot head's four inside corners.
    part("t-slot-inside-rounds", "block with a T-slot along it, the four inside corners of the slot's head filleted R1",
         {"block_length": 60, "block_width": 40, "block_height": 30, "neck_width": 12, "head_width": 28, "inside_radius": 1},
         {"extrude": 1, "cut": 2, "fillet": 1},
         [
             box("block_length", "block_width", "block_height", "T slot inside rounds"),
             {"command": "solid.box", "params": {"length": "neck_width", "width": "block_width", "height": 10, "corner": [24, 0, 20], "operation": "cut"}},
             {"command": "solid.box", "params": {"length": "head_width", "width": "block_width", "height": 10, "corner": [16, 0, 10], "operation": "cut"}},
             {"command": "solid.fillet", "params": {"edges": [[16, 20, 10], [44, 20, 10], [16, 20, 20], [44, 20, 20]], "radius": "inside_radius", "tangent_chain": False}},
         ])

    # B18 (78). Four bosses, each with a foot fillet R1, patterned with the fillet.
    part("patterned-filleted-bosses", "plate with four round bosses, each with a foot fillet R1, the boss and its fillet patterned 2 x 2",
         {"plate_length": 80, "plate_width": 60, "plate_thickness": 6, "boss_diameter": 10, "boss_height": 8, "foot_radius": 1,
          "pitch_x": 50, "pitch_y": 30},
         {"extrude": 2, "fillet": 1, "pattern": 1},
         [
             box("plate_length", "plate_width", "plate_thickness", "Patterned filleted bosses"),
             {"command": "solid.cylinder", "params": {"diameter": "boss_diameter", "height": "boss_height", "base": [15, 15, 6], "operation": "join", "name": "Boss"}},
             {"command": "solid.fillet", "params": {"edges": [[20, 15, 6]], "radius": "foot_radius", "name": "Boss foot"}},
             {"command": "solid.pattern.rectangular", "params": {"features": ["Boss", "Boss foot"], "dir1": [1, 0, 0], "count1": 2, "spacing1": "pitch_x",
                                                                 "dir2": [0, 1, 0], "count2": 2, "spacing2": "pitch_y"}},
         ])

    # B19 (79). Top edges alternating: the long ones rounded R3, then the short ones chamfered 3.
    part("alternating-top-edges", "block whose two long top edges are rounded R3 and two short top edges chamfered 3",
         {"block_length": 60, "block_width": 40, "block_height": 20, "edge_radius": 3, "edge_chamfer": 3},
         {"extrude": 1, "fillet": 1, "chamfer": 1},
         [
             box("block_length", "block_width", "block_height", "Alternating top edges"),
             {"command": "solid.fillet", "params": {"edges": [[30, 0, 20], [30, 40, 20]], "radius": "edge_radius", "tangent_chain": False}},
             {"command": "solid.chamfer", "params": {"edges": [[0, 20, 20], [60, 20, 20]], "distance": "edge_chamfer", "tangent_chain": False}},
         ])

    # B20 (80). The cover block from the retired plan's worked example F1 (tag legacy-slice-design).
    part("cover-block", "Part F1's cover: block with vertical edges R6, top outline chamfered 1.5, bottom outline R1, four M6 clearance holes chamfered 0.5",
         {"plate_length": 80, "plate_width": 50, "plate_height": 20, "corner_radius": 6, "hole_pitch_x": 60, "hole_pitch_y": 30,
          "top_chamfer": 1.5, "bottom_round": 1, "hole_chamfer": 0.5},
         {"extrude": 1, "fillet": 2, "hole": 1, "pattern": 1, "chamfer": 2},
         [
             box("plate_length", "plate_width", "plate_height", "Cover", corner=[-40, -25, 0]),
             {"command": "solid.fillet", "params": {"body": "Cover", "edges": [[-40, -25, 10], [40, -25, 10], [40, 25, 10], [-40, 25, 10]], "radius": "corner_radius", "tangent_chain": False}},
             {"command": "solid.hole", "params": {"position": [-30, -15, 20], "clearance": "M6", "fit": "normal", "targets": ["Cover"]}},
             {"command": "solid.pattern.rectangular", "params": {"features": ["Hole1"], "dir1": [1, 0, 0], "count1": 2, "spacing1": "hole_pitch_x", "dir2": [0, 1, 0], "count2": 2, "spacing2": "hole_pitch_y"}},
             {"command": "solid.chamfer", "params": {"body": "Cover", "edges": [[0, -25, 20]], "distance": "top_chamfer", "tangent_chain": True}},
             {"command": "solid.fillet", "params": {"body": "Cover", "edges": [[0, -25, 0]], "radius": "bottom_round", "tangent_chain": True}},
             {"command": "solid.chamfer", "params": {"body": "Cover", "edges": [[-26.7, -15, 20], [33.3, -15, 20], [-26.7, 15, 20], [33.3, 15, 20]], "distance": "hole_chamfer", "tangent_chain": False}},
         ])
