"""T3's offline measure: the designer tree's fit both ways, in the plugin's own geometry.

    python -I golden/offline_score.py [--user] [--jobs N] [part ...]

Builds the `tree` example, so a score is never an older build's, and runs it on each golden's STL
(golden/out/<part>/<part>.stl) with the plugin's search and work budgets: the tree the plugin
builds, not `assemble`'s (decision 7-p4c.1), or with --user on the user's STLs (never committed: their numbers
go to ../stlr-user-runs/offline.json). For each it prints the share of faces the tree explains and
its fit by the tester: the share of the STL's surface whose test points it holds on the wrong
side, and of the volume, and the points it leaves unknown. Goldens go to golden/reports/offline.json.
"""
import concurrent.futures
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT = os.path.join(HERE, "out")
EXE = os.path.join(ROOT, "target", "release", "examples", "tree.exe" if os.name == "nt" else "tree")
USER_RUNS = os.path.normpath(os.path.join(ROOT, "..", "stlr-user-runs"))
DOWNLOADS = os.path.join(os.path.expanduser("~"), "Downloads")
USER_STLS = [os.path.join(DOWNLOADS, n) for n in ("18 DP.stl", "20mm.stl", "3-Way_Planting_Module_custom.stl", "Dyson V7 wall mount.stl",
                                                   "Extruder Cable Holder MK3.stl", "HYDRO_5.stl", "perno stond.stl", "second_box.stl")] + \
            [os.path.join(USER_RUNS, "runs", n) for n in ("HYDRO_1.stl", "HYDRO_4.stl", "HYDRO_6_1.stl", "Nut.stl", "Nut3.stl")]


# The plugin's: `designer::FACE_WORK`; the search's budget is the example's default, `search::WORK`.
ENV = dict(os.environ, STLR_SEARCH="1", STLR_WORK="5000000000")


def originals(name):
    """The bodies of a part's original, as its last run measured them."""
    path = os.path.join(OUT, name, "original-measure.json")
    if not os.path.exists(path):
        return []
    with open(path, encoding="utf-8") as f:
        return json.load(f)["bodies"]


def score(stl):
    done = subprocess.run([EXE, stl, "0.05", "--json"], capture_output=True, text=True, encoding="utf-8", timeout=900, env=ENV)
    if done.returncode != 0:
        return {"error": (done.stderr.strip().splitlines() or ["?"])[-1][:200]}
    r = json.loads(done.stdout.strip().splitlines()[-1])
    s = r.get("score") or {}
    return {"explained": r.get("explained"), "features": r.get("features"), "ms": round(r.get("ms", 0)), **s}


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    args = sys.argv[1:]
    user = "--user" in args
    args = [a for a in args if a != "--user"]
    jobs = 1
    if "--jobs" in args:
        k = args.index("--jobs")
        jobs = max(1, int(args[k + 1]))
        del args[k:k + 2]
    if user:
        items = [(os.path.splitext(os.path.basename(p))[0], p) for p in USER_STLS if os.path.exists(p)]
        report = os.path.join(USER_RUNS, "offline.json")
    else:
        names = args or sorted(n for n in os.listdir(OUT) if os.path.exists(os.path.join(OUT, n, f"{n}.stl")))
        # Here an STL is read as one part (issue #128).
        for n in [n for n in names if len(originals(n)) > 1]:
            print(f"{n}: left out, it has several bodies")
            names.remove(n)
        items = [(n, os.path.join(OUT, n, f"{n}.stl")) for n in names]
        report = os.path.join(HERE, "reports", "offline.json")
    built = subprocess.run(["cargo", "build", "--release", "-p", "stlr-core", "--example", "tree", "--quiet"], cwd=ROOT)
    if built.returncode != 0:
        sys.exit("the tree example does not build")
    rows = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
        scored = list(pool.map(lambda it: {"part": it[0], **score(it[1])}, items))
    for r in scored:
        name = r["part"]
        rows.append(r)
        if "error" in r:
            print(f"{name}: error {r['error']}", flush=True)
        else:
            print(f"{name}: explained {100 * (r['explained'] or 0):.1f}%; off {100 * r.get('surface_off', 1):.2f}% surface, "
                  f"{100 * r.get('volume_off', 1):.2f}% volume; {100 * r.get('unknown', 0):.1f}% unknown; {r['features']} features; {r['ms']} ms", flush=True)
    ok = [r for r in rows if "error" not in r and "surface_off" in r]
    if ok:
        fit = sum(1 for r in ok if r["surface_off"] <= 0.001 and r["volume_off"] <= 0.001)
        print(f"{len(ok)} scored: mean {100 * sum(r['surface_off'] for r in ok) / len(ok):.2f}% of the surface off; "
              f"{fit} fit both ways (under 0.1%)")
    with open(report, "w", encoding="utf-8", newline="\n") as f:
        json.dump(rows, f, indent=1)


if __name__ == "__main__":
    main()
