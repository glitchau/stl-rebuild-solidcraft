"""Golden parts from 97, tier D: hydroponic-system parts in the style of the user's HYDRO STLs (decision 215).

The user's HYDRO parts are one family: thin-walled tubes joined by bayonets, branches at 45 degrees,
funnels with spokes, perforated strainers, caps, all with 45-degree shoulders for printing. These
parts are original designs in that family, not copies (the user's STLs are never committed or
uploaded, and this repository is public): a 60 mm tube system ("TS-60": 2.5 mm wall, three bayonet
lugs in each socket, an L-groove spigot on each spigot end), with ports, branches, a funnel, a
strainer, a cap, an elbow, a reducer, an impeller, a threaded bulkhead and its nut, a net cup and a
sensor lid. Each is drawn as a designer would draw it and has more features than tiers A-C (6 to 20),
several kinds interacting, as real parts do.

Turned parts turn about the world Y axis, their profiles drawn on the XY plane (sketch x is the
radius, sketch y the height), as in tiers A-C and the user's HYDRO STLs.
"""
import math

D2R = math.pi / 180

# TS-60, the tube system every bayonet part shares.
TUBE_R = 30.0        # outside radius
WALL = 2.5           # wall thickness
BORE_R = TUBE_R - WALL
SPIGOT_R = 27.3      # 0.2 clear of the socket's bore
SPIGOT_IN = SPIGOT_R - WALL
SPIGOT_L = 14.0      # spigot length; a 45-degree shoulder rises from it to the tube
SHOULDER = TUBE_R - SPIGOT_R
LUG_IN = 26.0        # lugs stand 1.5 into the socket's bore
LUG_TOP, LUG_H, LUG_ANGLE = 4.5, 4.0, 30
SLOT_FLOOR, SLOT_HALF = 25.8, 8.0          # entry slot: flat floor, 16 wide
GROOVE_Y0, GROOVE_Y1, GROOVE_ANGLE = 5.3, 9.7, 45

TS60_DIMS = {"tube_diameter": 60, "wall_thickness": 2.5, "spigot_diameter": 54.6, "spigot_length": 14,
             "lug_angle": 30, "lug_count": 3, "lug_depth": 1.5, "lug_height": 4, "groove_angle": 45, "slot_width": 16}


def r6(v):
    return round(v + 0.0, 6) + 0.0


def p2(p):
    return [r6(p[0]), r6(p[1])]


def p3(p):
    return [r6(p[0]), r6(p[1]), r6(p[2])]


def rot_y(p, phi):
    """Point p turned phi degrees about the Y axis (+X towards -Z), as a circular pattern turns."""
    c, s = math.cos(phi * D2R), math.sin(phi * D2R)
    return [p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c]


def radial(phi):
    """The plane through the Y axis at azimuth phi: sketch x points out at phi, sketch y along +Y."""
    d = rot_y([1, 0, 0], phi)
    return {"origin": [0, 0, 0], "x_dir": p3(d), "y_dir": [0, 1, 0]}


def sketch(name, plane="XY", offset=None):
    params = {"plane": plane, "name": name}
    if offset is not None:
        params["offset"] = offset
    return {"command": "sketch.create", "params": params}


def lines(points, closed=True):
    return {"command": "sketch.line", "params": {"points": [p2(p) for p in points], "closed": closed}}


def finish():
    return {"command": "sketch.finish", "params": {}}


def revolve(name, operation="new", angle=None, symmetric=False, axis="Y", body_name=None, targets=None):
    params = {"axis": axis, "name": name, "operation": operation}
    if angle is not None:
        params["angle"] = angle
    if symmetric:
        params["direction"] = "symmetric"
    if body_name:
        params["body_name"] = body_name
    if targets:
        params["targets"] = targets
    return {"command": "solid.revolve", "params": params}


def extrude(name, distance, operation="join", direction=None, through_all=False):
    params = {"distance": distance, "operation": operation, "name": name}
    if direction:
        params["direction"] = direction
    if through_all:
        params["through_all"] = True
    return {"command": "solid.extrude", "params": params}


def pattern(features, count, name, axis="Y"):
    return {"command": "solid.pattern.circular", "params": {"features": features, "axis": axis, "count": count, "name": name}}


def chamfer(name, edges, distance):
    return {"command": "solid.chamfer", "params": {"edges": [p3(e) for e in edges], "distance": distance, "name": name}}


def fillet(name, edges, radius):
    return {"command": "solid.fillet", "params": {"edges": [p3(e) for e in edges], "radius": radius, "name": name, "tangent_chain": True}}


