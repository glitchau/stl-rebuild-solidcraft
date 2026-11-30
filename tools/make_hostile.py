"""Write the hostile STL files the plugin tests use (M6) into stl-rebuild/tests/stl/, and their
test cases into stl-rebuild/tests/. Run again after changing a case.

    python -I tools/make_hostile.py
"""

import json
import os
import struct

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
STL = os.path.join(ROOT, "stl-rebuild", "tests", "stl")
TESTS = os.path.join(ROOT, "stl-rebuild", "tests")


def cuboid(lo, hi):
    def p(i):
        return (hi[0] if i & 1 else lo[0], hi[1] if i & 2 else lo[1], hi[2] if i & 4 else lo[2])

    quads = [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)]
    out = []
    for q in quads:
        out.append((p(q[0]), p(q[1]), p(q[2])))
        out.append((p(q[0]), p(q[2]), p(q[3])))
    return out


def binary(tris, count=None):
    out = bytearray(80)
    out += struct.pack("<I", len(tris) if count is None else count)
    for t in tris:
        out += bytes(12)
        for p in t:
            out += struct.pack("<3f", *p)
        out += bytes(2)
    return bytes(out)


def ascii(tris):
    s = "solid hostile\n"
    for t in tris:
        s += "facet normal 0 0 0\nouter loop\n"
        for p in t:
            s += "vertex %r %r %r\n" % p
        s += "endloop\nendfacet\n"
    return (s + "endsolid hostile\n").encode()


cube = cuboid((0, 0, 0), (10, 10, 10))
files = {
    "bad-empty.stl": b"",
    "bad-garbage.stl": bytes(range(256)) * 3,
    "bad-header-only.stl": bytes(84),
    "bad-truncated.stl": binary(cube)[:-30],
    "bad-lying-count.stl": binary(cube, count=0xFFFFFFFF),
    "bad-nan.stl": binary(cube[:-1] + [((0, 0, float("nan")), (1, 0, 0), (0, 1, 0))]),
    "bad-ascii.stl": b"solid x\nfacet normal 0 0 0\nouter loop\nvertex 0 0 zero\nendloop\nendfacet\nendsolid\n",
    "bad-ascii-four.stl": b"solid x\nfacet normal 0 0 0\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nvertex 1 1 0\nendloop\nendfacet\nendsolid\n",
    "bad-open.stl": binary(cube[:-2]),
    "bad-nonmanifold.stl": binary(cube + cuboid((10, 10, 0), (20, 20, 10))),
    "bad-inverted.stl": binary([(t[0], t[2], t[1]) for t in cube]),
    "bad-degenerate.stl": binary([((1, 1, 1), (1, 1, 1), (1, 1, 1))] * 12),
    "bad-huge.stl": binary(cuboid((-3e37, -3e37, -3e37), (3e37, 3e37, 3e37))),
    "bad-tiny.stl": ascii(cuboid((0, 0, 0), (1e-4, 1e-4, 1e-4))),
}

grants = {"command_groups": ["file"], "folders": [{"name": "stl", "read": True, "from": "stl"}]}
# What each file must give: (entry, expected error kind, text the error contains), or None when
# the run should go through.
expect = {
    "bad-empty.stl": ("invalid_input", "no triangles"),
    "bad-garbage.stl": ("invalid_input", "more than the"),
    "bad-header-only.stl": ("invalid_input", "no triangles"),
    "bad-truncated.stl": ("invalid_input", "cut short"),
    "bad-lying-count.stl": ("invalid_input", "more than the"),
    "bad-nan.stl": ("invalid_input", "not a finite number"),
    "bad-ascii.stl": ("invalid_input", "not a finite number"),
    "bad-ascii-four.stl": ("invalid_input", "4 vertices"),
    "bad-open.stl": ("unsupported", "not closed"),
    "bad-nonmanifold.stl": ("unsupported", "not closed"),
    "bad-inverted.stl": None,
    "bad-degenerate.stl": ("invalid_input", "have no area"),
    "bad-huge.stl": ("unsupported", "too big"),
    "bad-tiny.stl": ("unsupported", "too small"),
}

for name, data in files.items():
    open(os.path.join(STL, name), "wb").write(data)
    stem = name[:-4]
    if expect[name] is None:
        # Faces turned inwards all over: SolidCraft turns them out again, and the rebuild works.
        want = {"reply": {"result": {"verdict": "within tolerance"}}, "model": {"body_count": 2}}
    else:
        kind, text = expect[name]
        want = {"error": kind, "message": text}
    case = {"entry": "rebuild", "params": {"file": name, "tolerance": 0.05}, "grants": grants, "expect": want}
    json.dump(case, open(os.path.join(TESTS, f"rebuild-{stem}.json"), "w", encoding="utf-8", newline="\n"), indent=2)
print(f"{len(files)} files and cases written")
