"""WP3.1's gate: the blends found in each golden STL against the fillets and chamfers its build
made (golden/originals/parts/*/build.json).

    python -I golden/blends_check.py [part ...]

Needs the blends example (cargo build --release -p stlr-core --example blends) and each part's
STL (golden/run.py). For every edge picked by a solid.fillet or solid.chamfer command, a blend of
that kind must have been found whose sharp edge passes within 0.05 mm of the pick, with its
size(s) within 1 µm (a chamfer's two distances in either order). Prints each miss and the count of
parts with every blend found.
"""
import glob
import math
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
EXE = os.path.join(ROOT, "target", "release", "examples", "blends.exe" if os.name == "nt" else "blends")
SIZE = 1e-3
NEAR = 0.05  # the golden tolerance: a traced edge is a chord polygon of a curved one


def seg_dist(p, a, b):
    ab = [b[i] - a[i] for i in range(3)]
    ap = [p[i] - a[i] for i in range(3)]
    den = sum(x * x for x in ab)
    t = 0.0 if den == 0 else max(0.0, min(1.0, sum(ab[i] * ap[i] for i in range(3)) / den))
    q = [a[i] + t * ab[i] for i in range(3)]
    return sum((p[i] - q[i]) ** 2 for i in range(3)) ** 0.5


def near_edge(p, pts):
    """How far `p` is from a sharp edge. A straight one counts as its whole line: a pick can lie on
    a stretch of the edge that a later feature cut away (golden clamp-block's slot)."""
    if len(pts) == 1:
        return seg_dist(p, pts[0], pts[0])
    a, b = pts[0], pts[-1]
    ab = [b[i] - a[i] for i in range(3)]
    L = sum(x * x for x in ab) ** 0.5
    if L > 0 and all(line_dist(q, a, ab, L) < 1e-6 for q in pts):
        return line_dist(p, a, ab, L)
    return min(seg_dist(p, pts[i], pts[i + 1]) for i in range(len(pts) - 1))


def line_dist(p, a, ab, L):
    ap = [p[i] - a[i] for i in range(3)]
    t = sum(ab[i] * ap[i] for i in range(3)) / (L * L)
    return sum((ap[i] - t * ab[i]) ** 2 for i in range(3)) ** 0.5


def value(v, dims):
    return float(dims[v]) if isinstance(v, str) else float(v)


def main():
    names = sys.argv[1:]
    passed, total = 0, 0
    for folder in sorted(glob.glob(os.path.join(HERE, "originals", "parts", "*"))):
        part = os.path.basename(folder).split("-", 1)[1]
        if names and part not in names:
            continue
        build = json.load(open(os.path.join(folder, "build.json"), encoding="utf-8"))
        dims = json.load(open(os.path.join(folder, "design.json"), encoding="utf-8"))["dims"]
        cmds = [c for c in build.get("commands", build) if c["command"] in ("solid.fillet", "solid.chamfer")]
        stl = os.path.join(HERE, "out", part, f"{part}.stl")
        if not cmds or not os.path.exists(stl):
            continue
        total += 1
        found = json.loads(subprocess.run([EXE, stl], capture_output=True, text=True, check=True).stdout)["blends"]
        misses = []
        for c in cmds:
            kind = c["command"].split(".")[1]
            p = c["params"]
            if kind == "fillet":
                if p.get("type") == "variable":
                    # Found as [r at the sharp edge's first point, r at its last]: the radius
                    # at the end nearer `start` must be `radius`.
                    r1, r2 = value(p["radius"], dims), value(p["radius2"], dims)
                    start = p.get("start")
                    for pick in p["edges"]:
                        cands = [b for b in found if b["kind"] == "variable fillet" and near_edge(pick, b["sharp_edge"]) <= NEAR]
                        ok = False
                        for b in cands:
                            first, last = b["sharp_edge"][0], b["sharp_edge"][-1]
                            near_first = start is None or math.dist(start, first) <= math.dist(start, last)
                            got = b["size"] if near_first else b["size"][::-1]
                            ok |= abs(got[0] - r1) <= SIZE and abs(got[1] - r2) <= SIZE
                        if not ok:
                            misses.append(f"variable fillet {r1} to {r2} at {pick}: found {[b['size'] for b in cands]}")
                    continue
                want = [value(p["radius"], dims)]
            else:
                d1 = value(p["distance"], dims)
                if "angle" in p:
                    # The angle from the first face: the second distance is d1 tan(angle).
                    # A number, or an expression whose first word is a dimension's name.
                    a = p["angle"]
                    deg = a if isinstance(a, (int, float)) else dims[str(a).split("/")[0].split()[0]]
                    want = sorted([d1, d1 * math.tan(math.radians(float(deg)))])
                else:
                    want = sorted([d1, value(p.get("distance2", d1), dims)])
            for pick in p["edges"]:
                cands = [b for b in found if b["kind"] == kind and b["sharp_edge"] and near_edge(pick, b["sharp_edge"]) <= NEAR]
                if not cands:
                    misses.append(f"{kind} {want} at {pick}: no {kind} there")
                    continue
                got = [b["size"] if kind == "fillet" else sorted(b["size"]) for b in cands]
                if not any(all(abs(g - w) <= SIZE for g, w in zip(s, want)) for s in got):
                    misses.append(f"{kind} {want} at {pick}: found {got}")
        if misses:
            print(f"{part}: " + "; ".join(misses))
        else:
            passed += 1
    print(f"{passed} of {total} parts have every blend found")


if __name__ == "__main__":
    main()
