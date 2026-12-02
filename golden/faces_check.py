"""WP1.1's gate: the faces the face model finds in each golden STL against the original body's.

    python -I golden/faces_check.py [part ...]

Needs the faces example (cargo build --release -p stlr-core --example faces) and the goldens'
results (golden/run.py: each part's STL and the original's face counts). Prints the parts whose
counts differ and how many agree.
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
EXE = os.path.join(ROOT, "target", "release", "examples", "faces.exe" if os.name == "nt" else "faces")


def same_faces(want, got):
    """The original's counts against those found. SolidCraft reports some blends as "other" (a
    spline face) whose geometry is a torus (golden filleted-boss): an "other" matches a torus or
    a freeform face found."""
    want, got = dict(want), dict(got)
    other = want.pop("other", 0)
    for k in ("torus", "freeform"):
        take = min(other, got.get(k, 0) - want.get(k, 0)) if got.get(k, 0) > want.get(k, 0) else 0
        if take > 0:
            got[k] -= take
            other -= take
        if got.get(k) == 0:
            got.pop(k)
    return other == 0 and want == got


def main():
    with open(os.path.join(HERE, "reports", "results.json"), encoding="utf-8") as f:
        results = {r["part"]: r for r in json.load(f)}
    names = sys.argv[1:] or list(results)
    same, total, ms = 0, 0, 0.0
    for n in names:
        r = results[n]
        want = r.get("original", {}).get("faces")
        stl = os.path.join(HERE, "out", n, f"{n}.stl")
        if not want or not os.path.exists(stl):
            continue
        got = json.loads(subprocess.run([EXE, stl, "--json"], capture_output=True, text=True, check=True).stdout)
        total += 1
        ms += got["ms"]
        if same_faces(want, got["faces"]):
            same += 1
        else:
            print(f"{n}: original {want} / found {got['faces']}")
    print(f"{same} of {total} parts have the original's faces ({ms / 1000:.1f} s in all)")


if __name__ == "__main__":
    main()
