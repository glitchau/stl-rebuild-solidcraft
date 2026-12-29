"""How an STL may have changed on its way to the plugin (#446): moved, turned, rounded, damaged.

golden/run.py's `--arrives KIND` changes each golden's STL by one of these before the rebuild, and
moves the original it is compared with in the same way. The changes themselves are those of
golden/copies.py (#433, #434) and golden/faults.py (#432), which read or rebuild without judging a
part by the gates.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import copies  # noqa: E402
import faults  # noqa: E402

ROUNDED = 0.01  # mm: what an STL written with two decimals has left

# Kind -> (what the report calls it, how a point moves with its part, how the triangles change).
KINDS = {
    "moved": ("moved by odd numbers", copies.PLACED["moved"], None),
    "away": ("4 m away", copies.PLACED["4 m away"], None),
    "turned": ("turned 30° about Z", copies.PLACED["turned"], None),
    "tilted": ("tilted by odd angles", copies.PLACED["tilted"], None),
    "rounded": (f"rounded to {ROUNDED} mm", None, lambda t: copies.copied(t, copies.rounded(ROUNDED))),
    "missing": ("one triangle missing", None, lambda t: faults.faults(t)["missing"]),
}


def place(kind, path):
    """Moves an STL file as `kind` moves the part. True when it does."""
    move = KINDS[kind][1]
    if move:
        copies.write(path, copies.copied(copies.read(path), move))
    return bool(move)


def damage(kind, path):
    """Changes an STL file's own points or triangles as `kind` does."""
    change = KINDS[kind][2]
    if change:
        copies.write(path, change(copies.read(path)))


def box(path):
    """An STL file's bounding box."""
    points = [t[k:k + 3] for t in copies.read(path) for k in (0, 3, 6)]
    return {"min": [min(p[k] for p in points) for k in range(3)], "max": [max(p[k] for p in points) for k in range(3)]}


def section(out, results, passes):
    """The report's lines on the goldens as they arrive, one for each kind that was run. A result
    counts only when the same build of the plugin made it as the plain one in `results`."""
    plain = {r["part"]: r for r in results}
    rows = []
    for kind, (what, _, _) in KINDS.items():
        path = os.path.join(out, kind, "results.json")
        if not os.path.exists(path):
            continue
        with open(path, encoding="utf-8") as f:
            same = [r for r in json.load(f) if r["part"] in plain and r.get("plugin_zip_time") == plain[r["part"]].get("plugin_zip_time")]
        if same:
            before = [r for r in same if passes(plain[r["part"]])]
            lost = [r["part"] for r in before if not passes(r)]
            match = sum(1 for r in same if r.get("golden") == "match")
            rows.append(f"| {what} | {len(same)} | {match} | {len(before)} → {len(before) - len(lost)} | {', '.join(lost) or 'none'} |")
    if not rows:
        return []
    return ["## As they arrive", "",
            "The same goldens after a change that an STL may meet on its way (`python -I golden/run.py --arrives KIND`), with the same build of the", "plugin.", "",
            "| The STL is | Parts run | Shape match | Pass every gate, plain → changed | Lost |", "|---|---|---|---|---|", *rows, ""]
