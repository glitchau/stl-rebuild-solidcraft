"""The faces the face model finds in each golden against the original body's, on three meshes of it.

    python -I golden/faces_check.py [--jobs N] [part ...]

A mesh's triangles depend on the program that wrote it, and the faces found must not:
- standard: SolidCraft's own export, which golden/run.py rebuilds. Its triangles are kept from being
  thin, so a wall has points all over it;
- strips: only the triangles the chord needs. A wall is one row of long thin triangles with points at
  its two ends alone, as most other CAD programs write an STL;
- coarse: the same at a chord of 0.1 mm.

Builds the faces example, so a count is never an older build's. Needs the frozen originals (a
submodule at golden/originals) and their face counts by SolidCraft (golden/reports/results.json). The
meshes go to golden/out/<part>/<part>-<style>.stl and are used again until the original changes.
Prints each part whose counts differ, and for each style how many agree and the face model's time.
"""
import concurrent.futures
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
EXE = os.path.join(ROOT, "target", "release", "examples", "faces.exe" if os.name == "nt" else "faces")
STRIPS = ["--curved-faces", "chord", "--flat-faces", "compact"]
STYLES = {"standard": [], "strips": STRIPS, "coarse": [*STRIPS, "--chord", "0.1"]}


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


def found(run, name, style):
    """The faces example's reply (each kind's count in "faces", its time in "ms") on one mesh of a
    golden, exported first when it isn't there yet."""
    original = run.PARTS[name]["original"]
    stl = os.path.join(HERE, "out", name, f"{name}-{style}.stl")
    if not os.path.exists(stl) or os.path.getmtime(stl) < os.path.getmtime(original):
        os.makedirs(os.path.dirname(stl), exist_ok=True)
        run.cli("run", "--in", original, "--quiet", *STYLES[style], "--out", stl)
    return json.loads(subprocess.run([EXE, stl, "--json"], capture_output=True, text=True, check=True).stdout)


def main():
    args = sys.argv[1:]
    jobs = 1
    if "--jobs" in args:
        k = args.index("--jobs")
        jobs = max(1, int(args[k + 1]))
        del args[k:k + 2]
    sys.path.insert(0, HERE)  # -I leaves this folder off the import path
    import run
    with open(os.path.join(HERE, "reports", "results.json"), encoding="utf-8") as f:
        want = {r["part"]: r["original"]["faces"] for r in json.load(f) if r.get("original", {}).get("faces")}
    names = args or [n for n in run.PARTS if n in want]
    if subprocess.run(["cargo", "build", "--release", "-p", "stlr-core", "--example", "faces", "--quiet"], cwd=ROOT).returncode != 0:
        sys.exit("the faces example does not build")
    todo = [(n, s) for n in names for s in STYLES]
    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
        got = dict(zip(todo, pool.map(lambda t: found(run, *t), todo)))
    same = {(n, s): same_faces(want[n], got[n, s]["faces"]) for n, s in todo}
    for n, s in todo:
        if not same[n, s]:
            print(f"{n} ({s}): original {want[n]} / found {got[n, s]['faces']}")
    for s in STYLES:
        agree, seconds = sum(same[n, s] for n in names), sum(got[n, s]["ms"] for n in names) / 1000
        print(f"{s}: {agree} of {len(names)} parts have the original's faces ({seconds:.1f} s in all)")


if __name__ == "__main__":
    main()
