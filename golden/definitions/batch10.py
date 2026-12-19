"""Golden parts from 111, tier F: lofts (issue #9, part 7).

Each has one loft between two sections on parallel planes: a transition that no extrude, tapered
extrude or revolve makes. The parts are small, so that nothing else decides the result.
"""
from batch8 import finish, hole, sketch


def dimensioned(creator, params, dimensions):
    return {"command": "sketch.draw.dimensioned", "params": {"command": creator, "params": params, "dimensions": dimensions}}


def loft(name, sections, operation="join", body_name=None, targets=None):
    params = {"sections": [{"sketch": s} for s in sections], "operation": operation, "name": name}
    if body_name:
        params["body_name"] = body_name
    if targets:
        params["targets"] = targets
    return {"command": "solid.loft", "params": params}


def add(part):
    # F1 (111). A round flange with a square-to-round neck lofted on it and a bore through both.
    part("lofted-neck", "round flange 60 across and 5 thick, a neck lofted 30 high from a 20 mm square on it to a 12 mm circle, "
         "a 6 mm bore through both",
         dict(flange_diameter=60, flange_thickness=5, neck_width=20, neck_height=30, neck_top_diameter=12, bore_diameter=6),
         {"extrude": 1, "loft": 1, "hole": 1},
         [{"command": "solid.cylinder", "params": {"diameter": "flange_diameter", "height": "flange_thickness", "base": [0, 0, 0], "body_name": "Lofted neck", "operation": "new"}},
          sketch("Neck base", offset="flange_thickness"),
          dimensioned("sketch.rectangle.center", {"center": [0, 0], "corner": [10, 10]}, {"width": "neck_width", "height": "neck_width"}),
          finish(),
          sketch("Neck top", offset="flange_thickness + neck_height"),
          dimensioned("sketch.circle.center", {"center": [0, 0], "radius": 6}, {"diameter": "neck_top_diameter"}),
          finish(),
          loft("Neck", ["Neck base", "Neck top"], targets=["Lofted neck"]),
          hole([0, 0, 35], "bore_diameter", extent="through_all", name="Bore")])

    # F2 (112). A rectangular duct transition: a wide, low opening lofted to a narrow, tall one,
    # turned a quarter of the way round, as a block a later part could shell.
    part("lofted-transition", "block lofted 25 high from a 40 x 20 rectangle to a 20 x 30 rectangle, centred on one axis",
         dict(inlet_width=40, inlet_depth=20, outlet_width=20, outlet_depth=30, transition_height=25),
         {"loft": 1},
         [sketch("Inlet"),
          dimensioned("sketch.rectangle.center", {"center": [0, 0], "corner": [20, 10]}, {"width": "inlet_width", "height": "inlet_depth"}),
          finish(),
          sketch("Outlet", offset="transition_height"),
          dimensioned("sketch.rectangle.center", {"center": [0, 0], "corner": [10, 15]}, {"width": "outlet_width", "height": "outlet_depth"}),
          finish(),
          loft("Transition", ["Inlet", "Outlet"], operation="new", body_name="Lofted transition")])
