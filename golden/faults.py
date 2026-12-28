"""Puts small faults into the STLs of a few goldens and rebuilds them (#432).

    python -I golden/faults.py [--jobs N]

Needs dist/stl-rebuild-<version>.zip and the goldens' STLs (golden/run.py exports them into
golden/out/). Each STL is rebuilt as it is and with each fault in it. A fault passes when the
design has the features and the named sizes of the clean STL's, and the reply says what was mended;
the missing side passes when it is refused with the place of the opening. Exits 1 when one fails.
"""
import argparse
import concurrent.futures
import json
import os
import random
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT = os.path.join(ROOT, "out", "faults")
sys.path.insert(0, os.path.join(ROOT, "tools"))
from bodies import one_reply  # noqa: E402

PARTS = ["mirrored-bracket", "slot-row", "gland-nut", "flange-oring-groove", "block-three-blends", "lofted-neck"]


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


def flipped(t):
    return t[:3] + t[6:9] + t[3:6]


def without_a_side(triangles):
    """Without the triangles of the largest flat face square to an axis."""
    sides = {}
    for i, t in enumerate(triangles):
        for k in range(3):
            if t[k] == t[k + 3] == t[k + 6]:
                a, b = (k + 1) % 3, (k + 2) % 3
                area = abs((t[a + 3] - t[a]) * (t[b + 6] - t[b]) - (t[b + 3] - t[b]) * (t[a + 6] - t[a]))
                sides.setdefault((k, t[k]), []).append((area, i))
    gone = {i for _, i in max(sides.values(), key=lambda side: sum(area for area, _ in side))}
    return [t for i, t in enumerate(triangles) if i not in gone]


def faults(triangles):
    rng = random.Random(432)
    k = rng.randrange(len(triangles))
    turned = set(rng.sample(range(len(triangles)), max(1, len(triangles) // 100)))
    return {
        "clean": triangles,
        "missing": triangles[:k] + triangles[k + 1:],
        "twice": triangles + [triangles[k]],
        "flipped": [flipped(t) if i in turned else t for i, t in enumerate(triangles)],
        "open": without_a_side(triangles),
    }


def design(reply):
    """The features' names and the named sizes."""
    return [f["feature"] for f in reply["features"]], [(p["name"], round(p["value"], 3)) for p in reply["parameters"]]


def rebuild(name):
    done = subprocess.run([sys.executable, "-I", os.path.join(ROOT, "tools", "rebuild.py"), os.path.join(OUT, f"{name}.stl"), "--out", OUT,
                           "--plugins", os.path.join(OUT, f"plugins-{name}")], capture_output=True, text=True, encoding="utf-8")
    path = os.path.join(OUT, f"{name}.json")
    if done.returncode != 0 or not os.path.exists(path):
        return None, (done.stdout + done.stderr).strip()
    with open(path, encoding="utf-8") as f:
        return one_reply(json.load(f)), ""


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--jobs", type=int, default=1)
    a = ap.parse_args()
    os.makedirs(OUT, exist_ok=True)
    names = []
    for part in PARTS:
        for fault, triangles in faults(read(os.path.join(HERE, "out", part, f"{part}.stl"))).items():
            name = f"{part}-{fault}"
            write(os.path.join(OUT, f"{name}.stl"), triangles)
            if os.path.exists(os.path.join(OUT, f"{name}.json")):
                os.remove(os.path.join(OUT, f"{name}.json"))
            names.append(name)
    with concurrent.futures.ThreadPoolExecutor(max_workers=a.jobs) as pool:
        got = dict(zip(names, pool.map(rebuild, names)))
    bad = 0
    for part in PARTS:
        clean, why = got[f"{part}-clean"]
        if clean is None:
            sys.exit(f"{part}: the clean STL fails: {why[-300:]}")
        for fault in ("missing", "twice", "flipped", "open"):
            reply, why = got[f"{part}-{fault}"]
            if fault == "open":
                ok, said = reply is None and " opening" in why, why[-260:]
            elif reply is None:
                ok, said = False, why[-260:]
            else:
                ok = design(reply) == design(clean) and "mended" in reply
                said = next((n for n in reply["notes"] if "small faults" in n), "no note")
            bad += not ok
            print(f"{'ok  ' if ok else 'FAIL'} {part} {fault}: {said}")
    print(f"{bad} of {4 * len(PARTS)} fail")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