def turned(name, points, body_name):
    """A turned base: the half profile on the XY plane, revolved all the way round Y."""
    return [sketch(f"{name} profile"), lines(points), finish(), revolve(name, body_name=body_name)]


def socket_lugs(rim, phase=0.0):
    """Three bayonet lugs inside a TS-60 socket whose rim is at height `rim`: each a partial revolve
    joined to the bore, then a circular pattern."""
    y1 = rim - LUG_TOP
    y0 = y1 - LUG_H
    return [
        sketch("Lug profile", radial(phase)),
        lines([(LUG_IN, y0), (BORE_R + 1.0, y0), (BORE_R + 1.0, y1), (LUG_IN, y1)]),
        finish(),
        revolve("Lug", "join", LUG_ANGLE, True),
        pattern(["Lug"], 3, "Lugs"),
    ]


def spigot_bayonet(bottom, floor=SLOT_FLOOR, half=SLOT_HALF, outside=TUBE_R - 1.5):
    """Three L-grooves on a spigot whose end is at height `bottom` (TS-60 unless the sizes are
    given): an axial entry slot (an extrude cut with a flat floor) and a groove round from it (a
    partial revolve cut), patterned."""
    top = bottom + GROOVE_Y1
    return [
        sketch("Entry slot sketch", "YZ", offset=floor),
        lines([(bottom - 1, -half), (top, -half), (top, half), (bottom - 1, half)]),
        finish(),
        extrude("Entry slot", 5, "cut"),
        sketch("Groove profile", radial(GROOVE_ANGLE / 2)),
        lines([(floor, bottom + GROOVE_Y0), (outside, bottom + GROOVE_Y0), (outside, top), (floor, top)]),
        finish(),
        revolve("Groove", "cut", GROOVE_ANGLE, True),
        pattern(["Entry slot", "Groove"], 3, "Bayonet"),
    ]


def arc(center, start, end, clockwise):
    return {"command": "sketch.arc.center_point", "params": {"center": p2(center), "start": p2(start), "end": p2(end), "clockwise": clockwise}}


def circle(center, radius):
    return {"command": "sketch.circle.center", "params": {"center": p2(center), "radius": r6(radius)}}


def hole(position, diameter, **more):
    return {"command": "solid.hole", "params": dict({"position": p3(position), "diameter": diameter}, **more)}


def hexagon(across_flats):
    """A hexagon centred on the sketch origin, two flats square to sketch x."""
    r = across_flats / 2 / math.cos(30 * D2R)
    return [(r * math.cos((30 + 60 * k) * D2R), r * math.sin((30 + 60 * k) * D2R)) for k in range(6)]


