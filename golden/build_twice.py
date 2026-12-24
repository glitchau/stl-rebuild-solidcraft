"""Build goldens twice in one design, without an undo (issue #160 part 4c).

    python -I golden/build_twice.py [part ...]

Each part is rebuilt from its STL, and the reply's Program is then built again in the same design. A
part of several bodies is rebuilt a second time instead: `build` takes the Program of one body. Then
both designs are measured against the original, body by body, as `golden/run.py` does. Exits with 1
when one of them is outside the tolerance.

Needs what `golden/run.py` needs. Results go to golden/out-twice/<part>/. The default parts cover
sketches, holes and threads on faces, fillets, chamfers, shells, lofts, patterns and two bodies.
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import run  # noqa: E402

sys.path.insert(0, os.path.join(run.ROOT, "tools"))
import rebuild  # noqa: E402

OUT = os.path.join(HERE, "out-twice")
PARTS = ["slotted-link", "bulkhead-fitting", "shelled-box-bosses", "lofted-transition", "patterned-filleted-bosses", "bracket-pair"]


def plugin(entry, params, approval, plugins, out, name, start=None):
    """Runs the plugin on the design `start` (else a new one); the reply, and the design it left."""
    step = {"command": "plugin.run", "params": {"path": os.path.join(plugins, "stl-rebuild"), "approval": approval, "entry": entry, "params": params}}
    script, reply, design = (os.path.join(out, name + end) for end in (".script.json", ".json", ".sc"))
    run.script(script, [step])
    rebuild.cli(["run", script, *(["--in", start] if start else []), "--results", "--quiet", "--json-out", reply, "--save", design], plugins)
    with open(reply, encoding="utf-8") as f:
        done = json.load(f)[-1]
    return done.get("result", done), design


def off(design, bodies, originals, fine, out, name):
    """How far `bodies` of `design` are off the original: the surfaces in mm, the volume in percent."""
    measured = run.measure(design, os.path.join(out, f"{name}-measure.json"))
    volumes = [100.0 * ((b["volume_mm3"] if b else 0.0) / o["volume_mm3"] - 1.0) for o, b in run.several.pairs(originals, [measured[b] for b in bodies])]
    mesh = os.path.join(out, f"{name}-fine.stl")
    export = {"command": "file.export_stl", "params": {"path": mesh.replace("\\", "/"), "bodies": bodies, "chord": run.FINE}}
    run.cli("run", run.script(os.path.join(out, "export.json"), [export]), "--in", design, "--quiet", timeout=180)
    cmp = json.loads(subprocess.run([run.COMPARE, fine, mesh, str(run.TOL)], capture_output=True, text=True, check=True).stdout)
    return max(cmp["a_to_b"]["max_mm"], cmp["b_to_a"]["max_mm"]), max(volumes, key=abs)


def twice(name, spec):
    """Whether both designs of the part match its original."""
    out = os.path.join(OUT, name)
    os.makedirs(out, exist_ok=True)
    stl, fine, plugins = os.path.join(out, f"{name}.stl"), os.path.join(out, "original-fine.stl"), os.path.join(out, "plugins")
    run.cli("run", "--in", spec["original"], "--quiet", "--out", stl)
    run.cli("run", "--in", spec["original"], "--quiet", "--chord", str(run.FINE), "--out", fine)
    originals = list(run.measure(spec["original"], os.path.join(out, "original-measure.json")).values())
    version = json.load(open(os.path.join(run.ROOT, "stl-rebuild", "plugin.json"), encoding="utf-8"))["version"]
    approval = rebuild.install(os.environ.get("STLR_ZIP") or os.path.join(run.ROOT, "dist", f"stl-rebuild-{version}.zip"), out, plugins)
    params = {"file": f"{name}.stl", "tolerance": run.TOL, "units": "mm", "folder": out}
    first, design = plugin("rebuild", params, approval, plugins, out, "first")
    entry = "rebuild" if first.get("trees") else "build"
    again = params if first.get("trees") else {**params, "program": json.dumps(first["program"])}
    second, both = plugin(entry, again, approval, plugins, out, "second", design)
    names = [[t["body"] for t in r.get("trees") or [r]] for r in (first, second)]
    if not all(all(n) for n in names) or set(names[0]) & set(names[1]):
        print(f"{name}: FAILED: the bodies are {names[0]} and {names[1]}")
        return False
    # As many sizes too: one that kept its name would follow the first design's.
    sizes = [len([p for t in r.get("trees") or [r] for p in t["parameters"]]) for r in (first, second)]
    good = sizes[0] == sizes[1]
    if not good:
        print(f"{name}: DIFFERS: {sizes[0]} parameters, then {sizes[1]}")
    for which, bodies in zip(("first", "second"), names):
        mm, percent = off(both, bodies, originals, fine, out, which)
        matches = mm <= run.TOL and abs(percent) <= 0.1
        good &= matches
        print(f"{name}: {which} ({', '.join(bodies)}) {'matches' if matches else 'DIFFERS'}: {mm:.4f} mm, volume {percent:+.4f}%")
    return good


def main():
    parts = run.load_parts()
    names = sys.argv[1:] or PARTS
    unknown = [n for n in names if n not in parts]
    if unknown:
        sys.exit(f"no golden called {', '.join(unknown)}")
    bad = []
    for n in names:
        try:
            good = twice(n, parts[n])
        except (RuntimeError, subprocess.CalledProcessError) as e:
            print(f"{n}: FAILED: {str(e).strip()[-600:]}")
            good = False
        bad += [] if good else [n]
    print(f"{len(names) - len(bad)} of {len(names)} parts match twice")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
