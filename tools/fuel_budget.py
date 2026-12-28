"""How much fuel each STL's rebuild needs: the plugin is run at several fuel budgets, and each run
either finishes or runs out. (A plugin's fuel is its WebAssembly compute: SolidCraft stops a run
that uses all of it. The manifest asks for 1e11, the most SolidCraft allows by default.)

    python -I tools/fuel_budget.py [FILE.stl ...] [--golden] --fuel 2.5e10 5e10 1e11 [--csv PATH]

Each budget gets its own copy of the built plugin (dist/stl-rebuild-<version>.zip, with
runtime.limits.fuel set to it), installed and run through tools/rebuild.py with a --plugin-limits
file that allows it. For each STL, budgets are tried from the smallest up and the first that
finishes ends its row (a run that fails for another reason ends it too). Writes one CSV row per
run: STL, budget, outcome (ok, out of fuel, failed), seconds and the summary line.
"""
import argparse
import csv
import json
import os
import subprocess
import sys
import time
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "out", "fuel")


def variant(zip_path, fuel):
    """The plugin zip with its fuel request set to `fuel`, and a limits file allowing it."""
    path = os.path.join(OUT, f"plugin-fuel-{fuel:.3g}.zip")
    limits = os.path.join(OUT, f"limits-{fuel:.3g}.json")
    with zipfile.ZipFile(zip_path) as z:
        files = {n: z.read(n) for n in z.namelist()}
    manifest = json.loads(files["plugin.json"])

    def set_fuel(o):
        if isinstance(o, dict):
            for k in o:
                if k == "fuel":
                    o[k] = int(fuel)
                else:
                    set_fuel(o[k])
        elif isinstance(o, list):
            for v in o:
                set_fuel(v)

    set_fuel(manifest)
    files["plugin.json"] = json.dumps(manifest, indent=1).encode("utf-8")
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for n, data in files.items():
            z.writestr(n, data)
    with open(limits, "w", encoding="utf-8") as f:
        json.dump({"max_fuel": int(fuel), "max_memory_mib": 512}, f)
    return path, limits


def run(stl, zip_path, limits, analyse=False):
    env = dict(os.environ, STLR_ZIP=zip_path, STLR_PLUGIN_LIMITS=limits)
    out = os.path.join(OUT, "runs")
    start = time.time()
    done = subprocess.run([sys.executable, "-I", os.path.join(ROOT, "tools", "rebuild.py"), stl, "--out", out, *(["--analyse"] if analyse else [])],
                          capture_output=True, text=True, encoding="utf-8", env=env)
    err = (done.stderr or "").strip()
    line = ((done.stdout or "").strip().splitlines() or [err[-300:]])[0]
    outcome = "ok" if "FAILED" not in line and done.returncode == 0 else ("out of fuel" if "fuel" in line or "fuel" in err else "failed")
    return outcome, time.time() - start, line


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("files", nargs="*")
    ap.add_argument("--fuel", nargs="+", type=float, required=True)
    ap.add_argument("--golden", action="store_true", help="every golden part's STL (golden/out/<part>/<part>.stl)")
    ap.add_argument("--analyse", action="store_true", help="run the analyse entry instead of rebuild")
    ap.add_argument("--csv", default=os.path.join(OUT, "fuel.csv"))
    a = ap.parse_args()
    files = list(a.files)
    if a.golden:
        gold = os.path.join(ROOT, "golden", "out")
        files += [os.path.join(gold, p, f"{p}.stl") for p in sorted(os.listdir(gold)) if os.path.exists(os.path.join(gold, p, f"{p}.stl"))]
    version = json.load(open(os.path.join(ROOT, "stl-rebuild", "plugin.json"), encoding="utf-8"))["version"]
    zip_path = os.path.join(ROOT, "dist", f"stl-rebuild-{version}.zip")
    os.makedirs(OUT, exist_ok=True)
    budgets = [(f, *variant(zip_path, f)) for f in sorted(a.fuel)]
    new = not os.path.exists(a.csv)
    with open(a.csv, "a", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        if new:
            w.writerow(["when", "stl", "fuel", "outcome", "seconds", "summary"])
        for stl in files:
            name = os.path.basename(stl)
            for fuel, z, limits in budgets:
                outcome, seconds, line = run(stl, z, limits, a.analyse)
                w.writerow([time.strftime("%Y-%m-%d %H:%M"), name + (" (analyse)" if a.analyse else ""), f"{fuel:.3g}", outcome, f"{seconds:.1f}", line])
                f.flush()
                print(f"{name}: {fuel:.3g} {outcome} {seconds:.1f} s", flush=True)
                if outcome != "out of fuel":
                    break


if __name__ == "__main__":
    main()
