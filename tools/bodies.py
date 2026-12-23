"""STLs of several separate bodies (issue #128), for the golden runner, the user board and rebuild.py.

The plugin's reply to one has `trees`: a reply for each body, the largest first.
"""


# What a reply's `design` can be, the best first ("": a reply from before it was there).
DESIGNS = ["complete", "unfinished", "routes", "not usable", ""]


def together(bodies):
    """Several bodies measured as one: their volumes, areas and faces added, and the box round all."""
    out = {"volume_mm3": sum(b["volume_mm3"] for b in bodies), "area_mm2": sum(b["area_mm2"] for b in bodies),
           "bbox": {k: [f(b["bbox"][k][i] for b in bodies) for i in range(3)] for k, f in (("min", min), ("max", max))}, "face_types": {}}
    for b in bodies:
        for kind, n in b.get("face_types", {}).items():
            out["face_types"][kind] = out["face_types"].get(kind, 0) + n
    return out


def one_reply(reply):
    """A reply with `trees` as one reply: the trees' lists put together, and the check of the tree
    that is furthest off. `each` names the rebuilt bodies. Any other reply comes back as it is."""
    trees = reply.get("trees")
    if not trees:
        return reply
    all_of = lambda key: [x for t in trees for x in t.get(key) or []]
    worst = max(trees, key=lambda t: t["off_percent"])
    return {**reply, "body": trees[0]["body"], "each": [t["body"] for t in trees], "check": worst["check"],
            "features": all_of("features"), "parameters": all_of("parameters"), "gaps": all_of("gaps"), "notes": reply["notes"] + all_of("notes"),
            "flex_test": {"results": [x for t in trees for x in (t.get("flex_test") or {}).get("results", [])]},
            "design": max((t.get("design", "") for t in trees), key=DESIGNS.index),
            "explained_share": min(t["explained_share"] for t in trees), "compared": {"designer_off_percent": worst["off_percent"]}}


def pairs(originals, rebuilt):
    """Each original body with the rebuilt one nearest it: the reply lists bodies by volume, which
    two alike share. None for one that has no rebuilt body left."""
    middle = lambda b: [(b["bbox"]["min"][i] + b["bbox"]["max"][i]) / 2 for i in range(3)]
    left, out = list(rebuilt), []
    for o in originals:
        near = min(left, key=lambda b: sum((x - y) ** 2 for x, y in zip(middle(o), middle(b))), default=None)
        if near is not None:
            left.remove(near)
        out.append((o, near))
    return out