def add(part):
    # D1 (97). A tower segment with four planting ports: a solid turned blank with a spigot, four
    # ports at 45 degrees joined and patterned, shelled open at both ends and every port, then the
    # socket's lugs, the spigot's L-grooves and the rims chamfered.
    length, port_y, port_len = 150.0, 40.0, 85.0
    axis = [math.cos(45 * D2R), math.sin(45 * D2R), 0.0]
    port_end = [port_len * axis[0], port_y + port_len * axis[1], 0.0]
    ends = [rot_y(port_end, 90 * k) for k in range(4)]
    rims = [[e[0] + 20 * s[0], e[1], e[2] + 20 * s[2]] for e, s in ((e, rot_y([0, 0, 1], 90 * k)) for k, e in enumerate(ends))]
    part("tower-segment-ports", "TS-60 tower segment 150 long with four 40 mm planting ports at 45 degrees, shelled 2.5 mm, "
         "three bayonet lugs in its socket, three L-grooves on its spigot, rims chamfered",
         dict(TS60_DIMS, tube_length=150, port_diameter=40, port_angle=45, port_count=4, port_length=85, port_height=40, rim_chamfer=1),
         {"revolve": 3, "extrude": 1, "pattern": 3, "shell": 1, "cut": 1, "chamfer": 1},
         turned("Body", [(0, 0), (SPIGOT_R, 0), (SPIGOT_R, SPIGOT_L), (TUBE_R, SPIGOT_L + SHOULDER), (TUBE_R, length), (0, length)], "Tower segment")
         + [
             {"command": "solid.cylinder", "params": {"diameter": "port_diameter", "height": "port_length", "base": [0, port_y, 0], "axis": p3(axis),
                                                     "operation": "join", "name": "Port"}},
             pattern(["Port"], 4, "Ports"),
             {"command": "solid.shell", "params": {"faces": [[10, length, 0], [10, 0, 0]] + [p3(e) for e in ends], "thickness": "wall_thickness", "name": "Shell"}},
         ]
         + socket_lugs(length)
         + spigot_bayonet(0.0)
         + [chamfer("Rim chamfers", [[BORE_R, length, 0]] + rims, "rim_chamfer")])

    # D2 (98). A three-way hub: a TS-60 hub with three 50 mm branches rising at 45 degrees, 120
    # apart, shelled open at the hub's ends and every branch; an O-ring groove round each branch's
    # end; the hub's socket lugs and spigot L-grooves.
    hub_len, base_y, br_len, br_r = 110.0, 25.0, 90.0, 25.0
    d = rot_y([math.cos(45 * D2R), math.sin(45 * D2R), 0.0], 60)
    up = rot_y([-math.sin(45 * D2R), math.cos(45 * D2R), 0.0], 60)
    br_ends = [rot_y([br_len * d[0], base_y + br_len * d[1], br_len * d[2]], 120 * k) for k in range(3)]
    br_rims = [rot_y([br_len * d[0] + br_r * up[0], base_y + br_len * d[1] + br_r * up[1], br_len * d[2] + br_r * up[2]], 120 * k) for k in range(3)]
    part("three-way-hub", "TS-60 hub 110 long with three 50 mm branches at 45 degrees and 120 apart, shelled 2.5 mm, "
         "an O-ring groove near each branch end, three bayonet lugs in its socket and three L-grooves on its spigot",
         dict(TS60_DIMS, hub_length=110, branch_diameter=50, branch_angle=45, branch_count=3, branch_length=90, branch_height=25,
              groove_width=3, groove_depth=1.2, rim_chamfer=1),
         {"revolve": 4, "extrude": 1, "pattern": 4, "shell": 1, "cut": 1, "chamfer": 1},
         turned("Hub", [(0, 0), (SPIGOT_R, 0), (SPIGOT_R, SPIGOT_L), (TUBE_R, SPIGOT_L + SHOULDER), (TUBE_R, hub_len), (0, hub_len)], "Three-way hub")
         + [
             {"command": "solid.cylinder", "params": {"diameter": "branch_diameter", "height": "branch_length", "base": [0, base_y, 0], "axis": p3(d),
                                                     "operation": "join", "name": "Branch"}},
             pattern(["Branch"], 3, "Branches"),
             {"command": "solid.shell", "params": {"faces": [[10, hub_len, 0], [10, 0, 0]] + [p3(e) for e in br_ends], "thickness": "wall_thickness", "name": "Shell"}},
             sketch("Branch groove profile", {"origin": [0, base_y, 0], "x_dir": p3(d), "y_dir": p3(up)}),
             lines([(br_len - 11, br_r - 1.2), (br_len - 8, br_r - 1.2), (br_len - 8, br_r + 1), (br_len - 11, br_r + 1)]),
             finish(),
             revolve("Branch groove", "cut", axis={"origin": [0, base_y, 0], "dir": p3(d)}),
             pattern(["Branch groove"], 3, "Branch grooves"),
         ]
         + socket_lugs(hub_len)
         + spigot_bayonet(0.0)
         + [chamfer("Rim chamfers", [[BORE_R, hub_len, 0]] + br_rims, "rim_chamfer")])

    # D3 (99). A funnel: a TS-60 socket over a 40-degree cone down to a spout, with a drip hub in
    # the spout held by four spokes whose sides slope 45 degrees; overflow windows in the socket;
    # the socket's lugs.
    tan40, off = math.tan(40 * D2R), WALL / math.cos(40 * D2R)
    y7 = 40 - (BORE_R - 12) / tan40
    y3 = y7 + (TUBE_R - 12 - off) / tan40
    y4 = y7 + (14.5 - 12 - off) / tan40
    part("funnel-spoked", "TS-60 socket over a 40-degree funnel cone and a spout, a drip hub held in the spout by four spokes "
         "with 45-degree sides, three overflow windows in the socket, three bayonet lugs, the rims chamfered",
         dict(TS60_DIMS, socket_length=20, cone_angle=40, spout_diameter=29, spout_bore=24, hub_diameter=12, hub_bore=6,
              spoke_count=4, spoke_width=6, spoke_height=2, window_angle=40, window_count=3, window_height=7, rim_chamfer=1),
         {"revolve": 3, "extrude": 1, "pattern": 3, "chamfer": 1},
         [
             sketch("Funnel profile"),
             lines([(BORE_R, 60), (TUBE_R, 60), (TUBE_R, y3), (14.5, y4), (14.5, 10), (12, 10), (12, y7), (BORE_R, 40)]),
             lines([(3, 10), (6, 10), (6, 20), (3, 20)]),
             finish(),
             revolve("Funnel", body_name="Funnel"),
             sketch("Spoke sketch", "YZ", offset=5.5),
             lines([(10, -3), (12, -1), (12, 1), (10, 3)]),
             finish(),
             extrude("Spoke", 7, "join"),
             pattern(["Spoke"], 4, "Spokes"),
             sketch("Window profile", radial(60)),
             lines([(BORE_R - 0.5, 42), (TUBE_R + 1, 42), (TUBE_R + 1, 49), (BORE_R - 0.5, 49)]),
             finish(),
             revolve("Window", "cut", 40, True),
             pattern(["Window"], 3, "Windows"),
         ]
         + socket_lugs(60.0)
         + [chamfer("Rim chamfers", [[TUBE_R, 60, 0], [14.5, 10, 0]], "rim_chamfer")])

    # D4 (100). A strainer: a TS-60 section with a perforated floor and a collar to seat a net
    # cup; four rings of holes, each a hole and a circular pattern; four windows in the wall; the
    # socket's lugs and the spigot's L-grooves.
    part("strainer-perforated", "TS-60 strainer section 50 long: a 2 mm floor with a collar, 37 holes of 3.5 mm in a centre hole "
         "and rings of 6, 12 and 18, four 30-degree windows, three bayonet lugs, three L-grooves on the spigot",
         dict(TS60_DIMS, section_length=50, floor_thickness=2, floor_height=20, collar_diameter=36, collar_height=8,
              hole_diameter=3.5, ring_1_diameter=11, ring_1_count=6, ring_2_diameter=22, ring_2_count=12, ring_3_diameter=43, ring_3_count=18,
              window_angle=30, window_count=4, window_height=10, rim_chamfer=1),
         {"revolve": 4, "hole": 4, "pattern": 6, "cut": 1, "chamfer": 1},
         turned("Strainer", [(SPIGOT_IN, 0), (SPIGOT_R, 0), (SPIGOT_R, SPIGOT_L), (TUBE_R, SPIGOT_L + SHOULDER), (TUBE_R, 50), (BORE_R, 50),
                             (BORE_R, 22), (18, 22), (18, 30), (16, 30), (16, 22), (0, 22), (0, 20), (BORE_R, 20), (BORE_R, SPIGOT_L + SHOULDER),
                             (SPIGOT_IN, SPIGOT_L)], "Strainer")
         + [
             hole([0, 22, 0], "hole_diameter"),
             hole([5.5, 22, 0], "hole_diameter"),
             pattern(["Hole2"], 6, "Ring 1"),
             hole([11, 22, 0], "hole_diameter"),
             pattern(["Hole3"], 12, "Ring 2"),
             hole([21.5, 22, 0], "hole_diameter"),
             pattern(["Hole4"], 18, "Ring 3"),
             sketch("Window profile", radial(45)),
             lines([(BORE_R - 0.5, 28), (TUBE_R + 1, 28), (TUBE_R + 1, 38), (BORE_R - 0.5, 38)]),
             finish(),
             revolve("Window", "cut", 30, True),
             pattern(["Window"], 4, "Windows"),
         ]
         + socket_lugs(50.0)
         + spigot_bayonet(0.0)
         + [chamfer("Mouth chamfer", [[BORE_R, 50, 0]], "rim_chamfer")])

    # D5 (101). An end cap: a spigot with L-grooves under a gripping flange, a closed top with a
    # hose-barb drain on its axis, twelve grip ribs round the flange and four vent holes.
    part("end-cap-drain", "TS-60 end cap: spigot with three L-grooves, a 66 mm flange with twelve grip ribs, a closed top with "
         "a two-step hose barb drain on its axis and four 3 mm vent holes, the spigot end and barb tip chamfered",
         dict(TS60_DIMS, flange_diameter=66, flange_height=9, top_thickness=3, barb_diameter=15, barb_base_diameter=12, barb_bore=7,
              barb_length=22, rib_count=12, rib_width=2, rib_height=6, vent_diameter=3, vent_count=4, vent_circle=30, edge_chamfer=0.8),
         {"revolve": 2, "chamfer": 1, "extrude": 1, "pattern": 3, "hole": 1, "cut": 1},
         turned("Cap", [(SPIGOT_IN, 0), (SPIGOT_R, 0), (SPIGOT_R, SPIGOT_L), (33, SPIGOT_L), (33, 21), (31, 23), (6, 23), (6, 30), (7.5, 30),
                        (6, 36), (7.5, 36), (6, 42), (6, 45), (3.5, 45), (3.5, 20), (SPIGOT_IN, 20)], "End cap")
         + [
             chamfer("Edge chamfers", [[SPIGOT_R, 0, 0], [6, 45, 0]], "edge_chamfer"),
             sketch("Rib sketch", "XZ", offset=SPIGOT_L),
             lines([(32.5, -1), (34.5, -1), (34.5, 1), (32.5, 1)]),
             finish(),
             extrude("Rib", 6, "join"),
             pattern(["Rib"], 12, "Ribs"),
             hole([15, 23, 0], "vent_diameter"),
             pattern(["Hole1"], 4, "Vents"),
         ]
         + spigot_bayonet(0.0))

    # D6 (102). A 90-degree elbow: the bend a ring revolved 90 degrees about an axis 60 mm off the
    # tube's, a straight socket on the outlet with three lugs, and on the inlet a spigot with its
    # shoulder (a revolve) and three L-grooves.
    part("elbow-90-bayonet", "TS-60 90-degree elbow, bend radius 60: the bend a partial revolve of the tube's ring, a 35 mm "
         "socket on the outlet with three bayonet lugs, a spigot with three L-grooves on the inlet, the socket mouth chamfered",
         dict(TS60_DIMS, bend_radius=60, bend_angle=90, socket_length=35, rim_chamfer=1),
         {"revolve": 4, "extrude": 1, "pattern": 2, "cut": 1, "chamfer": 1},
         [
             sketch("Bend profile", "XZ"),
             circle((0, 0), TUBE_R),
             circle((0, 0), BORE_R),
             finish(),
             revolve("Bend", angle=90, axis={"origin": [60, 0, 0], "dir": [0, 0, -1]}, body_name="Elbow"),
             sketch("Socket sketch", "YZ", offset=60),
             circle((60, 0), TUBE_R),
             circle((60, 0), BORE_R),
             finish(),
             extrude("Socket", "socket_length", "join"),
             sketch("Spigot profile"),
             lines([(SPIGOT_IN, -(SPIGOT_L + SHOULDER)), (SPIGOT_R, -(SPIGOT_L + SHOULDER)), (SPIGOT_R, -SHOULDER), (TUBE_R, 0), (SPIGOT_IN, 0)]),
             finish(),
             revolve("Spigot", "join"),
             sketch("Lug profile", {"origin": [0, 60, 0], "x_dir": [1, 0, 0], "y_dir": [0, 1, 0]}),
             lines([(95 - LUG_TOP - LUG_H, LUG_IN), (95 - LUG_TOP, LUG_IN), (95 - LUG_TOP, BORE_R + 1), (95 - LUG_TOP - LUG_H, BORE_R + 1)]),
             finish(),
             revolve("Lug", "join", LUG_ANGLE, True, axis={"origin": [0, 60, 0], "dir": [1, 0, 0]}),
             pattern(["Lug"], 3, "Lugs", axis={"origin": [0, 60, 0], "dir": [1, 0, 0]}),
         ]
         + spigot_bayonet(-(SPIGOT_L + SHOULDER))
         + [chamfer("Mouth chamfer", [[95, 60 + BORE_R, 0]], "rim_chamfer")])

    # D7 (103). A reducer: a TS-60 socket narrowing by a 45-degree cone to a TS-40 spigot, the cone's
    # corners filleted, eight grip ribs on the socket, its lugs, and the small spigot's L-grooves.
    part("reducer-coupler", "TS-60 socket to TS-40 spigot reducer: a 45-degree cone with filleted corners, eight grip ribs on "
         "the socket, three bayonet lugs, three L-grooves on the 34.6 mm spigot, the mouth chamfered",
         dict(TS60_DIMS, small_diameter=40, small_spigot_diameter=34.6, small_wall=2.3, length=70, cone_angle=45, outer_fillet=5,
              inner_fillet=3, rib_count=8, rib_width=2, rib_length=20, rim_chamfer=1),
         {"revolve": 3, "fillet": 2, "pattern": 3, "extrude": 1, "cut": 1, "chamfer": 1},
         turned("Reducer", [(15, 0), (17.3, 0), (17.3, 14), (20, 16.7), (20, 25), (30, 35), (30, 70), (BORE_R, 70), (BORE_R, 37.5),
                            (17.5, 27.5), (17.5, 17), (15, 14.5)], "Reducer")
         + [
             fillet("Cone round", [[30, 35, 0]], "outer_fillet"),
             fillet("Neck round", [[20, 25, 0]], "inner_fillet"),
         ]
         + socket_lugs(70.0)
         + [
             sketch("Rib sketch", "XZ", offset=45),
             lines([(29.5, -1), (31.5, -1), (31.5, 1), (29.5, 1)]),
             finish(),
             extrude("Rib", "rib_length", "join"),
             pattern(["Rib"], 8, "Ribs"),
         ]
         + spigot_bayonet(0.0, floor=16.3, half=6.0, outside=18.5)
         + [chamfer("Mouth chamfer", [[BORE_R, 70, 0]], "rim_chamfer")])

    # D8 (104). A pump impeller: a backplate and hub, six curved vanes (each an extrude of a band
    # between two arcs, patterned), six balance holes between them, a D bore cut through, the hub
    # chamfered.
    a, b = (8.5, 0.0), (33 * math.cos(-60 * D2R), 33 * math.sin(-60 * D2R))
    mx, my, ab = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (b[0] - a[0], b[1] - a[1])
    n = math.hypot(*ab)
    cx, cy = mx + 15 * ab[1] / n, my - 15 * ab[0] / n
    rho = math.hypot(a[0] - cx, a[1] - cy)
    ta, tb = math.atan2(a[1] - cy, a[0] - cx), math.atan2(b[1] - cy, b[0] - cx)
    sweep = (tb - ta + math.pi) % (2 * math.pi) - math.pi
    at = lambda r, t: (cx + r * math.cos(t), cy + r * math.sin(t))
    # The balance holes sit halfway between two vanes at radius 18.
    t18 = next(ta + sweep * k / 400 for k in range(401) if math.hypot(*at(rho, ta + sweep * k / 400)) >= 18)
    p18 = at(rho, t18)
    hole_angle = math.degrees(math.atan2(-p18[1], p18[0])) + 30   # world azimuth (sketch y is -Z)
    part("pump-impeller", "open pump impeller: a 70 mm backplate with a 16 mm hub, six curved vanes 2 mm thick and 9 tall, "
         "six 4 mm balance holes, a 6 mm D bore through, the hub chamfered",
         {"plate_diameter": 70, "plate_thickness": 3, "hub_diameter": 16, "hub_height": 15, "vane_count": 6, "vane_thickness": 2,
          "vane_height": 9, "balance_hole_diameter": 4, "balance_hole_circle": 36, "bore_diameter": 6, "bore_flat": 2.2, "hub_chamfer": 0.8},
         {"revolve": 1, "extrude": 1, "pattern": 2, "hole": 1, "cut": 1, "chamfer": 1},
         turned("Impeller", [(0, 0), (35, 0), (35, 3), (8, 3), (8, 15), (0, 15)], "Impeller")
         + [
             sketch("Vane sketch", "XZ", offset=3),
             arc((cx, cy), at(rho + 1, ta), at(rho + 1, tb), sweep < 0),
             {"command": "sketch.line", "params": {"points": [p2(at(rho + 1, tb)), p2(at(rho - 1, tb))], "closed": False}},
             arc((cx, cy), at(rho - 1, tb), at(rho - 1, ta), sweep > 0),
             {"command": "sketch.line", "params": {"points": [p2(at(rho - 1, ta)), p2(at(rho + 1, ta))], "closed": False}},
             finish(),
             extrude("Vane", "vane_height", "join"),
             pattern(["Vane"], 6, "Vanes"),
             hole(rot_y([18, 3, 0], hole_angle), "balance_hole_diameter"),
             pattern(["Hole1"], 6, "Balance holes"),
             sketch("Bore sketch", "XZ", offset=15),
             arc((0, 0), (2.2, math.sqrt(9 - 2.2 ** 2)), (2.2, -math.sqrt(9 - 2.2 ** 2)), False),
             {"command": "sketch.line", "params": {"points": [[2.2, r6(-math.sqrt(9 - 2.2 ** 2))], [2.2, r6(math.sqrt(9 - 2.2 ** 2))]], "closed": False}},
             finish(),
             extrude("D bore", 20, "cut", direction="negative"),
             chamfer("Hub chamfer", [[8, 15, 0]], "hub_chamfer"),
         ])

    # D9 (105). A bulkhead fitting: a hex flange, a threaded shank and a hose barb (one revolve),
    # bored through, an M24x1.5 modelled thread on the shank, an O-ring groove in the flange's face.
    part("bulkhead-fitting", "bulkhead fitting: 36 mm hex flange 6 thick, a 24 mm shank 24 long with a modelled M24x1.5 thread, "
         "a two-step 18 mm hose barb below, a 10 mm bore through, an O-ring groove 3 wide and 1 deep in the flange's face",
         {"hex_across_flats": 36, "flange_thickness": 6, "shank_diameter": 24, "shank_length": 24, "thread_pitch": 1.5,
          "barb_diameter": 18, "barb_length": 25, "bore_diameter": 10, "groove_inner_diameter": 27, "groove_width": 3, "groove_depth": 1,
          "bore_chamfer": 0.5},
         {"extrude": 1, "revolve": 2, "hole": 1, "thread": 1, "chamfer": 1},
         [
             sketch("Hex sketch", "XZ"),
             lines(hexagon(36)),
             finish(),
             {"command": "solid.extrude", "params": {"distance": "flange_thickness", "operation": "new", "name": "Hex flange", "body_name": "Bulkhead"}},
             sketch("Shank and barb profile"),
             lines([(0, -25), (6.5, -25), (9, -19), (7.5, -19), (9, -13), (7.5, -13), (7.5, 3), (12, 3), (12, 30), (0, 30)]),
             finish(),
             revolve("Shank and barb", "join"),
             hole([0, 30, 0], "bore_diameter"),
             sketch("Groove profile"),
             lines([(13.5, 5), (16.5, 5), (16.5, 6.5), (13.5, 6.5)]),
             finish(),
             revolve("O-ring groove", "cut"),
             chamfer("Bore chamfer", [[5, 30, 0]], "bore_chamfer"),
             {"command": "solid.thread", "params": {"face": [12, 18, 0], "designation": "M24x1.5", "modeled": True, "name": "Shank thread"}},
         ])

    # D10 (106). Its gland nut: a hex with a collar, an M24x1.5 modelled tapped hole, the hex's
    # corners chamfered 30 degrees both sides (one revolve cut of two triangles), six spanner
    # notches in the collar.
    part("gland-nut", "gland nut for the bulkhead: 36 mm hex 12 thick, a 33 mm collar 3 high with six spanner notches, a modelled "
         "M24x1.5 tapped hole through, the hex's corners chamfered 30 degrees on both faces",
         {"hex_across_flats": 36, "nut_thickness": 12, "collar_diameter": 33, "collar_height": 3, "thread_pitch": 1.5,
          "corner_chamfer_angle": 30, "notch_count": 6, "notch_width": 3, "notch_depth": 2.5, "collar_chamfer": 1},
         {"extrude": 1, "revolve": 2, "tapped hole": 1, "cut": 1, "pattern": 1, "chamfer": 1},
         [
             sketch("Hex sketch", "XZ"),
             lines(hexagon(36)),
             finish(),
             {"command": "solid.extrude", "params": {"distance": "nut_thickness", "operation": "new", "name": "Hex", "body_name": "Gland nut"}},
             sketch("Collar profile"),
             lines([(0, 11), (16.5, 11), (16.5, 15), (0, 15)]),
             finish(),
             revolve("Collar", "join"),
             sketch("Corner chamfer profile"),
             lines([(17.134, -0.5), (22.33, -0.5), (22.33, 2.5)]),
             lines([(17.134, 12.5), (22.33, 12.5), (22.33, 9.5)]),
             finish(),
             revolve("Corner chamfers", "cut"),
             chamfer("Collar chamfer", [[16.5, 15, 0]], "collar_chamfer"),
             sketch("Notch sketch", "XZ", offset=15),
             lines([(14.5, -1.5), (17.5, -1.5), (17.5, 1.5), (14.5, 1.5)]),
             finish(),
             extrude("Notch", 2.5, "cut", direction="negative"),
             pattern(["Notch"], 6, "Notches"),
             {"command": "solid.hole", "params": {"position": [0, 15, 0], "thread": "M24x1.5", "modeled": True}},
         ])

    # D11 (107). A net cup: a tapered cup with a rim flange (one revolve), the flange's foot
    # filleted and its edge chamfered, twelve wall slots and six floor slots (each a cut and a
    # pattern), a centre hole.
    off = 1.6 / math.cos(math.atan(8 / 58))
    inner = lambda y: 22 - off + 8 / 58 * y
    part("net-cup", "hydroponic net cup 60 tall: a tapered 1.6 mm wall from 44 to 60 mm across, a 66 mm rim flange, twelve 4 mm "
         "wall slots, six 3 mm radial floor slots, an 8 mm centre hole, the flange's foot filleted R1.5 and its edge chamfered",
         {"cup_height": 60, "bottom_diameter": 44, "top_diameter": 60, "wall_thickness": 1.6, "flange_diameter": 66, "flange_thickness": 2,
          "wall_slot_width": 4, "wall_slot_count": 12, "wall_slot_length": 42, "floor_slot_width": 3, "floor_slot_count": 6,
          "floor_slot_length": 12, "centre_hole_diameter": 8, "foot_fillet": 1.5, "edge_chamfer": 0.6},
         {"revolve": 1, "fillet": 1, "chamfer": 1, "cut": 2, "pattern": 2, "hole": 1},
         turned("Cup", [(0, 0), (22, 0), (30, 58), (33, 58), (33, 60), (inner(60), 60), (inner(1.6), 1.6), (0, 1.6)], "Net cup")
         + [
             fillet("Flange foot", [[30, 58, 0]], "foot_fillet"),
             chamfer("Flange edge", [[33, 60, 0]], "edge_chamfer"),
             sketch("Wall slot sketch"),
             lines([(15, 8), (36, 8), (36, 50), (15, 50)]),
             finish(),
             extrude("Wall slot", "wall_slot_width", "cut", direction="symmetric"),
             pattern(["Wall slot"], 12, "Wall slots"),
             sketch("Floor slot sketch", "XZ"),
             lines([(6, -1.5), (18, -1.5), (18, 1.5), (6, 1.5)]),
             finish(),
             extrude("Floor slot", 3, "cut"),
             pattern(["Floor slot"], 6, "Floor slots"),
             hole([0, 1.6, 0], "centre_hole_diameter"),
         ])

    # D12 (108). A sensor lid: a closed TS-60 head on a spigot, chamfered; two flats (a cut and its
    # mirror); a side port (a boss on X and a counterbored hole into the cavity); a top boss with a
    # modelled M16x1.5 tapped hole; a mounting ear with a hole; the spigot's L-grooves.
    part("sensor-lid", "TS-60 sensor lid: a 64 mm head 26 tall closed on top, two flats 58 apart, an 18 mm side port boss with an "
         "8 mm hole counterbored 12, a 24 mm top boss with a modelled M16x1.5 tapped hole, a round-ended mounting ear with a 5 mm "
         "hole, three L-grooves on the spigot, the head's top edge chamfered",
         dict(TS60_DIMS, head_diameter=64, head_height=26, top_thickness=3, flat_distance=58, port_diameter=18, port_length=14,
              port_height=27, port_hole_diameter=8, port_counterbore_diameter=12, port_counterbore_depth=3, top_boss_diameter=24,
              top_boss_height=10, ear_width=14, ear_thickness=4, ear_hole_diameter=5, top_chamfer=1.5),
         {"revolve": 2, "chamfer": 1, "cut": 2, "mirror": 1, "extrude": 3, "hole": 2, "tapped hole": 1, "pattern": 1},
         turned("Head", [(SPIGOT_IN, 0), (SPIGOT_R, 0), (SPIGOT_R, SPIGOT_L), (32, SPIGOT_L), (32, 40), (0, 40), (0, 37), (29, 37), (29, 18.2),
                         (SPIGOT_IN, SPIGOT_L)], "Sensor lid")
         + [
             chamfer("Top chamfer", [[32, 40, 0]], "top_chamfer"),
             sketch("Flat sketch", "XY", offset=29),
             lines([(-40, 13), (40, 13), (40, 41), (-40, 41)]),
             finish(),
             extrude("Flat", 10, "cut"),
             {"command": "solid.mirror", "params": {"features": ["Flat"], "plane": "XY", "name": "Flat mirror", "combine": True}},
             {"command": "solid.cylinder", "params": {"diameter": "port_diameter", "height": "port_length", "base": [28, 27, 0], "axis": "X",
                                                     "operation": "join", "name": "Port boss"}},
             hole([42, 27, 0], "port_hole_diameter", type="counterbore", cb_diameter="port_counterbore_diameter", cb_depth="port_counterbore_depth", depth=14),
             {"command": "solid.cylinder", "params": {"diameter": "top_boss_diameter", "height": "top_boss_height", "base": [0, 40, 0], "axis": "Y",
                                                     "operation": "join", "name": "Top boss"}},
             {"command": "solid.hole", "params": {"position": [0, 50, 0], "thread": "M16x1.5", "modeled": True}},
             sketch("Ear sketch", "XZ", offset=SPIGOT_L),
             {"command": "sketch.line", "params": {"points": [[-31, 7], [-44, 7]], "closed": False}},
             arc((-44, 0), (-44, 7), (-44, -7), False),
             {"command": "sketch.line", "params": {"points": [[-44, -7], [-31, -7], [-31, 7]], "closed": False}},
             finish(),
             extrude("Ear", "ear_thickness", "join"),
             hole([-44, 18, 0], "ear_hole_diameter"),
         ]
         + spigot_bayonet(0.0))
