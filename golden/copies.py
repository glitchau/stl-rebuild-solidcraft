"""Reads changed copies of the goldens' STLs, and says where the design isn't the plain STL's.

    python -I golden/copies.py [--placed] [--noise MM] [--jobs N] [--exe TREE] [part ...]

--placed (#433): each part moved by odd numbers, moved 4 m away, turned 30 degrees about Z, and
tilted by odd angles. --noise 0.01 (#434): each point rounded to that step, and moved at random by
up to half of it. Without either, both, at 0.01 mm. No SolidCraft: it reads with the `tree`
example, as golden/offline_score.py does, from the STLs golden/run.py exported.

A copy's design is the same when it has the same features in the same order, and the same named
sizes to 0.02 mm (a rectangle's length and width may be swapped). The table counts, for each kind of copy, the designs that are the same, those
with other features, those with other sizes, and how far off the worst is by the tester's points.
The names of the parts that differ go to out/copies.json. It fails nothing.
"""
import argparse
import concurrent.futures
import json
import math
import os
import random
import re
import struct
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
import offline_score as offline  # noqa: E402

OUT = os.path.join(ROOT, "out", "copies")
# How far two values of one size may be apart, in mm or degrees.
SAME = 0.02


def read(path):
    with open(path, "rb") as f:
        data = f.read()
    n = struct.unpack_from("<I", data, 80)[0]
    return [struct.unpack_from("<12f", data, 84 + 50 * k)[3:] for k in range(n)]


def write(path, triangles):
    with open(path, "wb") as f:
        f.write(bytes(80) + struct.pack("<I", len(triangles)))
        for t in triangles:
            f.write(struct.pack("<12fH", 0, 0, 0, *t, 0))


def turn(axis, degrees):
    """A turn about a world axis (0, 1, 2), as a function of a point."""
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    i, j = (axis + 1) % 3, (axis + 2) % 3

    def go(p):
        q = list(p)
        q[i], q[j] = c * p[i] - s * p[j], s * p[i] + c * p[j]
        return q
    return go


def move(by):
    return lambda p: [p[k] + by[k] for k in range(3)]


def after(*steps):
    def go(p):
        for step in steps:
            p = step(p)
        return p
    return go


PLACED = {
    "moved": move([13.37, -7.91, 3.33]),
    "4 m away": move([4000.0, 2500.0, 0.0]),
    "turned": turn(2, 30.0),
    "tilted": after(turn(0, 17.3), turn(1, 41.9), turn(2, 73.1), move([5.13, -2.77, 9.41])),
}


def rounded(step):
    return lambda p: [round(v / step) * step for v in p]


def shaken(step):
    """Every point moved at random, the same way each time it is met."""
    def go(p):
        rng = random.Random(repr(p))
        return [v + rng.uniform(-step / 2, step / 2) for v in p]
    return go


def copied(triangles, change):
    done = {}

    def point(p):
        if p not in done:
            done[p] = change(p)
        return done[p]
    return [(*point(t[:3]), *point(t[3:6]), *point(t[6:])) for t in triangles]


def design(exe, stl):
    start = time.time()
    try:
        run = subprocess.run([exe, stl, "0.05", "--json"], capture_output=True, text=True, encoding="utf-8", timeout=600, env=offline.ENV)
    except subprocess.TimeoutExpired:
        return {"error": "10 minutes", "seconds": 600}
    if run.returncode != 0:
        return {"error": (run.stderr.strip().splitlines() or ["?"])[-1][:200], "seconds": time.time() - start}
    r = json.loads(run.stdout.strip().splitlines()[-1])
    score = r.get("score") or {}
    return {
        "features": [f["id"] for f in r["program"].get("features", [])],
        "sizes": {p["name"]: p["value"] for p in r["program"].get("parameters", [])},
        "off": max(score.get("surface_off", 1.0), score.get("volume_off", 1.0)),
        "seconds": time.time() - start,
    }


def differs(plain, copy):
    """What isn't the same: "error", "features", "sizes", or None."""
    if "error" in copy:
        return "error"
    if plain["features"] != copy["features"]:
        return "features"
    a, b = named(plain["sizes"]), named(copy["sizes"])
    if [k for k, _ in a] != [k for k, _ in b] or any(abs(x[1] - y[1]) > SAME for x, y in zip(a, b)):
        return "sizes"
    return None


def named(sizes):
    """The sizes in order. Which side of a rectangle is its length depends on how the part lies, and so
    does which spacing of a grid is the first: a length and a width swapped are the same design."""
    return sorted((re.sub(r"_(length|width)$", "_side", re.sub(r"_spacing_?2$", "_spacing", k)), v) for k, v in sizes.items())


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("parts", nargs="*")
    ap.add_argument("--placed", action="store_true")
    ap.add_argument("--noise", type=float)
    ap.add_argument("--jobs", type=int, default=1)
    ap.add_argument("--exe", default=offline.EXE, help="another build's `tree` example")
    a = ap.parse_args()
    changes = dict(PLACED) if a.placed or a.noise is None else {}
    if a.noise or not a.placed:
        step = a.noise or 0.01
        changes.update({f"rounded to {step} mm": rounded(step), f"shaken by {step} mm": shaken(step)})
    parts = a.parts or sorted(n for n in os.listdir(offline.OUT) if os.path.exists(os.path.join(offline.OUT, n, f"{n}.stl")) and len(offline.originals(n)) == 1)
    os.makedirs(OUT, exist_ok=True)
    jobs = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=a.jobs) as pool:
        def one(part, kind):
            stl = os.path.join(offline.OUT, part, f"{part}.stl")
            if kind == "plain":
                return design(a.exe, stl)
            copy = os.path.join(OUT, f"{part}-{kind.replace(' ', '-')}-{os.getpid()}.stl")
            write(copy, copied(read(stl), changes[kind]))
            try:
                return design(a.exe, copy)
            finally:
                os.remove(copy)
        for part in parts:
            for kind in ("plain", *changes):
                jobs.append((part, kind, pool.submit(one, part, kind)))
        got = {(part, kind): job.result() for part, kind, job in jobs}
    report = {}
    print(f"{'copy':22} same  features  sizes  error  worst off  seconds (plain {sum(got[p, 'plain']['seconds'] for p in parts):.0f})")
    for kind in changes:
        how = {p: differs(got[p, "plain"], got[p, kind]) for p in parts}
        n = [sum(1 for h in how.values() if h == w) for w in (None, "features", "sizes", "error")]
        off, worst = max((got[p, kind].get("off", 1.0), p) for p in parts)
        print(f"{kind:22} {n[0]:4}  {n[1]:8}  {n[2]:5}  {n[3]:5}  {100 * off:6.2f}% {worst}  {sum(got[p, kind]['seconds'] for p in parts):.0f}")
        report[kind] = {p: {"differs": h, "plain": got[p, "plain"], "copy": got[p, kind]} for p, h in how.items() if h}
    with open(os.path.join(ROOT, "out", "copies.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(report, f, indent=1)


if __name__ == "__main__":
    main()
