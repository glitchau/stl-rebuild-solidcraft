"""Gate G2 as face-kind agreement (decision 218, milestone T1).

SolidCraft names each face of a body by the timeline feature that made it and its role
(`F2:side:l6`, `F3:bore:side:0`), and a design's document.json gives each feature id's type and
operation. Each face of the original is matched with the rebuilt face on the same surface, and the
two agree when the features that made them are of compatible kinds: a hole and a revolved cut of
the same cylinder agree, as do a pocket and an extruded cut, but a turned body rebuilt as extrudes
does not. The measure is the share of the original's area that agrees.

    agreement(original_sc, original_body, rebuilt_sc, rebuilt_body, cli) -> {"share", "faces", ...}

`cli(args)` runs the SolidCraft CLI and returns its stdout (golden/run.py's).
"""
import json
import math
import os
import tempfile
import zipfile

# Kinds a feature can be read as. A cylinder primitive is an extrude of a circle or a revolve of a
# rectangle alike; every cut and hole removes material the same way, whatever drew it.
ADD_EXTRUDE, ADD_REVOLVE, CUT = "add by extrude", "add by revolve", "cut"


def kinds_of(feature, by_id, seen=()):
    """The set of kinds a timeline feature counts as. Patterns and mirrors count as their seeds."""
    t, op = feature.get("type"), feature.get("operation")
    if t in ("pattern", "mirror"):
        out = set()
        for i in feature.get("features") or []:
            if i in by_id and i not in seen:
                out |= kinds_of(by_id[i], by_id, seen + (i,))
        return out or {t}
    if t == "hole" or op in ("cut", "intersect"):
        return {CUT}
    if t in ("extrude", "box"):
        return {ADD_EXTRUDE}
    if t == "revolve":
        return {ADD_REVOLVE}
    if t == "cylinder":
        return {ADD_EXTRUDE, ADD_REVOLVE}
    return {t}


def features(sc):
    """Feature id -> the kinds it counts as, from the design's document.json."""
    with zipfile.ZipFile(sc) as z:
        doc = json.loads(z.read("document.json"))
    by_id = {f["id"]: f for f in doc.get("features", [])}
    return {i: kinds_of(f, by_id) for i, f in by_id.items()}


def feature_id(face_name):
    """`F12:side:l3` -> 12 (None for a face not named by a feature)."""
    head = (face_name or "").split(":", 1)[0]
    return int(head[1:]) if head.startswith("F") and head[1:].isdigit() else None


def model_faces(sc, body, cli):
    with tempfile.TemporaryDirectory() as d:
        script, out = os.path.join(d, "faces.json"), os.path.join(d, "out.json")
        with open(script, "w", encoding="utf-8") as f:
            json.dump({"commands": [{"command": "model.faces", "params": {"body": body}}]}, f)
        cli(["run", script, "--in", sc, "--results", "--quiet", "--json-out", out])
        with open(out, encoding="utf-8") as f:
            reply = json.load(f)
    return reply[0]["faces"]


def sub(a, b):
    return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def norm(a):
    return math.sqrt(dot(a, a))


def off_surface(point, face):
    """How far `point` is from `face`'s surface (its centroid's distance where the surface kind
    has no simple formula)."""
    t = face.get("surface_type")
    if t == "plane" and face.get("plane_normal") and face.get("point"):
        n = face["plane_normal"]
        return abs(dot(sub(point, face["point"]), n)) / max(norm(n), 1e-12)
    c = face.get("cylinder")
    if t == "cylinder" and isinstance(c, dict):
        a = c["axis"]
        la = max(norm(a), 1e-12)
        v = sub(point, c["origin"])
        along = dot(v, a) / la
        return abs(math.sqrt(max(dot(v, v) - along * along, 0.0)) - c["radius"])
    def axial(origin, axis):
        la = max(norm(axis), 1e-12)
        v = sub(point, origin)
        h = dot(v, axis) / la
        return h, math.sqrt(max(dot(v, v) - h * h, 0.0))

    k = face.get("cone")
    if t == "cone" and isinstance(k, dict):
        h, r = axial(k["apex"], k["axis"])
        a = math.radians(k["half_angle_deg"])
        return abs(r * math.cos(a) - abs(h) * math.sin(a))
    k = face.get("torus")
    if t == "torus" and isinstance(k, dict):
        h, r = axial(k["center"], k["axis"])
        return abs(math.hypot(r - k["major"], h) - k["minor"])
    s = face.get("sphere")
    if t == "sphere" and isinstance(s, dict):
        return abs(norm(sub(point, s["center"])) - s["radius"])
    return norm(sub(point, face["centroid"]))


def agreement(original_sc, original_body, rebuilt_sc, rebuilt_body, cli, tol=0.05):
    """The share of the original's area whose rebuilt face was made by a compatible kind of
    feature, with the faces that disagree (largest first)."""
    want = features(original_sc)
    got = features(rebuilt_sc)
    a = model_faces(original_sc, original_body, cli)
    b = model_faces(rebuilt_sc, rebuilt_body, cli)
    total = agreed = 0.0
    off = []
    for f in a:
        area = f.get("area") or 0.0
        total += area
        kinds = want.get(feature_id(f.get("name")), set())
        # The rebuilt face on the same surface: same kind of surface, a point of the original's
        # face on it (a cylinder's centroid is on its axis), nearest by centroid among those.
        probe = f.get("point") or f["centroid"]
        near = [g for g in b if g.get("surface_type") == f.get("surface_type") and off_surface(probe, g) <= tol]
        g = min(near, key=lambda g: norm(sub(f["centroid"], g["centroid"])), default=None)
        made = got.get(feature_id(g.get("name"))) if g else None
        if made and kinds & made:
            agreed += area
        else:
            off.append({"face": f.get("name"), "area_mm2": round(area, 2), "original": sorted(kinds),
                        "rebuilt": sorted(made) if made else None, "rebuilt_face": g.get("name") if g else None})
    off.sort(key=lambda x: -x["area_mm2"])
    return {"share": agreed / total if total > 0 else 1.0, "faces": len(a), "disagree": off[:8]}
